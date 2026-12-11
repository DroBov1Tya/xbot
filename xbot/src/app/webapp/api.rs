//! JSON API of the Mini App. Errors are RFC 9457 problem details with a stable `code`.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use moka::future::Cache;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::{error, warn};
use uuid::Uuid;

use super::auth::{self, WebAppUser};
use super::rate_limit::RateLimiter;
use crate::app::context::AppContext;
use crate::app::database::{bot as db_bot, plans, referrals, subscriptions, user as db_user};
use crate::app::domain::{Asset, Lang, PlanCode};
use crate::app::services::payments_service;
use crate::app::services::subscription_service::{self, TrialOutcome};

/// Signed init data older than this is refused (limits replay of a leaked value).
const MAX_INIT_DATA_AGE_SECS: i64 = 3600;
const GB: i64 = 1024 * 1024 * 1024;

pub struct ApiState {
    ctx: Arc<AppContext>,
    /// bot_uuid → (token, username) of active bots.
    bots: Cache<Uuid, Option<(String, String)>>,
    reads: RateLimiter,
    writes: RateLimiter,
    unauthenticated: RateLimiter,
}

impl ApiState {
    pub fn new(ctx: Arc<AppContext>) -> Arc<Self> {
        Arc::new(Self {
            ctx,
            bots: Cache::builder()
                .time_to_live(Duration::from_secs(60))
                .max_capacity(1_000)
                .build(),
            reads: RateLimiter::new(120, Duration::from_secs(60)),
            writes: RateLimiter::new(10, Duration::from_secs(60)),
            unauthenticated: RateLimiter::new(60, Duration::from_secs(60)),
        })
    }
}

pub fn router(state: Arc<ApiState>) -> Router {
    Router::new()
        .route("/me", get(me))
        .route("/qr", get(qr))
        .route("/quote", get(quote))
        .route("/tos", post(accept_tos))
        .route("/trial", post(trial))
        .route("/pay/stars", post(pay_stars))
        .route("/pay/crypto", post(pay_crypto))
        .with_state(state)
}

// ─── Errors ───────────────────────────────────────────────────────────────────

pub struct ApiError {
    status: StatusCode,
    code: &'static str,
}

impl ApiError {
    const fn new(status: StatusCode, code: &'static str) -> Self {
        Self { status, code }
    }
    const UNAUTHORIZED: Self = Self::new(StatusCode::UNAUTHORIZED, "unauthorized");
    const FORBIDDEN: Self = Self::new(StatusCode::FORBIDDEN, "forbidden");
    const RATE_LIMITED: Self = Self::new(StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    const TRIAL_USED: Self = Self::new(StatusCode::CONFLICT, "trial_used");
    const PLAN_UNAVAILABLE: Self = Self::new(StatusCode::UNPROCESSABLE_ENTITY, "plan_unavailable");
    const TOS_REQUIRED: Self = Self::new(StatusCode::PRECONDITION_REQUIRED, "tos_required");
    const PAYMENT_UNAVAILABLE: Self = Self::new(StatusCode::BAD_GATEWAY, "payment_unavailable");
    const INTERNAL: Self = Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal");
}

/// Internal errors are logged here and never shown to the client.
impl From<anyhow::Error> for ApiError {
    fn from(e: anyhow::Error) -> Self {
        error!("❌ webapp: {:#}", e);
        Self::INTERNAL
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({
            "type": "about:blank",
            "title": self.status.canonical_reason().unwrap_or("Error"),
            "status": self.status.as_u16(),
            "code": self.code,
        });
        (
            self.status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            body.to_string(),
        )
            .into_response()
    }
}

type ApiResult<T> = Result<T, ApiError>;

// ─── Authentication ───────────────────────────────────────────────────────────

/// An authenticated caller: a Telegram user inside one of our bots.
struct Session {
    user: db_user::User,
    tg: WebAppUser,
    bot_uuid: Uuid,
    bot_name: String,
}

impl Session {
    fn lang(&self) -> Lang {
        self.user.lang()
    }
}

fn client_ip(headers: &HeaderMap) -> &str {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .unwrap_or("unknown")
}

async fn authenticate(state: &ApiState, headers: &HeaderMap, write: bool) -> ApiResult<Session> {
    if !state.unauthenticated.allow(client_ip(headers)) {
        return Err(ApiError::RATE_LIMITED);
    }

    let init_data = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("tma "))
        .ok_or(ApiError::UNAUTHORIZED)?;
    let bot_uuid = headers
        .get("x-bot")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| Uuid::parse_str(v).ok())
        .ok_or(ApiError::UNAUTHORIZED)?;

    let ctx = &state.ctx;
    let bot = state
        .bots
        .try_get_with(bot_uuid, async {
            db_bot::get_token_and_name(bot_uuid, &ctx.pool).await
        })
        .await
        .map_err(|e| anyhow::anyhow!("bot lookup: {e}"))?;
    let (token, bot_name) = bot.ok_or(ApiError::UNAUTHORIZED)?;

    let tg = auth::verify(
        init_data,
        &token,
        Utc::now().timestamp(),
        MAX_INIT_DATA_AGE_SECS,
    )
    .map_err(|e| {
        warn!("⛔ webapp auth failed bot_uuid={} reason={:?}", bot_uuid, e);
        ApiError::UNAUTHORIZED
    })?;

    let key = format!("{}:{}", bot_uuid, tg.id);
    let limiter = if write { &state.writes } else { &state.reads };
    if !limiter.allow(&key) {
        return Err(ApiError::RATE_LIMITED);
    }

    let full_name = format!(
        "{} {}",
        tg.first_name,
        tg.last_name.as_deref().unwrap_or("")
    )
    .trim()
    .to_string();
    let user = db_user::upsert_seen(
        tg.id,
        tg.username.as_deref(),
        &full_name,
        bot_uuid,
        &ctx.pool,
    )
    .await?;
    if user.is_banned {
        return Err(ApiError::FORBIDDEN);
    }

    Ok(Session {
        user,
        tg,
        bot_uuid,
        bot_name,
    })
}

// ─── Read ─────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct SubscriptionView {
    active: bool,
    expires_at: chrono::DateTime<Utc>,
    days_left: i64,
    sub_url: String,
    qr: &'static str,
}

#[derive(Serialize)]
struct PlanView {
    code: &'static str,
    days: i32,
    traffic_gb: i64,
    price_usd: String,
    stars: u32,
}

async fn me(State(state): State<Arc<ApiState>>, headers: HeaderMap) -> ApiResult<Response> {
    let s = authenticate(&state, &headers, false).await?;
    let ctx = &state.ctx;
    let config = &ctx.config;
    let tg_id = s.user.tg_id;

    let (expiry, sub_url, stats, stars) = tokio::try_join!(
        subscriptions::get_expiry(tg_id, &ctx.pool),
        subscriptions::get_sub_url(tg_id, &ctx.pool),
        referrals::stats(tg_id, &ctx.pool),
        payments_service::stars_quotes(ctx, s.bot_uuid),
    )?;
    let bot_plans = plans::with_bot_prices(s.bot_uuid, &ctx.pool).await?;

    let now = Utc::now();
    let subscription = match (expiry, sub_url) {
        (Some(expires_at), Some(sub_url)) => Some(SubscriptionView {
            active: expires_at > now,
            expires_at,
            days_left: (expires_at - now).num_days().max(0),
            sub_url,
            qr: "/api/qr",
        }),
        _ => None,
    };

    let plans: Vec<PlanView> = bot_plans
        .iter()
        .filter_map(|p| {
            let code = p.code()?;
            let stars = stars.iter().find(|q| q.plan == code)?.stars;
            Some(PlanView {
                code: code.code(),
                days: p.duration_days,
                traffic_gb: p.traffic_bytes / GB,
                price_usd: format!("{:.2}", p.bot_price),
                stars,
            })
        })
        .collect();

    // The bot language the user chose wins over Telegram's client language.
    let lang = s.lang();

    Ok(Json(json!({
        "user": {"tg_id": tg_id, "first_name": s.tg.first_name, "lang": lang.code()},
        "bot": {"name": s.bot_name, "support_url": config.support_url()},
        "tos": {"accepted": s.user.tos_accepted, "url": config.tos_url.as_str()},
        "subscription": subscription,
        "trial": {
            "available": !s.user.trial_used,
            "days": config.trial_days,
            "traffic_gb": config.trial_traffic_limit_bytes / GB,
        },
        "referral": {
            "link": format!("https://t.me/{}?start=ref_{}", s.bot_name, tg_id),
            "invited": stats.ref_count,
            "earned_days": stats.bonus_days,
            "bonus_days": config.referral_bonus_days,
            "pct": config.referral_pct,
            "balance_usd": format!("{:.2}", s.user.balance_usd),
        },
        "plans": plans,
        "assets": Asset::ALL.iter().map(|a| a.ticker()).collect::<Vec<_>>(),
    }))
    .into_response())
}

/// QR code of the user's own subscription link, as SVG.
async fn qr(State(state): State<Arc<ApiState>>, headers: HeaderMap) -> ApiResult<Response> {
    let s = authenticate(&state, &headers, false).await?;
    let url = subscriptions::get_sub_url(s.user.tg_id, &state.ctx.pool)
        .await?
        .ok_or(ApiError::PLAN_UNAVAILABLE)?;

    let svg = qrcode::QrCode::new(url.as_bytes())
        .map_err(|e| anyhow::anyhow!("qr: {e}"))?
        .render::<qrcode::render::svg::Color>()
        .min_dimensions(240, 240)
        .quiet_zone(true)
        .build();

    Ok((
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        svg,
    )
        .into_response())
}

#[derive(Deserialize)]
struct QuoteQuery {
    asset: String,
}

async fn quote(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Query(q): Query<QuoteQuery>,
) -> ApiResult<Response> {
    let s = authenticate(&state, &headers, false).await?;
    let asset: Asset = q.asset.parse().map_err(|_| ApiError::PLAN_UNAVAILABLE)?;
    let quotes = payments_service::crypto_quotes(&state.ctx, asset, s.bot_uuid)
        .await
        .map_err(|e| {
            warn!("webapp quote asset={} err={:#}", asset, e);
            ApiError::PAYMENT_UNAVAILABLE
        })?;

    let plans: Vec<_> = quotes
        .iter()
        .map(|q| json!({"code": q.plan.code(), "amount": q.amount.to_string()}))
        .collect();
    Ok(Json(json!({"asset": asset.ticker(), "plans": plans})).into_response())
}

// ─── Write ────────────────────────────────────────────────────────────────────

async fn accept_tos(State(state): State<Arc<ApiState>>, headers: HeaderMap) -> ApiResult<Response> {
    let s = authenticate(&state, &headers, true).await?;
    db_user::set_tos_accepted(s.user.tg_id, &state.ctx.pool).await?;
    Ok(Json(json!({"ok": true})).into_response())
}

fn require_tos(s: &Session) -> ApiResult<()> {
    if s.user.tos_accepted {
        Ok(())
    } else {
        Err(ApiError::TOS_REQUIRED)
    }
}

async fn trial(State(state): State<Arc<ApiState>>, headers: HeaderMap) -> ApiResult<Response> {
    let s = authenticate(&state, &headers, true).await?;
    require_tos(&s)?;
    match subscription_service::activate_trial(&state.ctx, s.user.tg_id).await? {
        TrialOutcome::Activated(_) => Ok(Json(json!({"ok": true})).into_response()),
        TrialOutcome::AlreadyUsed => Err(ApiError::TRIAL_USED),
    }
}

/// Unknown fields are rejected: the client sends exactly these.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StarsRequest {
    plan: String,
}

async fn pay_stars(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(req): Json<StarsRequest>,
) -> ApiResult<Response> {
    let s = authenticate(&state, &headers, true).await?;
    require_tos(&s)?;
    let plan: PlanCode = req.plan.parse().map_err(|_| ApiError::PLAN_UNAVAILABLE)?;

    let url =
        payments_service::stars_invoice_link(&state.ctx, s.bot_uuid, plan, s.user.tg_id, s.lang())
            .await
            .map_err(|e| {
                error!("webapp stars invoice tg_id={} err={:#}", s.user.tg_id, e);
                ApiError::PAYMENT_UNAVAILABLE
            })?;
    Ok(Json(json!({"url": url.as_str()})).into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CryptoRequest {
    plan: String,
    asset: String,
}

async fn pay_crypto(
    State(state): State<Arc<ApiState>>,
    headers: HeaderMap,
    Json(req): Json<CryptoRequest>,
) -> ApiResult<Response> {
    let s = authenticate(&state, &headers, true).await?;
    require_tos(&s)?;
    let plan: PlanCode = req.plan.parse().map_err(|_| ApiError::PLAN_UNAVAILABLE)?;
    let asset: Asset = req.asset.parse().map_err(|_| ApiError::PLAN_UNAVAILABLE)?;

    let description = format!("VPN · {}", plan);
    let url = payments_service::create_cryptobot_invoice(
        &state.ctx,
        s.user.tg_id,
        s.bot_uuid,
        asset,
        plan,
        &description,
    )
    .await
    .map_err(|e| {
        warn!("webapp crypto invoice tg_id={} err={:#}", s.user.tg_id, e);
        ApiError::PAYMENT_UNAVAILABLE
    })?;
    Ok(Json(json!({"url": url.as_str()})).into_response())
}

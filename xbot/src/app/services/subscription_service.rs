use anyhow::Result;
use chrono::{DateTime, Duration, Utc};
use sqlx::PgExecutor;
use tracing::{error, info};

use crate::app::context::AppContext;
use crate::app::database::subscriptions::{self, NewSubscription};
use crate::app::database::user as db_user;
use crate::app::gateway::remnawave::{CreateUserPayload, RemnaUser, UpdateUserPayload};

pub struct ActivationResult {
    pub subscription_url: String,
    pub expire_at: DateTime<Utc>,
}

pub enum TrialOutcome {
    Activated(ActivationResult),
    AlreadyUsed,
}

fn panel_username(tg_id: i64) -> String {
    format!("tg_{}", tg_id)
}

fn squads(ctx: &AppContext) -> Option<Vec<uuid::Uuid>> {
    let squads = &ctx.config.remnawave_squad_uuids;
    (!squads.is_empty()).then(|| squads.clone())
}

/// New expiry: extends an active subscription, or starts from now for an expired one.
pub fn extended_expiry(
    current: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    days: i64,
) -> DateTime<Utc> {
    match current {
        Some(expire) if expire > now => expire + Duration::days(days),
        _ => now + Duration::days(days),
    }
}

// ─── Panel ────────────────────────────────────────────────────────────────────

/// The panel side of an extension; the caller stores it with [`save`], possibly
/// in the same transaction as the payment.
pub struct PanelExtension {
    pub tg_id: i64,
    pub user: RemnaUser,
    pub expire_at: DateTime<Utc>,
}

/// Creates the panel user or extends the existing one by `days`.
///
/// `traffic_bytes = Some(..)` starts a new traffic period with that limit (a purchase);
/// `None` only adds days and leaves the current limit and usage alone (vouchers, bonuses).
///
/// The panel receives an absolute expiry computed from the stored one, so repeating
/// the call before [`save`] succeeds sets the same date: retries are safe.
pub async fn extend_on_panel(
    ctx: &AppContext,
    tg_id: i64,
    days: i64,
    traffic_bytes: Option<i64>,
) -> Result<PanelExtension> {
    let username = panel_username(tg_id);
    let current = subscriptions::get_expiry(tg_id, &ctx.pool).await?;
    let expire_at = extended_expiry(current, Utc::now(), days);

    let created = ctx
        .panel
        .create_user(CreateUserPayload {
            username: username.clone(),
            expire_at,
            traffic_limit_bytes: traffic_bytes.unwrap_or(ctx.config.traffic_limit_bytes),
            hwid_device_limit: ctx.config.device_limit,
            internal_squad_uuids: squads(ctx),
        })
        .await?;

    let user = match created {
        Some(user) => user,
        None => {
            let user = ctx
                .panel
                .update_user(UpdateUserPayload {
                    username,
                    expire_at,
                    traffic_limit_bytes: traffic_bytes,
                    status: "ACTIVE".into(),
                    active_internal_squads: squads(ctx),
                })
                .await?;

            // A purchase starts a fresh traffic period; a failed reset must not lose the payment.
            if traffic_bytes.is_some()
                && let Err(e) = ctx.panel.reset_user_traffic(user.id).await
            {
                error!("❌ reset_user_traffic tg_id={} err={:#}", tg_id, e);
            }
            user
        }
    };

    Ok(PanelExtension {
        tg_id,
        user,
        expire_at,
    })
}

pub async fn save<'e>(
    ext: &PanelExtension,
    plan_id: Option<i32>,
    db: impl PgExecutor<'e>,
) -> Result<()> {
    subscriptions::upsert(
        NewSubscription {
            tg_id: ext.tg_id,
            plan_id,
            rw_username: &ext.user.username,
            rw_short_uuid: &ext.user.short_uuid,
            sub_url: &ext.user.subscription_url,
            expires_at: ext.expire_at,
        },
        db,
    )
    .await
}

impl From<PanelExtension> for ActivationResult {
    fn from(ext: PanelExtension) -> Self {
        Self {
            subscription_url: ext.user.subscription_url,
            expire_at: ext.expire_at,
        }
    }
}

/// Adds free days (vouchers, referral bonuses) without touching traffic.
pub async fn add_days(ctx: &AppContext, tg_id: i64, days: i64) -> Result<ActivationResult> {
    let _guard = ctx.lock_user(tg_id).await;
    let ext = extend_on_panel(ctx, tg_id, days, None).await?;
    save(&ext, None, &ctx.pool).await?;
    info!(
        "✅ Подписка продлена на {} дн., tg_id={} до={}",
        days,
        tg_id,
        ext.expire_at.format("%d.%m.%Y")
    );
    Ok(ext.into())
}

// ─── Trial ────────────────────────────────────────────────────────────────────

pub async fn activate_trial(ctx: &AppContext, tg_id: i64) -> Result<TrialOutcome> {
    let _guard = ctx.lock_user(tg_id).await;
    if !db_user::claim_trial(tg_id, &ctx.pool).await? {
        return Ok(TrialOutcome::AlreadyUsed);
    }

    let expire_at = Utc::now() + Duration::days(ctx.config.trial_days);
    let created = ctx
        .panel
        .create_user(CreateUserPayload {
            username: panel_username(tg_id),
            expire_at,
            traffic_limit_bytes: ctx.config.trial_traffic_limit_bytes,
            hwid_device_limit: ctx.config.device_limit,
            internal_squad_uuids: squads(ctx),
        })
        .await;

    let user = match created {
        Ok(Some(user)) => user,
        // The panel already knows this user: a trial would overwrite a paid subscription.
        Ok(None) => return Ok(TrialOutcome::AlreadyUsed),
        Err(e) => {
            if let Err(release) = db_user::release_trial(tg_id, &ctx.pool).await {
                error!("❌ release_trial tg_id={} err={:#}", tg_id, release);
            }
            return Err(e);
        }
    };

    let ext = PanelExtension {
        tg_id,
        user,
        expire_at,
    };
    save(&ext, None, &ctx.pool).await?;

    info!("✅ Триал активирован, tg_id={}", tg_id);
    Ok(TrialOutcome::Activated(ext.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn extends_active_subscription_from_its_expiry() {
        let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let current = now + Duration::days(5);
        assert_eq!(
            extended_expiry(Some(current), now, 30),
            current + Duration::days(30)
        );
    }

    #[test]
    fn expired_subscription_restarts_from_now() {
        let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        assert_eq!(
            extended_expiry(Some(now - Duration::days(5)), now, 30),
            now + Duration::days(30)
        );
        assert_eq!(extended_expiry(None, now, 7), now + Duration::days(7));
    }
}

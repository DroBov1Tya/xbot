//! Mini App API over real HTTP: authentication, input validation, limits, headers.

mod common;

use common::*;
use serde_json::{Value, json};
use sqlx::PgPool;

use xbot::app::webapp::{self, auth};

const BUYER: i64 = 3;

struct Api {
    base: String,
    http: reqwest::Client,
    bot_uuid: uuid::Uuid,
    token: String,
}

impl Api {
    fn init_data(&self, tg_id: i64, token: &str) -> String {
        let user = json!({"id": tg_id, "first_name": "Ann", "language_code": "en"}).to_string();
        let now = chrono::Utc::now().timestamp().to_string();
        auth::sign(&[("auth_date", &now), ("user", &user)], token)
    }

    async fn call(
        &self,
        method: reqwest::Method,
        path: &str,
        init_data: &str,
        body: Option<Value>,
    ) -> (u16, Value) {
        let mut req = self
            .http
            .request(method, format!("{}{}", self.base, path))
            .header("Authorization", format!("tma {init_data}"))
            .header("X-Bot", self.bot_uuid.to_string());
        if let Some(body) = body {
            req = req.json(&body);
        }
        let resp = req.send().await.unwrap();
        let status = resp.status().as_u16();
        let body = resp.json().await.unwrap_or(Value::Null);
        (status, body)
    }
}

/// The Mini App only trusts bots owned by admins (or the main bot).
async fn start(h: &Harness) -> Api {
    start_with_owner(h, true).await
}

async fn start_with_owner(h: &Harness, owner_is_admin: bool) -> Api {
    let pool = &h.ctx.pool;
    user(pool, 1).await;
    if owner_is_admin {
        xbot::app::database::user::sync_admins(&[1], pool)
            .await
            .unwrap();
    }
    let bot_uuid = bot(pool, 1, 50).await;
    let token: String = sqlx::query_scalar("SELECT bot_token FROM tg_bots WHERE bot_uuid = $1")
        .bind(bot_uuid)
        .fetch_one(pool)
        .await
        .unwrap();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let app = webapp::app(h.ctx.clone());
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    Api {
        base,
        http: reqwest::Client::new(),
        bot_uuid,
        token,
    }
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn signed_user_gets_profile_and_security_headers(pool: PgPool) {
    let h = harness(pool).await;
    let api = start(&h).await;

    let (status, me) = api
        .call(
            reqwest::Method::GET,
            "/api/me",
            &api.init_data(BUYER, &api.token),
            None,
        )
        .await;
    assert_eq!(status, 200, "{me}");
    assert_eq!(me["user"]["tg_id"], BUYER);
    assert_eq!(me["trial"]["available"], true);
    assert_eq!(me["tos"]["accepted"], false);
    assert!(me["plans"].as_array().unwrap().len() >= 4);
    assert_eq!(me["assets"], json!(["USDT", "BTC", "LTC", "TON"]));

    let page = api.http.get(format!("{}/", api.base)).send().await.unwrap();
    let csp = page.headers()["content-security-policy"]
        .to_str()
        .unwrap()
        .to_string();
    assert!(csp.contains("default-src 'none'"));
    assert!(csp.contains("frame-ancestors https://web.telegram.org"));
    assert_eq!(page.headers()["x-content-type-options"], "nosniff");
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn forged_or_foreign_signatures_are_rejected(pool: PgPool) {
    let h = harness(pool).await;
    let api = start(&h).await;

    // Signed with another bot's token.
    let (status, body) = api
        .call(
            reqwest::Method::GET,
            "/api/me",
            &api.init_data(BUYER, "999:other"),
            None,
        )
        .await;
    assert_eq!(status, 401);
    assert_eq!(body["code"], "unauthorized");

    // No credentials at all.
    let resp = api
        .http
        .get(format!("{}/api/me", api.base))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status().as_u16(), 401);
    assert_eq!(
        resp.headers()["content-type"].to_str().unwrap(),
        "application/problem+json"
    );

    // A user id swapped after signing.
    let forged = api
        .init_data(BUYER, &api.token)
        .replace("%22id%22%3A3", "%22id%22%3A1");
    let (status, _) = api
        .call(reqwest::Method::GET, "/api/me", &forged, None)
        .await;
    assert_eq!(status, 401);
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn writes_require_tos_and_strict_bodies(pool: PgPool) {
    let h = harness(pool).await;
    mount_panel_ok(&h.panel).await;
    let api = start(&h).await;
    let auth = api.init_data(BUYER, &api.token);

    let (status, body) = api
        .call(reqwest::Method::POST, "/api/trial", &auth, None)
        .await;
    assert_eq!((status, body["code"].as_str()), (428, Some("tos_required")));

    let (status, _) = api
        .call(reqwest::Method::POST, "/api/tos", &auth, None)
        .await;
    assert_eq!(status, 200);

    let (status, _) = api
        .call(reqwest::Method::POST, "/api/trial", &auth, None)
        .await;
    assert_eq!(status, 200);
    let (status, body) = api
        .call(reqwest::Method::POST, "/api/trial", &auth, None)
        .await;
    assert_eq!((status, body["code"].as_str()), (409, Some("trial_used")));

    // Unknown fields (e.g. a client-chosen amount) are refused outright.
    let (status, _) = api
        .call(
            reqwest::Method::POST,
            "/api/pay/crypto",
            &auth,
            Some(json!({"plan": "month", "asset": "USDT", "amount": "0.01"})),
        )
        .await;
    assert_eq!(status, 422);

    let (status, body) = api
        .call(
            reqwest::Method::POST,
            "/api/pay/crypto",
            &auth,
            Some(json!({"plan": "forever", "asset": "USDT"})),
        )
        .await;
    assert_eq!(
        (status, body["code"].as_str()),
        (422, Some("plan_unavailable"))
    );
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn write_endpoints_are_rate_limited(pool: PgPool) {
    let h = harness(pool).await;
    let api = start(&h).await;
    let auth = api.init_data(BUYER, &api.token);

    let mut statuses = Vec::new();
    for _ in 0..12 {
        let (status, _) = api
            .call(reqwest::Method::POST, "/api/tos", &auth, None)
            .await;
        statuses.push(status);
    }
    assert!(statuses[..10].iter().all(|s| *s == 200), "{statuses:?}");
    assert_eq!(statuses[10..], [429, 429]);
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn bots_of_untrusted_owners_cannot_sign_sessions(pool: PgPool) {
    // Their owner holds the token and could sign initData for any user.
    let h = harness(pool).await;
    let api = start_with_owner(&h, false).await;

    let (status, body) = api
        .call(
            reqwest::Method::GET,
            "/api/me",
            &api.init_data(BUYER, &api.token),
            None,
        )
        .await;
    assert_eq!((status, body["code"].as_str()), (401, Some("unauthorized")));
}

//! Shared fixtures: a migrated database (from `sqlx::test`), mocked Remnawave and
//! CryptoBot servers, and an `AppContext` wired to them.

#![allow(dead_code)]

use std::sync::Arc;

use serde_json::json;
use sqlx::PgPool;
use tokio::sync::mpsc::Receiver;
use uuid::Uuid;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use xbot::app::context::AppContext;
use xbot::app::utils::notify::{self, PaymentNotification};
use xbot::config::Config;

pub const ADMIN_TG: i64 = 1000;

pub struct Harness {
    pub ctx: Arc<AppContext>,
    pub notifications: Receiver<PaymentNotification>,
    pub panel: MockServer,
    pub cryptobot: MockServer,
}

pub async fn harness(pool: PgPool) -> Harness {
    let panel = MockServer::start().await;
    let cryptobot = MockServer::start().await;

    let config = Config::for_tests(&[
        ("REMNAWAVE_URL", &panel.uri()),
        ("CRYPTOBOT_URL", &cryptobot.uri()),
        ("ADMIN_IDS", "1000"),
        ("REFERRAL_PCT", "15"),
        ("REFERRAL_BONUS_DAYS", "7"),
    ]);

    let (tx, rx) = notify::create_channel();
    let ctx = AppContext::new(config, pool, tx).expect("context");

    Harness {
        ctx,
        notifications: rx,
        panel,
        cryptobot,
    }
}

fn panel_user(username: &str, expire_at: &str) -> serde_json::Value {
    json!({
        "response": {
            "id": 77,
            "shortUuid": format!("short-{username}"),
            "username": username,
            "expireAt": expire_at,
            "subscriptionUrl": format!("https://panel.test/sub/{username}"),
        }
    })
}

/// A panel that accepts every create/update and echoes the requested expiry.
pub async fn mount_panel_ok(server: &MockServer) {
    let echo = |req: &Request| {
        let body: serde_json::Value = req.body_json().unwrap();
        ResponseTemplate::new(201).set_body_json(panel_user(
            body["username"].as_str().unwrap(),
            body["expireAt"].as_str().unwrap(),
        ))
    };
    Mock::given(method("POST"))
        .and(path("/api/users"))
        .respond_with(echo)
        .mount(server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/users"))
        .respond_with(echo)
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(r"^/api/users/\d+/actions/reset-traffic$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"response": {}})))
        .mount(server)
        .await;
}

pub async fn mount_panel_down(server: &MockServer) {
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(503))
        .mount(server)
        .await;
}

// ─── Data ─────────────────────────────────────────────────────────────────────

pub async fn user(pool: &PgPool, tg_id: i64) -> i64 {
    sqlx::query_scalar("INSERT INTO users (tg_id) VALUES ($1) RETURNING id")
        .bind(tg_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// A bot owned by `owner_tg_id` with `owner_pct` share and default prices.
pub async fn bot(pool: &PgPool, owner_tg_id: i64, owner_pct: i32) -> Uuid {
    let token = format!("{}:token-{}", owner_tg_id, Uuid::new_v4());
    let bot_uuid = xbot::app::database::bot::insert_new_bot("test_bot", &token, owner_tg_id, pool)
        .await
        .unwrap();
    sqlx::query("UPDATE tg_bots SET owner_pct = $2 WHERE bot_uuid = $1")
        .bind(bot_uuid)
        .bind(owner_pct)
        .execute(pool)
        .await
        .unwrap();
    bot_uuid
}

pub async fn balance(pool: &PgPool, tg_id: i64) -> rust_decimal::Decimal {
    sqlx::query_scalar("SELECT balance_usd FROM users WHERE tg_id = $1")
        .bind(tg_id)
        .fetch_one(pool)
        .await
        .unwrap()
}

pub async fn invoice_status(pool: &PgPool, id: i64) -> String {
    sqlx::query_scalar("SELECT status FROM invoices WHERE id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

pub fn dec(s: &str) -> rust_decimal::Decimal {
    s.parse().unwrap()
}

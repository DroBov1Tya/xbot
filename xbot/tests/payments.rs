//! Payment flows against a real Postgres and mocked Remnawave / CryptoBot.

mod common;

use common::*;
use serde_json::json;
use sqlx::PgPool;
use wiremock::matchers::{body_partial_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

use xbot::app::database::plans;
use xbot::app::domain::{Asset, PlanCode};
use xbot::app::services::payments_service;

const OWNER: i64 = 1;
const REFERRER: i64 = 2;
const BUYER: i64 = 3;

async fn month_plan(h: &Harness, bot: uuid::Uuid) -> plans::PlanWithBotPrice {
    plans::find(bot, PlanCode::Month, &h.ctx.pool)
        .await
        .unwrap()
        .unwrap()
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn stars_payment_activates_once_and_pays_shares_once(pool: PgPool) {
    let mut h = harness(pool).await;
    mount_panel_ok(&h.panel).await;
    let pool = &h.ctx.pool;

    user(pool, OWNER).await;
    user(pool, REFERRER).await;
    user(pool, BUYER).await;
    let bot = bot(pool, OWNER, 50).await;
    assert!(
        xbot::app::database::referrals::create(REFERRER, BUYER, 7, pool)
            .await
            .unwrap()
    );

    let plan = month_plan(&h, bot).await;
    let invoice = payments_service::record_stars_payment(
        &h.ctx,
        BUYER,
        bot,
        &plan,
        "charge-1",
        231,
        plan.bot_price,
    )
    .await
    .unwrap()
    .expect("first record");

    // The same charge delivered again is ignored.
    assert!(
        payments_service::record_stars_payment(
            &h.ctx,
            BUYER,
            bot,
            &plan,
            "charge-1",
            231,
            plan.bot_price
        )
        .await
        .unwrap()
        .is_none()
    );

    // Two activations racing (handler + worker): exactly one does the work.
    let (a, b) = tokio::join!(
        payments_service::activate_invoice(&h.ctx, invoice),
        payments_service::activate_invoice(&h.ctx, invoice),
    );
    a.unwrap();
    b.unwrap();
    // A later retry is a no-op too.
    payments_service::activate_invoice(&h.ctx, invoice)
        .await
        .unwrap();

    assert_eq!(invoice_status(pool, invoice).await, "paid");
    assert_eq!(balance(pool, OWNER).await, dec("1.50")); // 50% of 3.00
    assert_eq!(balance(pool, REFERRER).await, dec("0.45")); // 15% of 3.00

    let shares: i64 = sqlx::query_scalar("SELECT count(*) FROM transactions WHERE invoice_id = $1")
        .bind(invoice)
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(shares, 2);

    let note = h.notifications.recv().await.expect("buyer notification");
    assert_eq!(note.tg_id, BUYER);
    assert_eq!(note.referrer_tg_id, Some(REFERRER));
    assert!(h.notifications.try_recv().is_err(), "notified only once");

    // The buyer got 30 days; the referrer got the 7 bonus days.
    let days_left = |tg: i64| async move {
        let expires: chrono::DateTime<chrono::Utc> = sqlx::query_scalar(
            "SELECT s.expires_at FROM subscriptions s JOIN users u ON u.id = s.user_id WHERE u.tg_id = $1",
        )
        .bind(tg)
        .fetch_one(pool)
        .await
        .unwrap();
        (expires - chrono::Utc::now()).num_hours() / 24
    };
    assert_eq!(days_left(BUYER).await, 29);
    assert_eq!(days_left(REFERRER).await, 6);
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn failed_activation_is_retried_until_it_succeeds(pool: PgPool) {
    let h = harness(pool).await;
    let pool = &h.ctx.pool;
    user(pool, OWNER).await;
    user(pool, BUYER).await;
    let bot = bot(pool, OWNER, 50).await;
    let plan = month_plan(&h, bot).await;

    let invoice = payments_service::record_stars_payment(
        &h.ctx,
        BUYER,
        bot,
        &plan,
        "charge-2",
        231,
        plan.bot_price,
    )
    .await
    .unwrap()
    .unwrap();

    mount_panel_down(&h.panel).await;
    assert!(
        payments_service::activate_invoice(&h.ctx, invoice)
            .await
            .is_err()
    );

    let (status, attempts, error): (String, i32, Option<String>) = sqlx::query_as(
        "SELECT status, activation_attempts, last_error FROM invoices WHERE id = $1",
    )
    .bind(invoice)
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(status, "confirmed");
    assert_eq!(attempts, 1);
    assert!(error.unwrap().contains("503"));
    assert_eq!(
        balance(pool, OWNER).await,
        dec("0"),
        "no share without activation"
    );

    h.panel.reset().await;
    mount_panel_ok(&h.panel).await;
    payments_service::activate_confirmed(&h.ctx).await.unwrap();

    assert_eq!(invoice_status(pool, invoice).await, "paid");
    assert_eq!(balance(pool, OWNER).await, dec("1.50"));
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn crypto_invoice_amount_is_computed_on_the_server(pool: PgPool) {
    let h = harness(pool).await;
    let pool = &h.ctx.pool;
    user(pool, OWNER).await;
    user(pool, BUYER).await;
    let bot = bot(pool, OWNER, 50).await;

    // The month plan costs 3.00 USD; with BTC at 100 000 USD that is 0.00003 BTC,
    // but BTC is only offered for long plans.
    sqlx::query("INSERT INTO crypto_rates (ticker, usd_price) VALUES ('BTC', 100000)")
        .execute(pool)
        .await
        .unwrap();

    Mock::given(method("POST"))
        .and(path("/api/createInvoice"))
        .and(body_partial_json(json!({"asset": "USDT", "amount": "3"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ok": true,
            "result": {
                "invoice_id": 555,
                "status": "active",
                "bot_invoice_url": "https://t.me/CryptoBot?start=IV555",
                "expiration_date": "2030-01-01T00:00:00.000Z"
            }
        })))
        .expect(1)
        .mount(&h.cryptobot)
        .await;

    let url = payments_service::create_cryptobot_invoice(
        &h.ctx,
        BUYER,
        bot,
        Asset::Usdt,
        PlanCode::Month,
        "1 month",
    )
    .await
    .unwrap();
    assert_eq!(url.as_str(), "https://t.me/CryptoBot?start=IV555");

    let (amount_usd, asset_amount): (rust_decimal::Decimal, rust_decimal::Decimal) =
        sqlx::query_as(
            "SELECT amount_usd, asset_amount FROM invoices WHERE provider_invoice_id = '555'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(amount_usd, dec("3.00"));
    assert_eq!(asset_amount, dec("3"));

    let err = payments_service::create_cryptobot_invoice(
        &h.ctx,
        BUYER,
        bot,
        Asset::Btc,
        PlanCode::Month,
        "1 month",
    )
    .await
    .unwrap_err();
    assert!(err.to_string().contains("not offered"));
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn polling_confirms_paid_invoices_of_every_bot(pool: PgPool) {
    let mut h = harness(pool).await;
    mount_panel_ok(&h.panel).await;
    let pool = &h.ctx.pool;

    user(pool, OWNER).await;
    user(pool, 9).await;
    user(pool, BUYER).await;
    let bot_a = bot(pool, OWNER, 50).await;
    let bot_b = bot(pool, 9, 20).await;

    for (id, bot) in [("701", bot_a), ("702", bot_b)] {
        sqlx::query(
            r#"
            INSERT INTO invoices (user_id, bot_uuid, plan_id, provider, provider_invoice_id, amount_usd, asset, status)
            SELECT id, $2, 1, 'cryptobot', $1, 10.00, 'USDT', 'pending' FROM users WHERE tg_id = 3
            "#,
        )
        .bind(id)
        .bind(bot)
        .execute(pool)
        .await
        .unwrap();
    }

    Mock::given(method("GET"))
        .and(path("/api/getInvoices"))
        .and(query_param("invoice_ids", "701,702"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ok": true,
            "result": {"items": [
                {"invoice_id": 701, "status": "paid"},
                {"invoice_id": 702, "status": "expired"}
            ]}
        })))
        .mount(&h.cryptobot)
        .await;

    payments_service::poll_cryptobot(&h.ctx).await.unwrap();
    payments_service::activate_confirmed(&h.ctx).await.unwrap();

    let status = |id: &'static str| async move {
        sqlx::query_scalar::<_, String>(
            "SELECT status FROM invoices WHERE provider_invoice_id = $1",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
    };
    assert_eq!(status("701").await, "paid");
    assert_eq!(status("702").await, "expired");

    // The share goes to the owner of the bot the invoice was created in.
    assert_eq!(balance(pool, OWNER).await, dec("5.00"));
    assert_eq!(balance(pool, 9).await, dec("0"));

    let note = h.notifications.recv().await.unwrap();
    assert_eq!(note.bot_uuid, bot_a);
}

#[sqlx::test(migrator = "xbot::app::database::postgres::MIGRATOR")]
async fn stale_crypto_rates_are_not_used_for_prices(pool: PgPool) {
    let h = harness(pool).await;
    let pool = &h.ctx.pool;
    user(pool, OWNER).await;
    let bot = bot(pool, OWNER, 50).await;

    // A six-month-old TON price must never price an invoice.
    sqlx::query(
        "INSERT INTO crypto_rates (ticker, usd_price, updated_at) VALUES ('TON', 1.706, now() - interval '180 days')",
    )
    .execute(pool)
    .await
    .unwrap();
    assert!(
        payments_service::crypto_quotes(&h.ctx, Asset::Ton, bot)
            .await
            .is_err()
    );

    sqlx::query(
        "UPDATE crypto_rates SET usd_price = 0.75, updated_at = now() WHERE ticker = 'TON'",
    )
    .execute(pool)
    .await
    .unwrap();
    let quotes = payments_service::crypto_quotes(&h.ctx, Asset::Ton, bot)
        .await
        .unwrap();
    let month = quotes.iter().find(|q| q.plan == PlanCode::Month).unwrap();
    assert_eq!(month.amount, dec("4")); // 3.00 USD / 0.75
}

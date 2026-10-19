use anyhow::{Error, Result};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use tracing::{error, info};

// Invoice lifecycle:
//   pending ──(provider says paid)──▶ confirmed ──(claimed)──▶ activating ──▶ paid
//      │                                  ▲                        │
//      └──▶ expired                       └──── activation failed ─┘
//
// `paid` is final: the subscription is active and shares are credited.
// `confirmed` invoices are retried until activation succeeds.

pub mod status {
    pub const PENDING: &str = "pending";
    pub const CONFIRMED: &str = "confirmed";
    pub const ACTIVATING: &str = "activating";
    pub const PAID: &str = "paid";
    pub const EXPIRED: &str = "expired";
}

pub mod provider {
    pub const CRYPTOBOT: &str = "cryptobot";
    pub const STARS: &str = "stars";
}

#[derive(Debug, FromRow)]
pub struct InvoiceDetails {
    pub id: i64,
    pub tg_id: i64,
    pub bot_uuid: String,
    pub plan_id: Option<i32>,
    /// Price in USD at the time the invoice was created.
    pub amount: Decimal,
}

pub struct NewCryptobotInvoice<'a> {
    pub tg_id: i64,
    pub bot_uuid: &'a str,
    pub plan_id: i32,
    pub provider_invoice_id: &'a str,
    pub amount_usd: Decimal,
    pub asset: &'a str,
    pub expires_at: Option<DateTime<Utc>>,
}

// ─── Create ───────────────────────────────────────────────────────────────────

pub async fn create_cryptobot(invoice: NewCryptobotInvoice<'_>, pool: &PgPool) -> Result<()> {
    let sql = r#"
        INSERT INTO invoices
            (user_id, bot_uuid, plan_id, provider, provider_invoice_id, amount, currency, status, expires_at)
        VALUES (
            (SELECT id FROM users WHERE tg_id = $1),
            $2, $3, $4, $5, $6, $7, $8, $9
        )
    "#;

    sqlx::query(sql)
        .bind(invoice.tg_id)
        .bind(invoice.bot_uuid)
        .bind(invoice.plan_id)
        .bind(provider::CRYPTOBOT)
        .bind(invoice.provider_invoice_id)
        .bind(invoice.amount_usd)
        .bind(invoice.asset)
        .bind(status::PENDING)
        .bind(invoice.expires_at)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Сохранение инвойса ID={} tg_id={} plan_id={}",
                invoice.provider_invoice_id, invoice.tg_id, invoice.plan_id
            );
        })
        .map_err(|e| {
            error!(
                "❌ Сохранение инвойса ID={} tg_id={} err={}",
                invoice.provider_invoice_id, invoice.tg_id, e
            );
            Error::new(e)
        })
}

/// Records a Telegram Stars payment as a confirmed invoice.
/// Returns `None` when this charge was already recorded (duplicate update).
pub async fn insert_stars_payment(
    tg_id: i64,
    bot_uuid: &str,
    plan_id: i32,
    charge_id: &str,
    amount_usd: Decimal,
    pool: &PgPool,
) -> Result<Option<i64>> {
    let sql = r#"
        INSERT INTO invoices
            (user_id, bot_uuid, plan_id, provider, provider_invoice_id, amount, currency, status)
        SELECT u.id, $2, $3, $4, $5, $6, 'XTR', $7
        FROM users u
        WHERE u.tg_id = $1
          AND NOT EXISTS (
              SELECT 1 FROM invoices
              WHERE provider = $4 AND provider_invoice_id = $5
          )
        RETURNING id
    "#;

    let id = sqlx::query_scalar(sql)
        .bind(tg_id)
        .bind(bot_uuid)
        .bind(plan_id)
        .bind(provider::STARS)
        .bind(charge_id)
        .bind(amount_usd)
        .bind(status::CONFIRMED)
        .fetch_optional(pool)
        .await?;

    Ok(id)
}

// ─── Provider polling ─────────────────────────────────────────────────────────

pub async fn get_pending_cryptobot(pool: &PgPool) -> Result<Vec<String>> {
    let ids = sqlx::query_scalar(
        r#"
        SELECT provider_invoice_id
        FROM invoices
        WHERE provider = $1 AND status = $2
        "#,
    )
    .bind(provider::CRYPTOBOT)
    .bind(status::PENDING)
    .fetch_all(pool)
    .await?;

    Ok(ids)
}

pub async fn set_status_if_pending(
    provider_invoice_id: &str,
    new_status: &str,
    pool: &PgPool,
) -> Result<bool> {
    let result = sqlx::query(
        r#"
        UPDATE invoices
        SET status = $1
        WHERE provider = $2
          AND provider_invoice_id = $3
          AND status = $4
        "#,
    )
    .bind(new_status)
    .bind(provider::CRYPTOBOT)
    .bind(provider_invoice_id)
    .bind(status::PENDING)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() > 0)
}

// ─── Activation queue ─────────────────────────────────────────────────────────

pub async fn list_confirmed(pool: &PgPool) -> Result<Vec<i64>> {
    let ids = sqlx::query_scalar("SELECT id FROM invoices WHERE status = $1 ORDER BY id")
        .bind(status::CONFIRMED)
        .fetch_all(pool)
        .await?;
    Ok(ids)
}

/// Atomically takes a confirmed invoice for activation, so no invoice is activated twice.
pub async fn claim_confirmed(id: i64, pool: &PgPool) -> Result<Option<InvoiceDetails>> {
    let details = sqlx::query_as(
        r#"
        UPDATE invoices i
        SET status = $2
        FROM users u
        WHERE i.id = $1
          AND i.status = $3
          AND u.id = i.user_id
        RETURNING i.id, u.tg_id, i.bot_uuid, i.plan_id, i.amount
        "#,
    )
    .bind(id)
    .bind(status::ACTIVATING)
    .bind(status::CONFIRMED)
    .fetch_optional(pool)
    .await?;

    Ok(details)
}

/// Moves a claimed invoice to `paid`, or back to `confirmed` for a retry.
pub async fn finish_activation(id: i64, activated: bool, pool: &PgPool) -> Result<()> {
    let next = if activated {
        status::PAID
    } else {
        status::CONFIRMED
    };

    sqlx::query("UPDATE invoices SET status = $2 WHERE id = $1 AND status = $3")
        .bind(id)
        .bind(next)
        .bind(status::ACTIVATING)
        .execute(pool)
        .await?;

    Ok(())
}

/// Invoices left in `activating` by a crash are returned to the queue on startup.
pub async fn requeue_interrupted(pool: &PgPool) -> Result<u64> {
    let result = sqlx::query("UPDATE invoices SET status = $1 WHERE status = $2")
        .bind(status::CONFIRMED)
        .bind(status::ACTIVATING)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}

// ─── Balance ledger ───────────────────────────────────────────────────────────

/// Adds `amount` to the user's balance and records it in `transactions`.
pub async fn credit_balance(
    tx: &mut Transaction<'_, Postgres>,
    user_uuid: &str,
    bot_uuid: &str,
    amount: Decimal,
    tx_type: &str,
    description: &str,
) -> Result<()> {
    let tg_id: Option<i64> = sqlx::query_scalar(
        "UPDATE users SET balance = balance + $1 WHERE uuid = $2 RETURNING tg_id",
    )
    .bind(amount)
    .bind(user_uuid)
    .fetch_optional(&mut **tx)
    .await?;

    let Some(tg_id) = tg_id else {
        anyhow::bail!("credit_balance: user uuid={} not found", user_uuid);
    };

    sqlx::query(
        r#"
        INSERT INTO transactions (user_id, bot_uuid, amount, tx_type, description)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(tg_id)
    .bind(bot_uuid)
    .bind(amount)
    .bind(tx_type)
    .bind(description)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

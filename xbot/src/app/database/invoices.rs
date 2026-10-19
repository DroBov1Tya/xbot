use anyhow::Result;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

// Invoice lifecycle (see migrations/0001_init.sql):
//   pending ─▶ confirmed ─▶ activating ─▶ paid
//      │           ▲             │
//      ▼           └── retry ────┘
//   expired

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

/// An invoice taken for activation.
#[derive(Debug, FromRow)]
pub struct ClaimedInvoice {
    pub id: i64,
    pub tg_id: i64,
    pub bot_uuid: Uuid,
    pub plan_id: Option<i32>,
    pub amount_usd: Decimal,
}

pub struct NewInvoice<'a> {
    pub tg_id: i64,
    pub bot_uuid: Uuid,
    pub plan_id: i32,
    pub provider: &'static str,
    pub provider_invoice_id: &'a str,
    pub amount_usd: Decimal,
    pub asset: &'a str,
    pub asset_amount: Option<Decimal>,
    pub status: &'static str,
    pub expires_at: Option<DateTime<Utc>>,
}

// ─── Create ───────────────────────────────────────────────────────────────────

/// Stores an invoice. Returns `None` when the provider id is already known, which
/// makes repeated payment updates harmless.
pub async fn insert(invoice: NewInvoice<'_>, pool: &PgPool) -> Result<Option<i64>> {
    let id = sqlx::query_scalar(
        r#"
        INSERT INTO invoices
            (user_id, bot_uuid, plan_id, provider, provider_invoice_id,
             amount_usd, asset, asset_amount, status, expires_at,
             paid_at)
        SELECT id, $2, $3, $4, $5, $6, $7, $8, $9, $10,
               CASE WHEN $9 = 'confirmed' THEN now() END
        FROM users WHERE tg_id = $1
        ON CONFLICT (provider, provider_invoice_id) DO NOTHING
        RETURNING id
        "#,
    )
    .bind(invoice.tg_id)
    .bind(invoice.bot_uuid)
    .bind(invoice.plan_id)
    .bind(invoice.provider)
    .bind(invoice.provider_invoice_id)
    .bind(invoice.amount_usd)
    .bind(invoice.asset)
    .bind(invoice.asset_amount)
    .bind(invoice.status)
    .bind(invoice.expires_at)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

// ─── Provider polling ─────────────────────────────────────────────────────────

pub async fn pending_cryptobot_ids(pool: &PgPool) -> Result<Vec<String>> {
    let ids = sqlx::query_scalar(
        "SELECT provider_invoice_id FROM invoices WHERE provider = $1 AND status = $2",
    )
    .bind(provider::CRYPTOBOT)
    .bind(status::PENDING)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

/// Applies the provider status to a pending invoice; returns whether it changed.
pub async fn resolve_pending(
    provider_invoice_id: &str,
    new_status: &str,
    pool: &PgPool,
) -> Result<bool> {
    let changed = sqlx::query(
        r#"
        UPDATE invoices
        SET status  = $1,
            paid_at = CASE WHEN $1 = 'confirmed' THEN now() END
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
    .await?
    .rows_affected();
    Ok(changed > 0)
}

// ─── Activation queue ─────────────────────────────────────────────────────────

pub async fn confirmed_ids(pool: &PgPool) -> Result<Vec<i64>> {
    let ids = sqlx::query_scalar("SELECT id FROM invoices WHERE status = $1 ORDER BY id")
        .bind(status::CONFIRMED)
        .fetch_all(pool)
        .await?;
    Ok(ids)
}

/// Atomically takes a confirmed invoice for activation, so no invoice is activated twice.
pub async fn claim(id: i64, pool: &PgPool) -> Result<Option<ClaimedInvoice>> {
    let invoice = sqlx::query_as::<_, ClaimedInvoice>(
        r#"
        UPDATE invoices i
        SET status = $2,
            activation_attempts = i.activation_attempts + 1
        FROM users u
        WHERE i.id = $1
          AND i.status = $3
          AND u.id = i.user_id
        RETURNING i.id, u.tg_id, i.bot_uuid, i.plan_id, i.amount_usd
        "#,
    )
    .bind(id)
    .bind(status::ACTIVATING)
    .bind(status::CONFIRMED)
    .fetch_optional(pool)
    .await?;
    Ok(invoice)
}

/// Final step of a successful activation, inside the activation transaction.
pub async fn mark_paid(id: i64, tx: &mut Transaction<'_, Postgres>) -> Result<()> {
    sqlx::query("UPDATE invoices SET status = $2, last_error = NULL WHERE id = $1 AND status = $3")
        .bind(id)
        .bind(status::PAID)
        .bind(status::ACTIVATING)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

/// Returns a claimed invoice to the queue with the reason it failed.
pub async fn release(id: i64, error: &str, pool: &PgPool) -> Result<()> {
    sqlx::query(
        "UPDATE invoices SET status = $2, last_error = left($3, 1000) WHERE id = $1 AND status = $4",
    )
    .bind(id)
    .bind(status::CONFIRMED)
    .bind(error)
    .bind(status::ACTIVATING)
    .execute(pool)
    .await?;
    Ok(())
}

/// Invoices left in `activating` by a crash are returned to the queue on startup.
pub async fn requeue_interrupted(pool: &PgPool) -> Result<u64> {
    let count = sqlx::query("UPDATE invoices SET status = $1 WHERE status = $2")
        .bind(status::CONFIRMED)
        .bind(status::ACTIVATING)
        .execute(pool)
        .await?
        .rows_affected();
    Ok(count)
}

// ─── Balance ledger ───────────────────────────────────────────────────────────

/// Credits a share of `invoice_id` to `user_id`. A share is credited at most once
/// per invoice and type, so a retried activation cannot pay it twice.
pub async fn credit_share(
    user_id: i64,
    bot_uuid: Uuid,
    invoice_id: i64,
    amount_usd: Decimal,
    tx_type: &str,
    tx: &mut Transaction<'_, Postgres>,
) -> Result<bool> {
    let inserted = sqlx::query(
        r#"
        INSERT INTO transactions (user_id, bot_uuid, invoice_id, amount_usd, tx_type)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (invoice_id, tx_type) DO NOTHING
        "#,
    )
    .bind(user_id)
    .bind(bot_uuid)
    .bind(invoice_id)
    .bind(amount_usd)
    .bind(tx_type)
    .execute(&mut **tx)
    .await?
    .rows_affected()
        > 0;

    if inserted {
        sqlx::query("UPDATE users SET balance_usd = balance_usd + $1 WHERE id = $2")
            .bind(amount_usd)
            .bind(user_id)
            .execute(&mut **tx)
            .await?;
    }
    Ok(inserted)
}

use anyhow::{Error, Result};
use chrono::DateTime;
use rust_decimal::Decimal;
use sqlx::PgPool;
use sqlx::Row;
use tracing::{error, info};

use crate::app::gateway::cryptobot;

pub struct InvoiceDetails {
    pub tg_id: i64,
    pub bot_uuid: String,
    pub plan_id: Option<i32>,
    pub amount: Option<Decimal>,
    pub currency: Option<String>,
}

pub async fn create(
    tg_id: i64,
    bot_uuid: String,
    plan_id: i32,
    invoice: &cryptobot::Invoice,
    pool: &PgPool,
) -> Result<()> {
    let sql = r#"
    INSERT INTO invoices
        (user_id, bot_uuid, plan_id, provider, provider_invoice_id, amount, currency, status, expires_at, created_at)
    VALUES (
        (SELECT id FROM users WHERE tg_id = $1),
        $2, $3, 'cryptobot', $4, $5, $6, 'pending', $7, NOW()
    )
    "#;
    let amount = invoice
        .amount
        .parse::<Decimal>()
        .map_err(|e| anyhow::anyhow!("invalid invoice amount '{}': {}", invoice.amount, e))?;

    let expires_at = DateTime::parse_from_rfc3339(&invoice.expiration_date)
        .ok()
        .map(|dt| dt.with_timezone(&chrono::Utc));

    sqlx::query(sql)
        .bind(tg_id)
        .bind(bot_uuid)
        .bind(plan_id)
        .bind(&invoice.invoice_id)
        .bind(amount)
        .bind(&invoice.asset)
        .bind(expires_at)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Сохранение инвойса ID={} tg_id={} plan_id={}",
                invoice.invoice_id, tg_id, plan_id
            );
        })
        .map_err(|e| {
            error!(
                "❌ Сохранение инвойса ID={} tg_id={} err={}",
                invoice.invoice_id, tg_id, e
            );
            Error::new(e)
        })
}

pub async fn set_status_if_pending(invoice_id: &str, status: &str, pool: &PgPool) -> Result<bool> {
    let result = sqlx::query(
        r#"
        UPDATE invoices
        SET status = $1
        WHERE provider_invoice_id = $2
          AND status = 'pending'
        "#,
    )
    .bind(status)
    .bind(invoice_id)
    .execute(pool)
    .await
    .map_err(|e| {
        error!("❌ set_status_if_pending id={} err={}", invoice_id, e);
        Error::new(e)
    })?;

    Ok(result.rows_affected() > 0)
}

pub async fn get_pending(pool: &PgPool) -> Result<Vec<String>> {
    sqlx::query(r#"SELECT provider_invoice_id FROM invoices WHERE status = 'pending'"#)
        .fetch_all(pool)
        .await
        .map(|rows| {
            rows.iter()
                .map(|r| r.get::<String, _>("provider_invoice_id"))
                .collect()
        })
        .map_err(|e| {
            error!("❌ Получение pending инвойсов err={}", e);
            Error::new(e)
        })
}

pub async fn get_details(invoice_id: &str, pool: &PgPool) -> Result<Option<InvoiceDetails>> {
    let row = sqlx::query(
        r#"
        SELECT u.tg_id, i.plan_id, i.amount, i.currency, i.bot_uuid
        FROM invoices i
        JOIN users u ON u.id = i.user_id
        WHERE i.provider_invoice_id = $1
        "#,
    )
    .bind(invoice_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        error!("❌ Получение деталей инвойса ID={} err={}", invoice_id, e);
        Error::new(e)
    })?;

    Ok(row.map(|r| InvoiceDetails {
        tg_id: r.get("tg_id"),
        bot_uuid: r.get("bot_uuid"),
        plan_id: r.get("plan_id"),
        amount: r.get("amount"),
        currency: r.get("currency"),
    }))
}

pub async fn save_transaction_info(
    pool: &PgPool,
    user_id: i64,
    bot_uuid: String,
    amount: Decimal,
    tx_type: &str,
    description: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO transactions (user_id, bot_uuid, amount, tx_type, description)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(user_id)
    .bind(bot_uuid)
    .bind(amount)
    .bind(tx_type)
    .bind(description)
    .execute(pool)
    .await
    .map(|_| ())
    .map_err(|e| {
        error!(
            "❌ save_transaction_info user_id={} key={} err={}",
            user_id, description, e
        );
        e.into()
    })
}

pub async fn has_stars_payment(pool: &PgPool, description: &str) -> Result<bool> {
    let row = sqlx::query(
        r#"
        SELECT 1
        FROM transactions
        WHERE tx_type = $1
          AND description = $2
        LIMIT 1
        "#,
    )
    .bind("TelegramStars")
    .bind(description)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        error!("❌ has_stars_payment key={} err={}", description, e);
        e
    })?;

    Ok(row.is_some())
}

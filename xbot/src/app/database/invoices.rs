use anyhow::{Error, Result};
use chrono::DateTime;
use sqlx::PgPool;
use sqlx::Row;
use tracing::{error, info};

use crate::app::gateway::cryptobot;

pub const TX_TYPE_STARS: &str = "stars_payment";

pub struct InvoiceDetails {
    pub tg_id: i64,
    pub plan_id: Option<i32>,
}

pub async fn create(
    tgid: i64,
    plan_id: i32,
    invoice: &cryptobot::Invoice,
    pool: &PgPool,
) -> Result<()> {
    let sql = r#"
        INSERT INTO invoices
        (user_id, plan_id, provider, provider_invoice_id, amount, currency, status, expires_at, created_at)
        VALUES (
            (SELECT id FROM users WHERE tg_id = $1),
            $2,
            'cryptobot', $3, $4, $5, 'pending', $6, NOW()
        )
    "#;

    let amount = invoice.amount.parse::<f64>().unwrap_or(0.0);

    let expires_at = DateTime::parse_from_rfc3339(&invoice.expiration_date)
        .ok()
        .map(|dt| dt.with_timezone(&chrono::Utc));

    sqlx::query(sql)
        .bind(tgid)
        .bind(plan_id)
        .bind(&invoice.invoice_id)
        .bind(amount)
        .bind(&invoice.asset)
        .bind(expires_at)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Сохранение инвойса, ID: {}, TGID: {}, plan_id: {}",
                invoice.invoice_id, tgid, plan_id
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Сохранение инвойса, ID: {}, TGID: {}, Ошибка: {}",
                invoice.invoice_id, tgid, e
            );
            Error::new(e)
        })
}

pub async fn set_status(invoice_id: &str, status: &str, pool: &PgPool) -> Result<()> {
    let sql = r#"
        UPDATE invoices SET status = $1 WHERE provider_invoice_id = $2
    "#;

    sqlx::query(sql)
        .bind(status)
        .bind(invoice_id)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Обновление статуса инвойса, ID: {}, Статус: {}",
                invoice_id, status
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Обновление статуса инвойса, ID: {}, Статус: {}, Ошибка: {}",
                invoice_id, status, e
            );
            Error::new(e)
        })
}

pub async fn get_pending(pool: &PgPool) -> Result<Vec<String>> {
    let sql = r#"
        SELECT provider_invoice_id FROM invoices WHERE status = 'pending'
    "#;

    sqlx::query(sql)
        .fetch_all(pool)
        .await
        .map(|rows| {
            rows.iter()
                .map(|r| r.get::<String, _>("provider_invoice_id"))
                .collect()
        })
        .map_err(|e| {
            error!("❌ Действие: Получение pending инвойсов, Ошибка: {}", e);
            Error::new(e)
        })
}

pub async fn get_details(invoice_id: &str, pool: &PgPool) -> Result<Option<InvoiceDetails>> {
    let row = sqlx::query(
        r#"
        SELECT u.tg_id, i.plan_id
        FROM invoices i
        JOIN users u ON u.id = i.user_id
        WHERE i.provider_invoice_id = $1
        "#,
    )
    .bind(invoice_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        error!("❌ Получение деталей инвойса {}, Ошибка: {}", invoice_id, e);
        Error::new(e)
    })?;

    Ok(row.map(|r| InvoiceDetails {
        tg_id: r.get("tg_id"),
        plan_id: r.get("plan_id"),
    }))
}

pub async fn log_stars_payment(
    pool: &PgPool,
    user_id: i64,
    bot_uuid: String,
    amount: f64,
    payment_key: &str,
) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO transactions (user_id, bot_uuid, amount, tx_type, description)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(user_id)
    .bind(bot_uuid)
    .bind(amount)
    .bind(TX_TYPE_STARS)
    .bind(payment_key)
    .execute(pool)
    .await
    .map(|_| ())
    .map_err(|e| {
        error!(
            "❌ log_stars_payment user_id={} key={} err={}",
            user_id, payment_key, e
        );
        e.into()
    })
}

pub async fn has_stars_payment(pool: &PgPool, payment_key: &str) -> Result<bool> {
    let row = sqlx::query(
        r#"
        SELECT 1
        FROM transactions
        WHERE tx_type = $1
          AND description = $2
        LIMIT 1
        "#,
    )
    .bind(TX_TYPE_STARS)
    .bind(payment_key)
    .fetch_optional(pool)
    .await
    .map_err(|e| {
        error!(
            "❌ has_stars_payment key={} err={}",
            payment_key, e
        );
        e
    })?;

    Ok(row.is_some())
}
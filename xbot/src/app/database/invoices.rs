use anyhow::{Error, Result};
use sqlx::PgPool;
use sqlx::Row;
use tracing::{error, info};

use crate::app::gateway::cryptobot;

pub async fn create(tgid: i64, invoice: &cryptobot::Invoice, pool: &PgPool) -> Result<()> {
    let sql = r#"
        INSERT INTO invoices
        (user_id, provider, provider_invoice_id, amount, currency, status, expires_at, created_at)
        VALUES (
            (SELECT id FROM users WHERE tg_id = $1),
            'cryptobot', $2, $3, $4, 'pending', $5, NOW()
        )
    "#;

    sqlx::query(sql)
        .bind(tgid)
        .bind(&invoice.invoice_id)
        .bind(&invoice.amount)
        .bind(&invoice.asset)
        .bind(&invoice.expiration_date)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Сохранение инвойса, ID: {}, TGID: {}",
                invoice.invoice_id, tgid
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

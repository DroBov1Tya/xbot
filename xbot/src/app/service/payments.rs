use anyhow::{Context, Result};
use sqlx::PgPool;
use std::sync::Arc;
use tracing::{error, info};

use crate::app::database::{invoices, rates};
use crate::app::gateway::cryptobot;
use crate::constants;

// ─── Types ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct InvoiceInfo {
    pub pay_url: String,
    pub invoice_id: String,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct SubscriptionPrices {
    pub month: f64,
    pub six: f64,
    pub year: f64,
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn round(value: f64, precision: usize) -> f64 {
    let factor = 10f64.powi(precision as i32);
    (value * factor).round() / factor
}

// ─── Pricing ─────────────────────────────────────────────────────────────────

pub async fn get_subscription_prices(ticker: &str, pool: &PgPool) -> Result<SubscriptionPrices> {
    if ticker == "USDT" {
        return Ok(SubscriptionPrices {
            month: constants::ONE_MONTH_PRICE,
            six: constants::SIX_MONTH_PRICE,
            year: constants::YEAR_PRICE,
        });
    }

    let usd_price = rates::get_rate(ticker, pool)
        .await
        .with_context(|| format!("❌ Действие: Получение курса для {}", ticker))?;

    if usd_price <= 0.0 {
        anyhow::bail!("❌ Некорректный курс для {}: {}", ticker, usd_price);
    }

    Ok(SubscriptionPrices {
        month: round(constants::ONE_MONTH_PRICE / usd_price, 5),
        six: round(constants::SIX_MONTH_PRICE / usd_price, 5),
        year: round(constants::YEAR_PRICE / usd_price, 5),
    })
}

// ─── Invoices ────────────────────────────────────────────────────────────────

pub async fn create_cryptobot_invoice(
    tgid: i64,
    asset: String,
    amount: String,
    description: String,
    pool: &PgPool,
) -> Result<InvoiceInfo> {
    let invoice = cryptobot::create_invoice(asset.clone(), amount, description)
        .await
        .with_context(|| {
            format!(
                "❌ Действие: Создание инвойса CryptoBot, Актив: {}, TGID: {}",
                asset, tgid
            )
        })?;

    if let Err(e) = invoices::create(tgid, &invoice, pool).await {
        error!(
            "❌ Действие: Сохранение инвойса в БД, ID: {}, TGID: {}, Ошибка: {}",
            invoice.invoice_id, tgid, e
        );
    }

    info!(
        "✅ Действие: Создание инвойса CryptoBot, Результат: Успешно, TGID: {}, ID: {}",
        tgid, invoice.invoice_id
    );

    Ok(InvoiceInfo {
        pay_url: invoice.pay_url,
        invoice_id: invoice.invoice_id,
        status: invoice.status,
    })
}

pub async fn get_invoice_status(invoice_id: &str) -> Result<String> {
    cryptobot::get_invoice_status(invoice_id)
        .await
        .with_context(|| format!("❌ Действие: Получение статуса инвойса, ID: {}", invoice_id))
}

// ─── Worker ──────────────────────────────────────────────────────────────────

pub async fn process_pending_invoices(pool: &PgPool) {
    let pending = match invoices::get_pending(pool).await {
        Ok(list) => list,
        Err(e) => {
            error!("❌ Действие: Получение pending инвойсов, Ошибка: {}", e);
            return;
        }
    };

    info!(
        "🔄 Действие: Обработка pending инвойсов, Количество: {}",
        pending.len()
    );

    for invoice_id in &pending {
        let status = match get_invoice_status(invoice_id).await {
            Ok(s) => s,
            Err(e) => {
                error!("❌ Статус инвойса {}, Ошибка: {}", invoice_id, e);
                continue;
            }
        };

        let new_status = match status.as_str() {
            "paid" => "paid",
            "expired" => "expired",
            _ => continue,
        };

        if let Err(e) = invoices::set_status(invoice_id, new_status, pool).await {
            error!(
                "❌ Обновление статуса инвойса {}, Статус: {}, Ошибка: {}",
                invoice_id, new_status, e
            );
            continue;
        }

        if new_status == "paid" {
            // TODO: subscription::activate(tgid, duration, pool).await
            info!(
                "✅ Инвойс {} оплачен — активация подписки на очереди",
                invoice_id
            );
        }
    }
}

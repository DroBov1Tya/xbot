use anyhow::{Context, Result};
use sqlx::PgPool;
use tracing::{error, info};
use teloxide::{
    prelude::*,
};
use teloxide::types::{InlineKeyboardMarkup, InlineKeyboardButton};
use tokio::sync::mpsc::Sender;

use super::subscription_service;
use crate::app::database::{invoices, plans, rates, user};
use crate::app::gateway::cryptobot;
use crate::config;
use crate::app::utils::notify::PaymentNotification;

#[derive(Debug, Clone)]
pub struct InvoiceInfo {
    pub pay_url: String,
    pub invoice_id: String,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct SubscriptionPrices {
    pub month: f64,
    pub three: f64,
    pub six: f64,
    pub year: f64,
}

fn round(value: f64, precision: usize) -> f64 {
    let factor = 10f64.powi(precision as i32);
    (value * factor).round() / factor
}

pub async fn get_subscription_prices(ticker: &str, pool: &PgPool) -> Result<SubscriptionPrices> {
    if ticker == "USDT" {
        return Ok(SubscriptionPrices {
            month: config::cfg().one_month_price,
            three: config::cfg().three_months_price,
            six: config::cfg().six_month_price,
            year: config::cfg().year_price,
        });
    }

    let usd_price = rates::get_rate(ticker, pool)
        .await
        .with_context(|| format!("get_rate ticker={}", ticker))?;

    if usd_price <= 0.0 {
        anyhow::bail!("invalid rate ticker={} value={}", ticker, usd_price);
    }

    Ok(SubscriptionPrices {
        month: round(config::cfg().one_month_price / usd_price, 5),
        three: round(config::cfg().three_months_price / usd_price, 5),
        six: round(config::cfg().six_month_price / usd_price, 5),
        year: round(config::cfg().year_price / usd_price, 5),
    })
}

pub async fn create_cryptobot_invoice(
    tgid: i64,
    asset: String,
    amount: String,
    description: String,
    plan_id: i32,
    pool: &PgPool,
) -> Result<InvoiceInfo> {
    let invoice = cryptobot::create_invoice(asset.clone(), amount, description)
        .await
        .with_context(|| format!("create_invoice asset={} tgid={}", asset, tgid))?;

    if let Err(e) = invoices::create(tgid, plan_id, &invoice, pool).await {
        error!(
            "❌ Сохранение инвойса, ID: {}, TGID: {}, Ошибка: {:#}",
            invoice.invoice_id, tgid, e
        );
    }

    info!(
        "✅ Инвойс создан, TGID: {}, ID: {}",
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
        .with_context(|| format!("get_invoice_status id={}", invoice_id))
}

pub async fn process_pending_invoices(notify_tx: Sender<PaymentNotification>, pool: &PgPool) {
    let pending = match invoices::get_pending(pool).await {
        Ok(list) => list,
        Err(e) => {
            error!("❌ get_pending err={}", e);
            return;
        }
    };

    if pending.is_empty() {
        return;
    }

    info!("🔄 Pending инвойсов: {}", pending.len());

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
            error!("❌ set_status id={} err={}", invoice_id, e);
            continue;
        }

        if new_status != "paid" {
            continue;
        }

        let details = match invoices::get_details(invoice_id, pool).await {
            Ok(Some(d)) => d,
            Ok(None) => {
                error!("❌ Детали инвойса не найдены: {}", invoice_id);
                continue;
            }
            Err(e) => {
                error!("❌ get_details id={} err={}", invoice_id, e);
                continue;
            }
        };

        let plan_id = match details.plan_id {
            Some(id) => id,
            None => {
                error!("❌ plan_id отсутствует, инвойс: {}", invoice_id);
                continue;
            }
        };

        let plan = match plans::get_by_id(plan_id, pool).await {
            Ok(Some(p)) => p,
            Ok(None) => {
                error!("❌ План id={} не найден", plan_id);
                continue;
            }
            Err(e) => {
                error!("❌ get_by_id plan={} err={}", plan_id, e);
                continue;
            }
        };

        match subscription_service::activate_paid(
                details.tg_id,
                plan.duration_days as i64,
                plan.traffic_bytes,
                Some(plan_id),
                pool,
            )
            .await
            {
                Ok(r) => {
                    info!(
                        "✅ Подписка активирована, TGID: {}, план: {}, expire: {}",
                        details.tg_id, plan_id, r.expire_at.format("%d.%m.%Y")
                    );
        
                    let _ = notify_tx.send(PaymentNotification {
                        tg_id: details.tg_id,
                        plan_name: plan_id,
                        expire_at: r.expire_at.format("%d.%m.%Y").to_string(),
                        subscription_url: r.subscription_url.clone(),
                        referrer_tg_id: r.referrer_tg_id,
                    }).await;
                }
                Err(e) => error!(
                    "❌ activate_paid tgid={} invoice={} err={}",
                    details.tg_id, invoice_id, e
                ),
            }
    }
}

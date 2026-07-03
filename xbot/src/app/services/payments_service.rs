use anyhow::{Context, Result};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use sqlx::PgPool;
use tokio::sync::mpsc::Sender;
use tracing::{error, info};

use super::{payments_service, subscription_service};
use crate::app::database::bot::TgBot;
use crate::app::database::{invoices, plans, rates};
use crate::app::gateway::cryptobot;
use crate::app::utils::notify::PaymentNotification;

#[derive(Debug, Clone)]
pub struct InvoiceInfo {
    pub pay_url: String,
    pub invoice_id: String,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct SubscriptionPrices {
    pub day3: f64,
    pub week: f64,
    pub month: f64,
    pub three: f64,
    pub six: f64,
    pub year: f64,
}

fn round(value: f64, precision: usize) -> f64 {
    let factor = 10f64.powi(precision as i32);
    (value * factor).round() / factor
}

pub async fn get_subscription_prices(
    ticker: &str,
    pool: &PgPool,
    bot_uuid: &str,
) -> Result<SubscriptionPrices> {
    let bot_plans = plans::get_plans_with_bot_prices(bot_uuid, pool)
        .await
        .with_context(|| format!("get_plans_with_bot_prices bot_uuid={}", bot_uuid))?;

    let mut base = SubscriptionPrices {
        day3: 0.0,
        week: 0.0,
        month: 0.0,
        three: 0.0,
        six: 0.0,
        year: 0.0,
    };

    for p in bot_plans {
        let price_f64 = p
            .bot_price
            .to_f64()
            .ok_or_else(|| anyhow::anyhow!("cannot convert price to f64 for plan {}", p.id))?;

        match p.duration_days {
            3 => base.day3 = price_f64,
            7 => base.week = price_f64,
            30 => base.month = price_f64,
            90 => base.three = price_f64,
            180 => base.six = price_f64,
            365 => base.year = price_f64,
            _ => {}
        }
    }

    if ticker == "USDT" {
        return Ok(base);
    }

    let usd_price = rates::get_rate(ticker, pool)
        .await
        .with_context(|| format!("get_rate ticker={}", ticker))?;

    if usd_price <= 0.0 {
        anyhow::bail!("invalid rate ticker={} value={}", ticker, usd_price);
    }

    Ok(SubscriptionPrices {
        day3: round(base.day3 / usd_price, 5),
        week: round(base.week / usd_price, 5),
        month: round(base.month / usd_price, 5),
        three: round(base.three / usd_price, 5),
        six: round(base.six / usd_price, 5),
        year: round(base.year / usd_price, 5),
    })
}

pub async fn create_cryptobot_invoice(
    tgid: i64,
    bot_uuid: String,
    asset: String,
    amount: String,
    description: String,
    plan_id: i32,
    pool: &PgPool,
) -> Result<InvoiceInfo> {
    let invoice = cryptobot::create_invoice(asset.clone(), amount, description)
        .await
        .with_context(|| format!("create_invoice asset={} tgid={}", asset, tgid))?;

    if let Err(e) = invoices::create(tgid, bot_uuid, plan_id, &invoice, pool).await {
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

pub async fn process_pending_invoices(
    notify_tx: Sender<PaymentNotification>,
    pool: &PgPool,
    bot_info: TgBot,
) {
    use rust_decimal::Decimal;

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

    let bot_plans = match plans::get_plans_with_bot_prices(&bot_info.bot_uuid, pool).await {
        Ok(plans) => plans,
        Err(e) => {
            error!(
                "❌ get_plans_with_bot_prices bot_uuid={} err={}",
                bot_info.bot_uuid, e
            );
            return;
        }
    };

    for invoice_id in &pending {
        let status = match cryptobot::get_invoice_status(invoice_id).await {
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

        let updated = match invoices::set_status_if_pending(invoice_id, new_status, pool).await {
            Ok(updated) => updated,
            Err(e) => {
                error!("❌ set_status id={} err={}", invoice_id, e);
                continue;
            }
        };

        if !updated {
            info!("ℹ️ Invoice {} already processed, skipping", invoice_id);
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

        let plan = match bot_plans.iter().find(|p| p.id == plan_id) {
            Some(p) => p,
            None => {
                error!(
                    "❌ План id={} не найден среди тарифов бота {}",
                    plan_id, bot_info.bot_uuid
                );
                continue;
            }
        };

        let amount = details.amount.unwrap_or(Decimal::ZERO);
        let currency = details
            .currency
            .clone()
            .unwrap_or_else(|| "Unknown currency".to_string());

        if let Err(e) = payments_service::save_transaction_info(
            pool,
            details.tg_id,
            bot_info.bot_uuid.clone(),
            amount,
            "cryptobot_payment",
            &format!("Cryptobot {} {}", currency, invoice_id),
        )
        .await
        {
            error!(
                "❌ Save cryptobot transaction tg_id={} err={}",
                details.tg_id, e
            );
        }

        match subscription_service::activate_paid(
            details.tg_id,
            plan.duration_days as i64,
            plan.traffic_bytes,
            Some(plan_id),
            bot_info.bot_uuid.clone(),
            amount,
            pool,
        )
        .await
        {
            Ok(r) => {
                info!(
                    "✅ Подписка активирована, TGID: {}, план: {}, expire: {}",
                    details.tg_id,
                    plan_id,
                    r.expire_at.format("%d.%m.%Y")
                );

                let _ = notify_tx
                    .send(PaymentNotification {
                        tg_id: details.tg_id,
                        bot_uuid: bot_info.bot_uuid.clone(),
                        plan_name: plan_id,
                        expire_at: r.expire_at.format("%d.%m.%Y").to_string(),
                        subscription_url: r.subscription_url.clone(),
                        referrer_tg_id: r.referrer_tg_id,
                    })
                    .await;
            }
            Err(e) => error!(
                "❌ activate_paid tgid={} invoice={} err={}",
                details.tg_id, invoice_id, e
            ),
        }
    }
}

pub async fn save_transaction_info(
    pool: &PgPool,
    tg_id: i64,
    bot_uuid: String,
    amount: Decimal,
    tx_type: &str,
    description: &str,
) -> Result<()> {
    invoices::save_transaction_info(pool, tg_id, bot_uuid, amount, tx_type, description).await
}

pub async fn is_stars_payment_done(pool: &PgPool, description: &str) -> Result<bool> {
    invoices::has_stars_payment(pool, description).await
}

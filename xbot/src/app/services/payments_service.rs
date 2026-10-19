use anyhow::{Context, Result, anyhow, bail};
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::{Decimal, RoundingStrategy};
use sqlx::PgPool;
use tokio::sync::mpsc::Sender;
use tracing::{error, info, warn};

use super::subscription_service;
use crate::app::database::invoices::{self, NewCryptobotInvoice};
use crate::app::database::plans::{self, PlanWithBotPrice};
use crate::app::database::rates;
use crate::app::gateway::cryptobot;
use crate::app::utils::notify::PaymentNotification;

// ─── Plans ────────────────────────────────────────────────────────────────────

/// Callback duration codes and the seeded plan ids they map to.
pub const PLAN_CODES: [(&str, i32); 6] = [
    ("3day", 5),
    ("week", 6),
    ("month", 1),
    ("three", 2),
    ("six", 3),
    ("year", 4),
];

pub fn plan_id_for_duration(duration: &str) -> Option<i32> {
    PLAN_CODES
        .iter()
        .find(|(code, _)| *code == duration)
        .map(|(_, id)| *id)
}

// ─── Crypto pricing ───────────────────────────────────────────────────────────

/// Assets accepted for CryptoBot invoices.
pub const CRYPTO_ASSETS: [&str; 4] = ["USDT", "BTC", "LTC", "GRAM"];

pub fn is_supported_asset(asset: &str) -> bool {
    CRYPTO_ASSETS.contains(&asset)
}

/// CryptoBot rejects tiny BTC invoices, so short plans are not offered in BTC.
pub fn is_plan_offered(asset: &str, duration_days: i32) -> bool {
    asset != "BTC" || duration_days >= 180
}

/// Converts a USD price to an asset amount, rounding up so the payment never falls short.
pub fn crypto_amount(price_usd: Decimal, usd_per_unit: f64, asset: &str) -> Option<Decimal> {
    if asset == "USDT" {
        return Some(price_usd.round_dp_with_strategy(2, RoundingStrategy::AwayFromZero));
    }
    if !usd_per_unit.is_finite() || usd_per_unit <= 0.0 {
        return None;
    }
    let rate = Decimal::from_f64(usd_per_unit)?;
    let amount = price_usd.checked_div(rate)?;
    Some(
        amount
            .round_dp_with_strategy(6, RoundingStrategy::AwayFromZero)
            .normalize(),
    )
}

pub struct CryptoQuote {
    pub duration: &'static str,
    pub plan_id: i32,
    pub duration_days: i32,
    pub price_usd: Decimal,
    pub amount: Decimal,
}

/// Prices of every plan offered in `asset`, computed on the server from the bot's prices.
pub async fn crypto_quotes(asset: &str, bot_uuid: &str, pool: &PgPool) -> Result<Vec<CryptoQuote>> {
    if !is_supported_asset(asset) {
        bail!("unsupported asset {}", asset);
    }

    let bot_plans = plans::get_plans_with_bot_prices(bot_uuid, pool)
        .await
        .with_context(|| format!("get_plans_with_bot_prices bot_uuid={}", bot_uuid))?;

    let usd_per_unit = if asset == "USDT" {
        1.0
    } else {
        rates::get_rate(asset, pool)
            .await
            .with_context(|| format!("get_rate ticker={}", asset))?
    };

    let mut quotes = Vec::new();
    for (duration, plan_id) in PLAN_CODES {
        let Some(plan) = bot_plans.iter().find(|p| p.id == plan_id) else {
            continue;
        };
        if !is_plan_offered(asset, plan.duration_days) {
            continue;
        }
        let amount = crypto_amount(plan.bot_price, usd_per_unit, asset)
            .ok_or_else(|| anyhow!("invalid rate ticker={} value={}", asset, usd_per_unit))?;
        quotes.push(CryptoQuote {
            duration,
            plan_id,
            duration_days: plan.duration_days,
            price_usd: plan.bot_price,
            amount,
        });
    }

    Ok(quotes)
}

// ─── Stars pricing ────────────────────────────────────────────────────────────

/// Price in Stars for a USD price; `fallback_rate` is used without a fresh rate.
pub fn stars_amount(price_usd: Decimal, usd_per_star: Option<f64>, fallback_rate: f64) -> u32 {
    let rate = usd_per_star
        .filter(|r| r.is_finite() && *r > 0.0)
        .unwrap_or(fallback_rate);
    let stars = (price_usd.to_f64().unwrap_or(0.0) / rate).ceil();
    stars.clamp(1.0, u32::MAX as f64) as u32
}

pub async fn find_bot_plan(
    bot_uuid: &str,
    plan_id: i32,
    pool: &PgPool,
) -> Result<PlanWithBotPrice> {
    plans::get_plans_with_bot_prices(bot_uuid, pool)
        .await?
        .into_iter()
        .find(|p| p.id == plan_id)
        .ok_or_else(|| anyhow!("plan id={} not found for bot_uuid={}", plan_id, bot_uuid))
}

// ─── CryptoBot ────────────────────────────────────────────────────────────────

pub struct InvoiceInfo {
    pub pay_url: String,
}

pub async fn create_cryptobot_invoice(
    tg_id: i64,
    bot_uuid: &str,
    asset: &str,
    duration: &str,
    description: String,
    pool: &PgPool,
) -> Result<InvoiceInfo> {
    let quote = crypto_quotes(asset, bot_uuid, pool)
        .await?
        .into_iter()
        .find(|q| q.duration == duration)
        .ok_or_else(|| anyhow!("plan {} is not offered in {}", duration, asset))?;

    let invoice =
        cryptobot::create_invoice(asset.to_string(), quote.amount.to_string(), description)
            .await
            .with_context(|| format!("create_invoice asset={} tgid={}", asset, tg_id))?;

    let expires_at = chrono::DateTime::parse_from_rfc3339(&invoice.expiration_date)
        .ok()
        .map(|dt| dt.with_timezone(&chrono::Utc));

    // Without a stored invoice the payment could never be matched, so this is fatal.
    invoices::create_cryptobot(
        NewCryptobotInvoice {
            tg_id,
            bot_uuid,
            plan_id: quote.plan_id,
            provider_invoice_id: &invoice.invoice_id,
            amount_usd: quote.price_usd,
            asset,
            expires_at,
        },
        pool,
    )
    .await?;

    info!(
        "✅ Инвойс создан, TGID: {}, ID: {}, {} {}",
        tg_id, invoice.invoice_id, quote.amount, asset
    );

    Ok(InvoiceInfo {
        pay_url: invoice.pay_url,
    })
}

/// Moves pending CryptoBot invoices to `confirmed` or `expired` by their provider status.
pub async fn poll_cryptobot_invoices(pool: &PgPool) {
    let pending = match invoices::get_pending_cryptobot(pool).await {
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
        let status = match cryptobot::get_invoice_status(invoice_id).await {
            Ok(s) => s,
            Err(e) => {
                error!("❌ Статус инвойса {}, Ошибка: {}", invoice_id, e);
                continue;
            }
        };

        let new_status = match status.as_str() {
            "paid" => invoices::status::CONFIRMED,
            "expired" => invoices::status::EXPIRED,
            _ => continue,
        };

        if let Err(e) = invoices::set_status_if_pending(invoice_id, new_status, pool).await {
            error!("❌ set_status id={} err={}", invoice_id, e);
        }
    }
}

// ─── Activation ───────────────────────────────────────────────────────────────

/// Activates every confirmed invoice; failures stay queued for the next run.
pub async fn activate_confirmed(notify_tx: &Sender<PaymentNotification>, pool: &PgPool) {
    let ids = match invoices::list_confirmed(pool).await {
        Ok(ids) => ids,
        Err(e) => {
            error!("❌ list_confirmed err={}", e);
            return;
        }
    };

    for id in ids {
        if let Err(e) = activate_invoice(id, notify_tx, pool).await {
            error!("❌ Активация инвойса id={} не удалась: {:#}", id, e);
        }
    }
}

/// Activates one confirmed invoice. Safe to call concurrently: only one caller claims it.
pub async fn activate_invoice(
    id: i64,
    notify_tx: &Sender<PaymentNotification>,
    pool: &PgPool,
) -> Result<()> {
    let Some(invoice) = invoices::claim_confirmed(id, pool).await? else {
        return Ok(());
    };

    let outcome = activate_claimed(&invoice, pool).await;
    invoices::finish_activation(id, outcome.is_ok(), pool).await?;
    let (plan, result) = outcome?;

    info!(
        "✅ Инвойс оплачен и активирован, id={} tg_id={} план={} до={}",
        id,
        invoice.tg_id,
        plan.id,
        result.expire_at.format("%d.%m.%Y")
    );

    let notification = PaymentNotification {
        tg_id: invoice.tg_id,
        bot_uuid: invoice.bot_uuid.clone(),
        plan_id: plan.id,
        duration_days: plan.duration_days,
        expire_at: result.expire_at.format("%d.%m.%Y").to_string(),
        subscription_url: result.subscription_url,
        referrer_tg_id: result.referrer_tg_id,
    };

    if notify_tx.send(notification).await.is_err() {
        warn!("⚠️ notification channel closed, invoice id={}", id);
    }

    Ok(())
}

async fn activate_claimed(
    invoice: &invoices::InvoiceDetails,
    pool: &PgPool,
) -> Result<(PlanWithBotPrice, subscription_service::ActivationResult)> {
    let plan_id = invoice
        .plan_id
        .ok_or_else(|| anyhow!("invoice id={} has no plan", invoice.id))?;
    let plan = find_bot_plan(&invoice.bot_uuid, plan_id, pool).await?;

    let result = subscription_service::activate_paid(
        invoice.tg_id,
        plan.duration_days as i64,
        plan.traffic_bytes,
        plan.id,
        &invoice.bot_uuid,
        invoice.amount,
        pool,
    )
    .await?;

    Ok((plan, result))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    #[test]
    fn usdt_amount_is_price_in_cents() {
        assert_eq!(crypto_amount(dec("3.00"), 1.0, "USDT"), Some(dec("3.00")));
        assert_eq!(crypto_amount(dec("8.555"), 1.0, "USDT"), Some(dec("8.56")));
    }

    #[test]
    fn crypto_amount_rounds_up() {
        // 15.84 / 100_000 = 0.0001584 exactly; 1 / 3 rounds up at the 6th digit.
        assert_eq!(
            crypto_amount(dec("15.84"), 100_000.0, "BTC"),
            Some(dec("0.000159"))
        );
        assert_eq!(crypto_amount(dec("1"), 3.0, "LTC"), Some(dec("0.333334")));
    }

    #[test]
    fn crypto_amount_rejects_bad_rates() {
        assert_eq!(crypto_amount(dec("1"), 0.0, "BTC"), None);
        assert_eq!(crypto_amount(dec("1"), -2.0, "BTC"), None);
        assert_eq!(crypto_amount(dec("1"), f64::NAN, "BTC"), None);
    }

    #[test]
    fn stars_amount_rounds_up_and_falls_back() {
        assert_eq!(stars_amount(dec("3.00"), Some(0.013), 0.02), 231);
        assert_eq!(stars_amount(dec("3.00"), None, 0.015), 200);
        assert_eq!(stars_amount(dec("3.00"), Some(0.0), 0.015), 200);
        assert_eq!(stars_amount(dec("0.001"), Some(0.013), 0.013), 1);
    }

    #[test]
    fn btc_offers_only_long_plans() {
        assert!(!is_plan_offered("BTC", 30));
        assert!(is_plan_offered("BTC", 180));
        assert!(is_plan_offered("USDT", 3));
    }

    #[test]
    fn plan_codes_are_unique() {
        for (i, (code, id)) in PLAN_CODES.iter().enumerate() {
            assert_eq!(plan_id_for_duration(code), Some(*id));
            assert!(
                PLAN_CODES[i + 1..]
                    .iter()
                    .all(|(c, p)| c != code && p != id)
            );
        }
        assert_eq!(plan_id_for_duration("forever"), None);
    }
}

use anyhow::{Context, Result, anyhow};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use tracing::{error, info, warn};
use url::Url;
use uuid::Uuid;

use super::subscription_service;
use crate::app::context::AppContext;
use crate::app::database::invoices::{self, NewInvoice, provider, status};
use crate::app::database::plans::{self, PlanWithBotPrice};
use crate::app::database::{bot as db_bot, rates, referrals};
use crate::app::domain::{Asset, PlanCode};
use crate::app::utils::notify::PaymentNotification;

// ─── Pricing ──────────────────────────────────────────────────────────────────

/// Converts a USD price to an asset amount, rounding up so a payment never falls short.
pub fn crypto_amount(price_usd: Decimal, usd_per_unit: Decimal, asset: Asset) -> Option<Decimal> {
    if usd_per_unit <= Decimal::ZERO {
        return None;
    }
    let amount = price_usd.checked_div(usd_per_unit)?;
    Some(
        amount
            .round_dp_with_strategy(asset.decimals(), RoundingStrategy::AwayFromZero)
            .normalize(),
    )
}

/// Price in Stars, rounded up; `fallback` is used without a usable live rate.
pub fn stars_amount(price_usd: Decimal, usd_per_star: Option<Decimal>, fallback: Decimal) -> u32 {
    let rate = usd_per_star
        .filter(|r| crate::config::xtr_rate_range().contains(r))
        .unwrap_or(fallback);
    let stars = (price_usd / rate).ceil().to_u32().unwrap_or(u32::MAX);
    stars.max(1)
}

pub struct CryptoQuote {
    pub plan: PlanCode,
    pub plan_id: i32,
    pub duration_days: i32,
    pub price_usd: Decimal,
    pub amount: Decimal,
}

/// Prices of every plan offered in `asset`, computed on the server from the bot's prices.
pub async fn crypto_quotes(
    ctx: &AppContext,
    asset: Asset,
    bot_uuid: Uuid,
) -> Result<Vec<CryptoQuote>> {
    let usd_per_unit = match asset {
        Asset::Usdt => Decimal::ONE,
        _ => rates::get_fresh(asset.ticker(), rates::crypto_max_age(), &ctx.pool)
            .await?
            .ok_or_else(|| anyhow!("no fresh rate for {}", asset))?,
    };

    let quotes = plans::with_bot_prices(bot_uuid, &ctx.pool)
        .await?
        .into_iter()
        .filter(|p| asset.offers(p.duration_days))
        .filter_map(|p| {
            Some(CryptoQuote {
                plan: p.code()?,
                plan_id: p.id,
                duration_days: p.duration_days,
                price_usd: p.bot_price,
                amount: crypto_amount(p.bot_price, usd_per_unit, asset)?,
            })
        })
        .collect();

    Ok(quotes)
}

pub struct StarsQuote {
    pub plan: PlanCode,
    pub duration_days: i32,
    pub stars: u32,
}

pub async fn stars_quotes(ctx: &AppContext, bot_uuid: Uuid) -> Result<Vec<StarsQuote>> {
    let rate = rates::get_fresh(rates::XTR, rates::stars_max_age(), &ctx.pool).await?;
    if rate.is_none() {
        warn!("XTR rate not found in DB, using XTR_FALLBACK_RATE");
    }

    let quotes = plans::with_bot_prices(bot_uuid, &ctx.pool)
        .await?
        .into_iter()
        .filter_map(|p| {
            Some(StarsQuote {
                plan: p.code()?,
                duration_days: p.duration_days,
                stars: stars_amount(p.bot_price, rate, ctx.config.xtr_fallback_rate),
            })
        })
        .collect();
    Ok(quotes)
}

// ─── CryptoBot ────────────────────────────────────────────────────────────────

/// Creates a CryptoBot invoice for `plan` and returns the payment link.
pub async fn create_cryptobot_invoice(
    ctx: &AppContext,
    tg_id: i64,
    bot_uuid: Uuid,
    asset: Asset,
    plan: PlanCode,
    description: &str,
) -> Result<Url> {
    let quote = crypto_quotes(ctx, asset, bot_uuid)
        .await?
        .into_iter()
        .find(|q| q.plan == plan)
        .ok_or_else(|| anyhow!("plan {} is not offered in {}", plan, asset))?;

    let invoice = ctx
        .cryptobot
        .create_invoice(asset.ticker(), quote.amount, description)
        .await
        .with_context(|| format!("create_invoice asset={} tg_id={}", asset, tg_id))?;

    let pay_url = invoice
        .payment_url()
        .and_then(|u| Url::parse(u).ok())
        .ok_or_else(|| anyhow!("CryptoBot returned no valid payment url"))?;

    let expires_at = invoice
        .expiration_date
        .as_deref()
        .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
        .map(|d| d.with_timezone(&chrono::Utc));

    // Without a stored invoice the payment could never be matched, so this is fatal.
    invoices::insert(
        NewInvoice {
            tg_id,
            bot_uuid,
            plan_id: quote.plan_id,
            provider: provider::CRYPTOBOT,
            provider_invoice_id: &invoice.invoice_id.to_string(),
            amount_usd: quote.price_usd,
            asset: asset.ticker(),
            asset_amount: Some(quote.amount),
            status: status::PENDING,
            expires_at,
        },
        &ctx.pool,
    )
    .await?;

    info!(
        "✅ Инвойс создан, tg_id={} id={} {} {}",
        tg_id, invoice.invoice_id, quote.amount, asset
    );
    Ok(pay_url)
}

/// Moves pending CryptoBot invoices to `confirmed` or `expired` by their provider status.
pub async fn poll_cryptobot(ctx: &AppContext) -> Result<()> {
    let pending = invoices::pending_cryptobot_ids(&ctx.pool).await?;
    if pending.is_empty() {
        return Ok(());
    }

    let ids: Vec<i64> = pending.iter().filter_map(|id| id.parse().ok()).collect();
    let statuses = ctx.cryptobot.invoice_statuses(&ids).await?;

    for (invoice_id, provider_status) in statuses {
        let new_status = match provider_status.as_str() {
            "paid" => status::CONFIRMED,
            "expired" => status::EXPIRED,
            _ => continue,
        };
        if invoices::resolve_pending(&invoice_id.to_string(), new_status, &ctx.pool).await? {
            info!("🧾 Инвойс {} → {}", invoice_id, new_status);
        }
    }
    Ok(())
}

// ─── Stars ────────────────────────────────────────────────────────────────────

/// Records a Stars charge as a confirmed invoice. `None` means the charge was
/// already recorded (a repeated update).
pub async fn record_stars_payment(
    ctx: &AppContext,
    tg_id: i64,
    bot_uuid: Uuid,
    plan: &PlanWithBotPrice,
    charge_id: &str,
    stars: u32,
    amount_usd: Decimal,
) -> Result<Option<i64>> {
    invoices::insert(
        NewInvoice {
            tg_id,
            bot_uuid,
            plan_id: plan.id,
            provider: provider::STARS,
            provider_invoice_id: charge_id,
            amount_usd,
            asset: rates::XTR,
            asset_amount: Some(Decimal::from(stars)),
            status: status::CONFIRMED,
            expires_at: None,
        },
        &ctx.pool,
    )
    .await
}

/// A Stars invoice link for `plan`. It is issued by the main bot (which receives
/// the Stars); the payload names the bot the user bought in.
pub async fn stars_invoice_link(
    ctx: &AppContext,
    bot_uuid: Uuid,
    plan: PlanCode,
    tg_id: i64,
    lang: crate::app::domain::Lang,
) -> Result<Url> {
    use teloxide::prelude::Requester;
    use teloxide::types::LabeledPrice;

    let plan = plans::find(bot_uuid, plan, &ctx.pool)
        .await?
        .ok_or_else(|| anyhow!("plan {} is not available", plan))?;
    let stars = stars_amount(
        plan.bot_price,
        rates::get_fresh(rates::XTR, rates::stars_max_age(), &ctx.pool).await?,
        ctx.config.xtr_fallback_rate,
    );

    let label = crate::app::bot::utils::text::plan_label(lang, plan.duration_days);
    let title = lang.pick(format!("VPN на {}", label), format!("VPN for {}", label));
    let description = lang.pick(
        format!("Подписка {}", label),
        format!("Subscription {}", label),
    );

    let link = ctx
        .main_bot()
        .create_invoice_link(
            title,
            description,
            StarsPayload {
                bot_uuid,
                plan_id: plan.id,
                tg_id,
                amount: Some((
                    stars,
                    (plan.bot_price * Decimal::from(100))
                        .round()
                        .to_i64()
                        .unwrap_or(0),
                )),
            }
            .encode(),
            "XTR",
            vec![LabeledPrice {
                label: "VPN".to_string(),
                amount: stars,
            }],
        )
        .await
        .map_err(|e| anyhow!("create_invoice_link failed: {}", e))?;
    Ok(Url::parse(&link)?)
}

/// What a Stars invoice is for. Only the main bot can create invoices for itself,
/// so a payload seen by the main bot was written by this code.
///
/// Wire format: `stars:<bot_uuid>:<plan_id>:<tg_id>:<stars>:<usd_cents>`.
/// Links issued before the amounts were added have only the first four fields.
#[derive(Debug, Clone, PartialEq)]
pub struct StarsPayload {
    pub bot_uuid: Uuid,
    pub plan_id: i32,
    pub tg_id: i64,
    /// Price in Stars and in USD cents when the link was created.
    pub amount: Option<(u32, i64)>,
}

impl StarsPayload {
    pub fn encode(&self) -> String {
        let mut out = format!("stars:{}:{}:{}", self.bot_uuid, self.plan_id, self.tg_id);
        if let Some((stars, cents)) = self.amount {
            out.push_str(&format!(":{stars}:{cents}"));
        }
        out
    }

    pub fn parse(payload: &str) -> Option<Self> {
        let parts: Vec<&str> = payload.split(':').collect();
        let (bot_uuid, plan_id, tg_id, amount) = match parts.as_slice() {
            ["stars", bot, plan, tg] => (bot, plan, tg, None),
            ["stars", bot, plan, tg, stars, cents] => (
                bot,
                plan,
                tg,
                Some((stars.parse().ok()?, cents.parse().ok()?)),
            ),
            _ => return None,
        };
        Some(Self {
            bot_uuid: Uuid::parse_str(bot_uuid).ok()?,
            plan_id: plan_id.parse().ok()?,
            tg_id: tg_id.parse().ok()?,
            amount,
        })
    }

    /// USD price the user agreed to; old links fall back to the current price.
    pub fn amount_usd(&self, current_price: Decimal) -> Decimal {
        match self.amount {
            Some((_, cents)) => Decimal::new(cents, 2),
            None => current_price,
        }
    }
}

// ─── Activation ───// ─── Activation ───────────────────────────────────────────────────────────────

/// Activates every confirmed invoice; failures stay queued for the next run.
pub async fn activate_confirmed(ctx: &AppContext) -> Result<()> {
    for id in invoices::confirmed_ids(&ctx.pool).await? {
        if let Err(e) = activate_invoice(ctx, id).await {
            error!("❌ Активация инвойса id={} не удалась: {:#}", id, e);
        }
    }
    Ok(())
}

/// Activates one confirmed invoice. Safe to call concurrently: only one caller claims it.
pub async fn activate_invoice(ctx: &AppContext, id: i64) -> Result<()> {
    let Some(invoice) = invoices::claim(id, &ctx.pool).await? else {
        return Ok(());
    };

    // Released before rewarding the referrer, who has a lock of their own.
    let guard = ctx.lock_user(invoice.tg_id).await;
    let outcome = activate_claimed(ctx, &invoice).await;
    drop(guard);

    let activated = match outcome {
        Ok(activated) => activated,
        Err(e) => {
            invoices::release(id, &format!("{e:#}"), &ctx.pool).await?;
            return Err(e);
        }
    };

    info!(
        "✅ Инвойс оплачен и активирован, id={} tg_id={} план={} до={}",
        id,
        invoice.tg_id,
        activated.plan.id,
        activated.expire_at.format("%d.%m.%Y")
    );

    let referrer_tg_id = match activated.first_payment_of_referee {
        Some(referrer) => reward_referrer(ctx, referrer).await,
        None => None,
    };

    let notification = PaymentNotification {
        tg_id: invoice.tg_id,
        bot_uuid: invoice.bot_uuid,
        plan_id: activated.plan.id,
        duration_days: activated.plan.duration_days,
        expire_at: activated.expire_at,
        subscription_url: activated.subscription_url,
        referrer_tg_id,
    };
    if ctx.notify_tx.send(notification).await.is_err() {
        warn!("⚠️ notification channel closed, invoice id={}", id);
    }

    Ok(())
}

struct Activated {
    plan: PlanWithBotPrice,
    expire_at: chrono::DateTime<chrono::Utc>,
    subscription_url: String,
    first_payment_of_referee: Option<i64>,
}

/// Panel first, then one transaction: subscription, invoice status, revenue shares
/// and the referral flag either all change or none do.
async fn activate_claimed(
    ctx: &AppContext,
    invoice: &invoices::ClaimedInvoice,
) -> Result<Activated> {
    let plan_id = invoice
        .plan_id
        .ok_or_else(|| anyhow!("invoice id={} has no plan", invoice.id))?;
    let plan = plans::find_by_id(invoice.bot_uuid, plan_id, &ctx.pool)
        .await?
        .ok_or_else(|| anyhow!("plan id={} is not available", plan_id))?;

    let ext = subscription_service::extend_on_panel(
        ctx,
        invoice.tg_id,
        plan.duration_days as i64,
        Some(plan.traffic_bytes),
    )
    .await?;

    let owner = db_bot::owner_share(invoice.bot_uuid, &ctx.pool).await?;

    let mut tx = ctx.pool.begin().await?;

    subscription_service::save(&ext, Some(plan.id), &mut *tx).await?;
    invoices::mark_paid(invoice.id, &mut tx).await?;

    if let Some(referrer) = referrals::get_referrer(invoice.tg_id, &mut *tx).await? {
        let share = percent(invoice.amount_usd, ctx.config.referral_pct as i64);
        invoices::credit_share(
            referrer.user_id,
            invoice.bot_uuid,
            invoice.id,
            share,
            "referral_share",
            &mut tx,
        )
        .await?;
    }

    if let Some(owner) = owner {
        let share = percent(invoice.amount_usd, owner.owner_pct as i64);
        invoices::credit_share(
            owner.owner_id,
            invoice.bot_uuid,
            invoice.id,
            share,
            "owner_share",
            &mut tx,
        )
        .await?;
    }

    let first_payment_of_referee = referrals::activate(invoice.tg_id, &mut tx).await?;

    tx.commit().await?;

    Ok(Activated {
        plan,
        expire_at: ext.expire_at,
        subscription_url: ext.user.subscription_url,
        first_payment_of_referee,
    })
}

fn percent(amount: Decimal, pct: i64) -> Decimal {
    (amount * Decimal::from(pct) / Decimal::from(100)).round_dp(2)
}

/// Bonus days for the referrer on the referee's first payment. Returns the
/// referrer to notify, or `None` if the bonus could not be applied.
async fn reward_referrer(ctx: &AppContext, referrer_tg_id: i64) -> Option<i64> {
    let days = ctx.config.referral_bonus_days as i64;
    match subscription_service::add_days(ctx, referrer_tg_id, days).await {
        Ok(_) => {
            info!(
                "🤝 Бонус начислен рефереру tg_id={} дней={}",
                referrer_tg_id, days
            );
            Some(referrer_tg_id)
        }
        Err(e) => {
            error!(
                "❌ Бонус рефереру tg_id={} ({} дн.) не начислен, нужно начислить вручную: {:#}",
                referrer_tg_id, days, e
            );
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    #[test]
    fn usdt_amount_is_rounded_up_to_cents() {
        assert_eq!(
            crypto_amount(dec("3.00"), Decimal::ONE, Asset::Usdt),
            Some(dec("3"))
        );
        assert_eq!(
            crypto_amount(dec("8.551"), Decimal::ONE, Asset::Usdt),
            Some(dec("8.56"))
        );
    }

    #[test]
    fn crypto_amount_rounds_up() {
        assert_eq!(
            crypto_amount(dec("15.84"), dec("100000"), Asset::Btc),
            Some(dec("0.000159"))
        );
        assert_eq!(
            crypto_amount(dec("1"), dec("3"), Asset::Ltc),
            Some(dec("0.333334"))
        );
    }

    #[test]
    fn crypto_amount_rejects_bad_rates() {
        assert_eq!(crypto_amount(dec("1"), Decimal::ZERO, Asset::Btc), None);
        assert_eq!(crypto_amount(dec("1"), dec("-2"), Asset::Btc), None);
    }

    #[test]
    fn stars_amount_rounds_up_and_falls_back() {
        let fallback = dec("0.015");
        assert_eq!(stars_amount(dec("3.00"), Some(dec("0.013")), fallback), 231);
        assert_eq!(stars_amount(dec("3.00"), None, fallback), 200);
        // An implausible live rate is ignored.
        assert_eq!(stars_amount(dec("3.00"), Some(dec("5")), fallback), 200);
        assert_eq!(stars_amount(dec("0.001"), Some(dec("0.013")), fallback), 1);
    }

    #[test]
    fn stars_payload_round_trips_and_accepts_old_links() {
        let p = StarsPayload {
            bot_uuid: Uuid::nil(),
            plan_id: 4,
            tg_id: 42,
            amount: Some((2271, 2952)),
        };
        assert_eq!(StarsPayload::parse(&p.encode()), Some(p.clone()));
        assert!(
            p.encode().len() <= 128,
            "Telegram limits payloads to 128 bytes"
        );
        assert_eq!(p.amount_usd(dec("1")), dec("29.52"));

        let old = StarsPayload::parse(&format!("stars:{}:4:42", Uuid::nil())).unwrap();
        assert_eq!(old.amount, None);
        assert_eq!(old.amount_usd(dec("29.52")), dec("29.52"));

        for bad in [
            "",
            "stars",
            "stars:x:4:42",
            "stars:00000000-0000-0000-0000-000000000000:4:abc",
            "stars:00000000-0000-0000-0000-000000000000:4:42:5",
            "crypto:00000000-0000-0000-0000-000000000000:4:42",
        ] {
            assert_eq!(StarsPayload::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn shares_are_rounded_to_cents() {
        assert_eq!(percent(dec("3.00"), 15), dec("0.45"));
        assert_eq!(percent(dec("8.55"), 15), dec("1.28"));
        assert_eq!(percent(dec("8.55"), 0), dec("0"));
    }
}

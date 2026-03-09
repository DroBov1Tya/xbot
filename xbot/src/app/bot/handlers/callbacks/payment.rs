use std::sync::Arc;

use anyhow::{Error, Result};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, LabeledPrice, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::payment;
use crate::app::bot::runner::AppState;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::service::payments;
use crate::constants;

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn duration_to_days(duration: &str) -> Option<(i64, u32)> {
    // (days, stars_price)
    match duration {
        "month" => Some((30, constants::STARS_MONTH)),
        "six" => Some((180, constants::STARS_SIX)),
        "year" => Some((365, constants::STARS_YEAR)),
        _ => None,
    }
}

fn duration_label(duration: &str, lang: &str) -> &'static str {
    match (duration, lang) {
        ("month", "ru") => "⏳ Подписка на 1 месяц",
        ("month", _) => "⏳ 1 Month Subscription",
        ("six", "ru") => "🕰 Подписка на 6 месяцев",
        ("six", _) => "🕰 6 Months Subscription",
        ("year", "ru") => "🌍 Подписка на 1 год",
        ("year", _) => "🌍 1 Year Subscription",
        _ => "Subscription",
    }
}

fn plan_id_for_duration(duration: &str) -> Option<i32> {
    match duration {
        "month" => Some(1),
        "three"   => Some(2),
        "six"   => Some(3),
        "year"  => Some(4),
        _       => None,
    }
}

async fn fetch_prices(ticker: &str, state: &Arc<AppState>) -> Option<(f64, f64, f64)> {
    match payments::get_subscription_prices(ticker, &state.pool).await {
        Ok(p) => Some((p.month, p.six, p.year)),
        Err(e) => {
            error!("fetch_prices ticker={} err={}", ticker, e);
            None
        }
    }
}

// ─── Payment Methods ─────────────────────────────────────────────────────────

pub async fn select_method(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::payment_methods(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(payment::payment_methods(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// ─── Stars ────────────────────────────────────────────────────────────────────

pub async fn select_stars(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::stars_plans(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(payment::stars_plans(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_stars_invoice(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
    duration: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let Some((_, stars)) = duration_to_days(duration) else {
        error!("create_stars_invoice unknown duration={}", duration);
        return Ok(());
    };

    bot.send_invoice(
        ctx.user.chat_id,
        duration_label(duration, ctx.user.language.as_str()),
        "VPN subscription",
        &format!("stars_{}", duration),
        "",
        "XTR",
        vec![LabeledPrice {
            label: "VPN".to_string(),
            amount: stars,
        }],
    )
    .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// ─── Crypto ───────────────────────────────────────────────────────────────────

pub async fn select_crypto(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::crypto_currencies(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(payment::crypto_currencies(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn select_crypto_plan(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
    currency: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let Some((one, six, year)) = fetch_prices(currency, &state).await else {
        bot.answer_callback_query(&query.id)
            .text("❌ Не удалось загрузить цены, попробуйте позже.")
            .await?;
        return Ok(());
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::crypto_plan(lang, currency, one, six, year))
        .parse_mode(ParseMode::Html)
        .reply_markup(payment::crypto_plans(lang, currency, one, six, year))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_crypto_invoice(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
    duration: &str,
    currency: &str,
    amount: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let plan_id = plan_id_for_duration(duration)
            .ok_or_else(|| anyhow::anyhow!("unknown duration: {}", duration))?;

    let invoice = match payments::create_cryptobot_invoice(
        ctx.user.tgid,
        currency.to_string(),
        amount.to_string(),
        duration_label(duration, lang).to_string(),
        plan_id,
        &state.pool,
    )
    .await
    {
        Ok(inv) => inv,
        Err(e) => {
            error!(
                "create_crypto_invoice tg_id={} currency={} err={}",
                ctx.user.tgid, currency, e
            );
            bot.answer_callback_query(&query.id)
                .text("❌ Ошибка создания инвойса. Попробуйте позже.")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::invoice(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(payment::invoice(lang, &invoice.pay_url))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

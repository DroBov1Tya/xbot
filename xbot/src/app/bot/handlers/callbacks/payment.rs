use std::sync::Arc;

use anyhow::{Error, Result};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, LabeledPrice, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::payment;
use crate::app::bot::runner::AppState;
use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::services::payments_service;
use crate::config;

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn duration_to_days(duration: &str) -> Option<(i64, u32)> {
    // (days, stars_price)
    match duration {
        "month" => Some((30, config::cfg().stars_month)),
        "three" => Some((90, config::cfg().stars_three)),
        "six" => Some((180, config::cfg().stars_six)),
        "year" => Some((365, config::cfg().stars_year)),
        _ => None,
    }
}

fn duration_label(duration: &str, lang: &str) -> &'static str {
    match (duration, lang) {
        ("month", "ru") => "⏳ Подписка на 1 месяц",
        ("month", _) => "⏳ 1 Month Subscription",
        ("three", "ru") => "🗓️ Подписка на 3 месяца",
        ("three", _) => "🗓️ 3 Months Subscription",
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
        "three" => Some(2),
        "six" => Some(3),
        "year" => Some(4),
        _ => None,
    }
}

async fn fetch_prices(ticker: &str, state: &Arc<AppState>) -> Option<(f64, f64, f64, f64)> {
    match payments_service::get_subscription_prices(ticker, &state.pool).await {
        Ok(p) => Some((p.month, p.three, p.six, p.year)),
        Err(e) => {
            error!("fetch_prices ticker={} err={}", ticker, e);
            None
        }
    }
}

// ─── Payment Methods ─────────────────────────────────────────────────────────

pub async fn select_method(
    bot: MyBot,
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
    bot: MyBot,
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
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    duration: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let lang = ctx.user.language.as_str();

    let Some((_days, stars)) = duration_to_days(duration) else {
        error!("create_stars_invoice unknown duration={}", duration);
        return Ok(());
    };

    let (title, description, payload) = match duration {
        "month" => (
            match lang {
                "ru" => "VPN на 1 месяц",
                _ => "VPN for 1 month",
            },
            match lang {
                "ru" => "Подписка на 30 дней",
                _ => "30-day subscription",
            },
            "stars_month",
        ),
        "six" => (
            match lang {
                "ru" => "VPN на 6 месяцев",
                _ => "VPN for 6 months",
            },
            match lang {
                "ru" => "Подписка на 180 дней",
                _ => "180-day subscription",
            },
            "stars_six",
        ),
        "year" => (
            match lang {
                "ru" => "VPN на 1 год",
                _ => "VPN for 1 year",
            },
            match lang {
                "ru" => "Подписка на 365 дней",
                _ => "365-day subscription",
            },
            "stars_year",
        ),
        other => {
            error!("create_stars_invoice unknown duration={}", other);
            return Ok(());
        }
    };

    bot.answer_callback_query(query.id.clone()).await?;

    bot.send_invoice(
        ctx.user.chat_id,
        title,
        description,
        payload,
        "XTR",
        vec![LabeledPrice {
            label: "VPN".to_string(),
            amount: stars,
        }],
    )
    .await?;

    Ok(())
}

// ─── Crypto ───────────────────────────────────────────────────────────────────

pub async fn select_crypto(
    bot: MyBot,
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
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    currency: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let Some((one, three, six, year)) = fetch_prices(currency, &state).await else {
        bot.answer_callback_query(query.id)
            .text("❌ Не удалось загрузить цены, попробуйте позже.")
            .await?;
        return Ok(());
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::crypto_plan(lang, currency, one, three, six, year))
        .parse_mode(ParseMode::Html)
        .reply_markup(payment::crypto_plans(lang, currency, one, three, six, year))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_crypto_invoice(
    bot: MyBot,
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

    let invoice = match payments_service::create_cryptobot_invoice(
        ctx.user.tg_id,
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
                ctx.user.tg_id, currency, e
            );
            bot.answer_callback_query(query.id)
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

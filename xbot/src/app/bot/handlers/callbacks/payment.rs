use std::sync::Arc;

use anyhow::{Error, Result, anyhow};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, LabeledPrice, ParseMode},
};
use tracing::{error, warn};
use url::Url;

use crate::app::bot::handlers::buttons;
use crate::app::bot::runner::AppState;
use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{plans, rates};
use crate::app::services::payments_service::{self, PLAN_CODES};
use crate::config;

// Helpers

fn duration_label(duration: &str, lang: &str) -> &'static str {
    match (duration, lang) {
        ("3day", "ru") => "📱 Подписка на 3 дня",
        ("3day", _) => "📱 3-Day Subscription",
        ("week", "ru") => "📱 Подписка на неделю",
        ("week", _) => "📱 1-Week Subscription",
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

async fn alert(bot: &MyBot, query: &CallbackQuery, message: String) -> Result<()> {
    bot.answer_callback_query(query.id.clone())
        .text(message)
        .show_alert(true)
        .await?;
    Ok(())
}

// Payment Methods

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
        .reply_markup(buttons::payment::payment_methods(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// Stars

pub async fn select_stars(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let bot_plans = plans::get_plans_with_bot_prices(&state.bot_info.bot_uuid, &state.pool).await?;
    let xtr_rate = rates::get_xtr_rate(&state.pool).await;
    if xtr_rate.is_none() {
        warn!("XTR rate not found in DB, using XTR_FALLBACK_RATE");
    }

    let offers: Vec<(&str, u32, i32)> = PLAN_CODES
        .iter()
        .filter_map(|(duration, plan_id)| {
            let plan = bot_plans.iter().find(|p| p.id == *plan_id)?;
            let stars = payments_service::stars_amount(
                plan.bot_price,
                xtr_rate,
                config::cfg().xtr_fallback_rate,
            );
            Some((*duration, stars, plan.duration_days))
        })
        .collect();

    if offers.is_empty() {
        return alert(&bot, &query, text::generic_error(lang)).await;
    }

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::stars_plans(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::stars_plans(lang, &offers))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

/// The invoice is issued by the main bot, which receives the Stars; the payload
/// carries the bot the user bought in. See `rw_controller::handle_successful_payment_stars`.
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

    let Some(plan_id) = payments_service::plan_id_for_duration(duration) else {
        warn!("create_stars_invoice unknown duration={}", duration);
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    };

    let plan =
        payments_service::find_bot_plan(&state.bot_info.bot_uuid, plan_id, &state.pool).await?;
    let price_stars = payments_service::stars_amount(
        plan.bot_price,
        rates::get_xtr_rate(&state.pool).await,
        config::cfg().xtr_fallback_rate,
    );

    let main_bot = teloxide::Bot::new(&config::cfg().bot_token);

    let label = text::plan_label(lang, plan.duration_days);
    let (title, description) = match lang {
        "ru" => (
            format!("VPN на {}", label),
            format!("Подписка {}", plan.name),
        ),
        _ => (
            format!("VPN for {}", label),
            format!("Subscription {}", plan.name),
        ),
    };

    let payload = format!(
        "stars:{}:{}:{}",
        state.bot_info.bot_uuid, plan_id, ctx.user.tg_id
    );

    let invoice_link = main_bot
        .create_invoice_link(
            title,
            description,
            payload,
            "XTR",
            vec![LabeledPrice {
                label: "VPN".to_string(),
                amount: price_stars,
            }],
        )
        .await
        .map_err(|e| anyhow!("create_invoice_link failed: {}", e))?;

    let invoice_link =
        Url::parse(&invoice_link).map_err(|e| anyhow!("invalid invoice link: {}", e))?;

    bot.answer_callback_query(query.id.clone()).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::stars_invoice(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::invoice_stars(lang, invoice_link))
        .await?;

    Ok(())
}

// Crypto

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
        .reply_markup(buttons::payment::crypto_currencies(lang))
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

    if !payments_service::is_supported_asset(currency) {
        warn!("select_crypto_plan unsupported currency={}", currency);
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    }

    let quotes = match payments_service::crypto_quotes(
        currency,
        &state.bot_info.bot_uuid,
        &state.pool,
    )
    .await
    {
        Ok(q) if !q.is_empty() => q,
        Ok(_) => return alert(&bot, &query, text::generic_error(lang)).await,
        Err(e) => {
            error!("crypto_quotes currency={} err={:#}", currency, e);
            return alert(&bot, &query, text::prices_unavailable(lang)).await;
        }
    };

    let lines: Vec<(i32, String)> = quotes
        .iter()
        .map(|q| (q.duration_days, q.amount.to_string()))
        .collect();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::crypto_plan(lang, currency, &lines))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::crypto_plans(lang, currency, &quotes))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

/// The amount is always computed here; anything the client sends besides the plan
/// and the asset is ignored.
pub async fn create_crypto_invoice(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    duration: &str,
    currency: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    if !payments_service::is_supported_asset(currency)
        || payments_service::plan_id_for_duration(duration).is_none()
    {
        warn!(
            "create_crypto_invoice rejected duration={} currency={}",
            duration, currency
        );
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    }

    let invoice = match payments_service::create_cryptobot_invoice(
        ctx.user.tg_id,
        &state.bot_info.bot_uuid,
        currency,
        duration,
        duration_label(duration, lang).to_string(),
        &state.pool,
    )
    .await
    {
        Ok(inv) => inv,
        Err(e) => {
            error!(
                "create_crypto_invoice tg_id={} currency={} err={:#}",
                ctx.user.tg_id, currency, e
            );
            return alert(&bot, &query, text::invoice_failed(lang)).await;
        }
    };

    let Ok(pay_url) = Url::parse(&invoice.pay_url) else {
        error!("CryptoBot returned invalid pay_url={}", invoice.pay_url);
        return alert(&bot, &query, text::invoice_failed(lang)).await;
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::invoice(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::invoice(lang, pay_url))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

use std::sync::Arc;

use anyhow::{Error, Result};
use rust_decimal::prelude::ToPrimitive;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, LabeledPrice, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::payment;
use crate::app::bot::runner::AppState;
use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::plans;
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
    match payments_service::get_subscription_prices(ticker, &state.pool, &state.bot_info.bot_uuid)
        .await
    {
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

    let plan_id = plan_id_for_duration(duration)
        .ok_or_else(|| anyhow::anyhow!("unknown duration: {}", duration))?;

    let bot_plans = plans::get_plans_with_bot_prices(&state.bot_info.bot_uuid, &state.pool)
        .await
        .map_err(|e| anyhow::anyhow!("failed to get plans for bot: {}", e))?;

    let plan = bot_plans
        .into_iter()
        .find(|p| p.id == plan_id)
        .ok_or_else(|| anyhow::anyhow!("plan id={} not found", plan_id))?;

    let price_stars = plan
        .bot_price
        .to_f64()
        .unwrap_or(0.0)
        .round() as i64;

    if price_stars <= 0 {
        bot.answer_callback_query(query.id.clone())
            .text("❌ Некорректная цена. Обратитесь в поддержку.")
            .show_alert(true)
            .await?;
        return Ok(());
    }

    let main_bot = teloxide::Bot::new(&config::cfg().bot_token);

    let (title, description) = match lang {
        "ru" => (
            format!("VPN на {}", plan.name),
            format!("Подписка {}", plan.name),
        ),
        _ => (
            format!("VPN for {}", plan.name),
            format!("Subscription {}", plan.name),
        ),
    };

    let payment_key = ctx.user.tg_id.to_string();
    
    let payload = format!(
        "stars:{}:{}:{}",
        state.bot_info.bot_uuid, plan_id, payment_key
    );

    let invoice_link = main_bot
        .create_invoice_link(
            title,
            description,
            payload,
            "XTR",
            vec![LabeledPrice {
                label: "VPN".to_string(),
                amount: price_stars as u32,
            }],
        )
        .await
        .map_err(|e| anyhow::anyhow!("create_invoice_link failed: {}", e))?;

    bot.answer_callback_query(query.id.clone()).await?;

    let text_msg = match lang {
        "ru" => "💳 <b>Оплата звездами</b>\n\nНажмите кнопку ниже, чтобы перейти к безопасной оплате через Telegram Stars.",
        _ => "💳 <b>Pay with Stars</b>\n\nClick the button below to proceed with secure Telegram Stars payment.",
    };

    let btn_text = match lang {
        "ru" => format!("Оплатить ⭐️ {}", price_stars),
        _ => format!("Pay ⭐️ {}", price_stars),
    };

    let keyboard = InlineKeyboardMarkup::new(vec![vec![InlineKeyboardButton::url(
        btn_text,
        invoice_link.parse()?,
    )]]);

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text_msg)
        .parse_mode(ParseMode::Html)
        .reply_markup(keyboard)
        .await?;


    let key = payment_key.clone();
    let pool = state.pool.clone();
    let bot_clone = bot.clone();
    let chat_id = ctx.user.chat_id;
    let lang_owned = lang.to_string();

    tokio::spawn(async move {
        use tokio::time::{sleep, Duration};
        for _ in 0..(3600 / 10) {
            match payments_service::is_stars_payment_done(&pool, &key).await {
                Ok(true) => {
                    let text = match lang_owned.as_str() {
                        "ru" => "✅ Оплата получена, подписка скоро будет активирована.",
                        _ => "✅ Payment received, your subscription will be activated soon.",
                    };

                    if let Err(e) = bot_clone
                        .send_message(chat_id, text)
                        .parse_mode(ParseMode::Html)
                        .await
                    {
                        error!("notify user after stars payment key={} err={}", key, e);
                    }

                    break;
                }
                Ok(false) => {
                    sleep(Duration::from_secs(10)).await;
                }
                Err(e) => {
                    error!("check stars payment key={} err={}", key, e);
                    sleep(Duration::from_secs(10)).await;
                }
            }
        }
    });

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

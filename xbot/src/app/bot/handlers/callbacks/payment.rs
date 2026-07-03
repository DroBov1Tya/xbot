use std::sync::Arc;

use anyhow::{Error, Result};
use rust_decimal::prelude::ToPrimitive;
use teloxide::types::InputFile;
use teloxide::{
    prelude::*,
    types::{CallbackQuery, LabeledPrice, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons;
use crate::app::bot::runner::AppState;
use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{plans, rates, user};
use crate::app::services::payments_service;
use crate::config;

// Helpers

fn duration_to_days(duration: &str) -> Option<(i64, u32)> {
    // (days, stars_price)
    match duration {
        "3day" => Some((3, config::cfg().stars_3day)),
        "week" => Some((7, config::cfg().stars_week)),
        "month" => Some((30, config::cfg().stars_month)),
        "three" => Some((90, config::cfg().stars_three)),
        "six" => Some((180, config::cfg().stars_six)),
        "year" => Some((365, config::cfg().stars_year)),
        _ => None,
    }
}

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

fn plan_id_for_duration(duration: &str) -> Option<i32> {
    match duration {
        "3day" => Some(5),
        "week" => Some(6),
        "month" => Some(1),
        "three" => Some(2),
        "six" => Some(3),
        "year" => Some(4),
        _ => None,
    }
}

async fn fetch_prices(
    ticker: &str,
    state: &Arc<AppState>,
) -> Option<(f64, f64, f64, f64, f64, f64)> {
    match payments_service::get_subscription_prices(ticker, &state.pool, &state.bot_info.bot_uuid)
        .await
    {
        Ok(p) => Some((p.day3, p.week, p.month, p.three, p.six, p.year)),
        Err(e) => {
            error!("fetch_prices ticker={} err={}", ticker, e);
            None
        }
    }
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

    let bot_plans = plans::get_plans_with_bot_prices(&state.bot_info.bot_uuid, &state.pool)
        .await
        .map_err(|e| anyhow::anyhow!("failed to get plans for bot: {}", e))?;

    let xtr_rate = rates::get_xtr_rate(&state.pool).await.unwrap_or_else(|| {
        tracing::warn!("XTR rate not found in DB, using fallback 0.013");
        0.013
    });

    let mut price_stars = |plan_id: i32| -> i64 {
        bot_plans
            .iter()
            .find(|p| p.id == plan_id)
            .and_then(|p| {
                let usd = p.bot_price.to_f64()?;
                let stars = if xtr_rate > 0.0 {
                    (usd / xtr_rate).ceil() as i64
                } else {
                    (usd / 0.013).ceil() as i64
                };
                Some(stars.max(1))
            })
            .unwrap_or(0)
    };

    let price_3days = price_stars(5);
    let price_1_week = price_stars(6);
    let price_1_month = price_stars(1);
    let price_3_months = price_stars(2);
    let price_6_months = price_stars(3);
    let price_1_year = price_stars(4);

    if price_3days <= 0
        && price_1_week <= 0
        && price_1_month <= 0
        && price_3_months <= 0
        && price_6_months <= 0
        && price_1_year <= 0
    {
        bot.answer_callback_query(query.id)
            .text("❌ Ошибка получения цен. Обратитесь в поддержку.")
            .show_alert(true)
            .await?;
        return Ok(());
    }

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::stars_plans(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::stars_plans(
            lang,
            [
                price_3days,
                price_1_week,
                price_1_month,
                price_3_months,
                price_6_months,
                price_1_year,
            ],
        ))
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

    let price_usd = plan.bot_price.to_f64().unwrap_or(0.0);

    let price_stars: i64 = match rates::get_xtr_rate(&state.pool).await {
        Some(rate) if rate > 0.0 => (price_usd / rate).ceil() as i64,
        _ => {
            tracing::warn!("XTR rate not found in DB, using fallback 0.013");
            (price_usd / 0.013).ceil() as i64
        }
    };

    if price_stars <= 0 {
        bot.answer_callback_query(query.id)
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

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::stars_invoice(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::invoice_stars(
            lang,
            invoice_link,
            price_stars,
        ))
        .await?;

    let key = payment_key.clone();
    let tg_id = ctx.user.tg_id;
    let pool = state.pool.clone();
    let bot_clone = bot.clone();
    let chat_id = ctx.user.chat_id;
    let lang_owned = lang.to_string();

    tokio::spawn(async move {
        use tokio::time::{Duration, sleep};

        for _ in 0..(3600 / 10) {
            match payments_service::is_stars_payment_done(&pool, &key).await {
                Ok(true) => {
                    let sub_url = match user::get_subscription_sub_url(tg_id, &pool).await {
                        Ok(Some(url)) => url,
                        Ok(None) => {
                            error!("sub_url not found after stars payment tg_id={}", tg_id);
                            break;
                        }
                        Err(e) => {
                            error!("get_subscription_sub_url tg_id={} err={}", tg_id, e);
                            break;
                        }
                    };

                    let image_filename = match plan_id {
                        1 | 2 | 3 | 4 => format!("{}.jpg", plan_id),
                        _ => "1.jpg".to_string(),
                    };

                    let photo_path = format!("./images/{}", image_filename);
                    let photo = InputFile::file(photo_path.clone());

                    if let Err(e) = bot_clone
                        .send_photo(chat_id, photo)
                        .caption(text::stars_done(lang_owned.as_str(), sub_url))
                        .parse_mode(ParseMode::Html)
                        .await
                    {
                        error!(
                            "notify user after stars payment tg_id={} key={} err={}",
                            tg_id, key, e
                        );
                    }

                    break;
                }
                Ok(false) => sleep(Duration::from_secs(10)).await,
                Err(e) => {
                    error!("check stars payment key={} err={}", key, e);
                    sleep(Duration::from_secs(10)).await;
                }
            }
        }
    });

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

    let Some((day3, week, one, three, six, year)) = fetch_prices(currency, &state).await else {
        bot.answer_callback_query(query.id)
            .text("❌ Не удалось загрузить цены, попробуйте позже.")
            .await?;
        return Ok(());
    };

    let round4 = |v: f64| (v * 10_000.0).round() / 10_000.0;
    let (day3, week, one, three, six, year) = (
        round4(day3),
        round4(week),
        round4(one),
        round4(three),
        round4(six),
        round4(year),
    );

    let is_btc = currency.eq_ignore_ascii_case("BTC");
    let (day3, week, one, three) = if is_btc {
        (0.0, 0.0, 0.0, 0.0)
    } else {
        (day3, week, one, three)
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::crypto_plan(
            lang, currency, day3, week, one, three, six, year,
        ))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::crypto_plans(
            lang, currency, day3, week, one, three, six, year,
        ))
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
        state.bot_info.bot_uuid.clone(),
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
        .reply_markup(buttons::payment::invoice(lang, &invoice.pay_url))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

use std::sync::Arc;

use anyhow::Error;
use teloxide::{
    prelude::*,
    types::{CallbackQuery, LabeledPrice, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::payment;
use crate::app::bot::runner::AppState;
use crate::app::bot::utils::register::resolve_callback;
use crate::app::bot::utils::text;
use crate::app::service::payments;

// ─── Types ───────────────────────────────────────────────────────────────────

type HandlerResult = Result<(), Error>;

// ─── Payment Methods ─────────────────────────────────────────────────────────
// Добавить новый метод:
//   1. Новый вариант в PaymentMethod (и CryptoAsset если крипта)
//   2. Arm в PaymentMethod::from_str()
//   3. Arm в match payment_method внутри create_invoice()
//   4. Новая функция create_X_invoice()
//   5. Arm в роутере runner.rs: ["pay_with_X"] => callbacks::payment::pay(...)

#[derive(Debug, Clone)]
pub enum PaymentMethod {
    Crypto(CryptoAsset),
    TelegramStars,
    // Card,
    // Sbp,
}

#[derive(Debug, Clone)]
pub enum CryptoAsset {
    Usdt,
    Btc,
    Ltc,
    Ton,
}

impl PaymentMethod {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "USDT" => Some(Self::Crypto(CryptoAsset::Usdt)),
            "BTC" => Some(Self::Crypto(CryptoAsset::Btc)),
            "LTC" => Some(Self::Crypto(CryptoAsset::Ltc)),
            "TON" => Some(Self::Crypto(CryptoAsset::Ton)),
            "STARS" => Some(Self::TelegramStars),
            _ => None,
        }
    }
}

impl CryptoAsset {
    pub fn ticker(&self) -> &'static str {
        match self {
            Self::Usdt => "USDT",
            Self::Btc => "BTC",
            Self::Ltc => "LTC",
            Self::Ton => "TON",
        }
    }
}

// ─── Pricing Helpers ─────────────────────────────────────────────────────────

async fn fetch_prices(asset: &CryptoAsset, state: &Arc<AppState>) -> Option<(f64, f64, f64)> {
    match payments::get_subscription_prices(asset.ticker(), &state.pool).await {
        Ok(p) => Some((p.month, p.six, p.year)),
        Err(e) => {
            error!("❌ Получение цен, Актив: {}, Ошибка: {}", asset.ticker(), e);
            None
        }
    }
}

fn invoice_description(duration: &str, lang: &str) -> String {
    match (duration, lang) {
        ("month", "ru") => "⏳ 1 Месяц подписки",
        ("month", _) => "⏳ 1 Month subscription",
        ("six", "ru") => "🕰️ 6 Месяцев подписки",
        ("six", _) => "🕰️ 6 Months subscription",
        ("year", "ru") => "🌍 1 Год подписки",
        ("year", _) => "🌍 1 Year subscription",
        _ => "Subscription",
    }
    .to_string()
}

fn stars_price_for_duration(duration: &str) -> u32 {
    match duration {
        "month" => 200,
        "six" => 1_000,
        "year" => 1_800,
        _ => 200,
    }
}

// ─── Public Handlers ─────────────────────────────────────────────────────────

pub async fn top_up(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> HandlerResult {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let (caption, markup) = match ctx.user.language.as_str() {
        "ru" => (
            text::TOP_UP_BALANCE_RU,
            payment::top_up_balance_ru(ctx.user.tgid),
        ),
        _ => (
            text::TOP_UP_BALANCE_EN,
            payment::top_up_balance(ctx.user.tgid),
        ),
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn select_crypto(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> HandlerResult {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let (caption, markup) = match ctx.user.language.as_str() {
        "ru" => (
            text::PAY_WITH_CRYPTO_RU,
            payment::pay_with_crypto_ru(ctx.user.tgid),
        ),
        _ => (
            text::PAY_WITH_CRYPTO_EN,
            payment::pay_with_crypto(ctx.user.tgid),
        ),
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn pay(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
    ticker: &str,
) -> HandlerResult {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let asset = match PaymentMethod::from_str(ticker) {
        Some(PaymentMethod::Crypto(a)) => a,
        _ => {
            error!("❌ Неизвестный или не-крипто тикер: {}", ticker);
            return Ok(());
        }
    };

    let (one, six, year) = match fetch_prices(&asset, &state).await {
        Some(p) => p,
        None => {
            bot.answer_callback_query(&query.id)
                .text("❌ Не удалось загрузить цены, попробуйте позже.")
                .await?;
            return Ok(());
        }
    };

    let tgid = ctx.user.tgid;
    let (caption, markup) = match (ctx.user.language.as_str(), ticker) {
        ("ru", "USDT") => (
            text::usdt_sub_ru(one, six, year),
            payment::pay_with_usdt_ru(tgid, one, six, year),
        ),
        (_, "USDT") => (
            text::usdt_sub_en(one, six, year),
            payment::pay_with_usdt(tgid, one, six, year),
        ),
        ("ru", "BTC") => (
            text::btc_sub_ru(six, year),
            payment::pay_with_btc_ru(tgid, six, year),
        ),
        (_, "BTC") => (
            text::btc_sub_en(six, year),
            payment::pay_with_btc(tgid, six, year),
        ),
        ("ru", "LTC") => (
            text::ltc_sub_ru(one, six, year),
            payment::pay_with_ltc_ru(tgid, one, six, year),
        ),
        (_, "LTC") => (
            text::ltc_sub_en(one, six, year),
            payment::pay_with_ltc(tgid, one, six, year),
        ),
        ("ru", "TON") => (
            text::ton_sub_ru(one, six, year),
            payment::pay_with_ton_ru(tgid, one, six, year),
        ),
        (_, "TON") => (
            text::ton_sub_en(one, six, year),
            payment::pay_with_ton(tgid, one, six, year),
        ),
        _ => {
            error!("❌ Нет UI-обработчика для тикера: {}", ticker);
            return Ok(());
        }
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_invoice(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
    duration: &str,
    method: &str,
    amount: &str,
) -> HandlerResult {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let payment_method = match PaymentMethod::from_str(method) {
        Some(m) => m,
        None => {
            error!("❌ Неизвестный метод оплаты: {}", method);
            return Ok(());
        }
    };

    match payment_method {
        PaymentMethod::Crypto(asset) => {
            create_crypto_invoice(&bot, state, &ctx, duration, asset, amount).await?;
        }
        PaymentMethod::TelegramStars => {
            create_stars_invoice(&bot, &ctx, duration).await?;
        } // PaymentMethod::Card => {
          //     create_card_invoice(&bot, &ctx, duration, amount).await?;
          // }
    }

    bot.answer_callback_query(&query.id).await?;
    Ok(())
}

// ─── Private Invoice Creators ─────────────────────────────────────────────────

async fn create_crypto_invoice(
    bot: &Bot,
    state: Arc<AppState>,
    ctx: &crate::app::bot::utils::register::CallbackContext,
    duration: &str,
    asset: CryptoAsset,
    amount: &str,
) -> HandlerResult {
    let description = invoice_description(duration, &ctx.user.language);

    let invoice = match payments::create_cryptobot_invoice(
        ctx.user.tgid,
        asset.ticker().to_string(),
        amount.to_string(),
        description,
        &state.pool,
    )
    .await
    {
        Ok(info) => info,
        Err(e) => {
            error!(
                "❌ Создание инвойса, TGID: {}, Актив: {}, Ошибка: {}",
                ctx.user.tgid,
                asset.ticker(),
                e
            );
            return Ok(());
        }
    };

    let (caption, markup) = match ctx.user.language.as_str() {
        "ru" => (
            text::CREATE_INVOICE_RU,
            payment::cryptopay_ru(ctx.user.tgid, &invoice.pay_url),
        ),
        _ => (
            text::CREATE_INVOICE_EN,
            payment::cryptopay_en(ctx.user.tgid, &invoice.pay_url),
        ),
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    Ok(())
}

async fn create_stars_invoice(
    bot: &Bot,
    ctx: &crate::app::bot::utils::register::CallbackContext,
    duration: &str,
) -> HandlerResult {
    let amount = stars_price_for_duration(duration);
    let title = invoice_description(duration, &ctx.user.language);

    bot.send_invoice(
        ctx.user.chat_id,
        title,
        "VPN subscription",
        "stars_payload",
        "",
        "XTR",
        vec![LabeledPrice {
            label: "VPN".to_string(),
            amount: amount as u32,
        }],
    )
    .await?;

    Ok(())
}

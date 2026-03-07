use std::sync::Arc;

use anyhow::Error;
use teloxide::{
    prelude::*,
    types::{CallbackQuery, ChatId, MessageId, LabeledPrice, ParseMode},
};
use tracing::error;

use crate::app::bot::dependencies::text;
use crate::app::bot::handlers::buttons::payment;
use crate::app::bot::runner::AppState;
use crate::app::service::{payments, user};
use crate::constants;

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
            "USDT"  => Some(Self::Crypto(CryptoAsset::Usdt)),
            "BTC"   => Some(Self::Crypto(CryptoAsset::Btc)),
            "LTC"   => Some(Self::Crypto(CryptoAsset::Ltc)),
            "TON"   => Some(Self::Crypto(CryptoAsset::Ton)),
            "STARS" => Some(Self::TelegramStars),
            _       => None,
        }
    }
}

impl CryptoAsset {
    fn coingecko_id(&self) -> Option<&'static str> {
        match self {
            Self::Usdt => None,
            Self::Btc  => Some("bitcoin"),
            Self::Ltc  => Some("litecoin"),
            Self::Ton  => Some("the-open-network"),
        }
    }

    fn ticker(&self) -> &'static str {
        match self {
            Self::Usdt => "USDT",
            Self::Btc  => "BTC",
            Self::Ltc  => "LTC",
            Self::Ton  => "TON",
        }
    }
}

// ─── Callback Context ────────────────────────────────────────────────────────

struct CallbackContext {
    chat_id:    ChatId,
    message_id: MessageId,
    language:   String,
}

async fn resolve(query: &CallbackQuery) -> Option<CallbackContext> {
    let msg        = query.message.as_ref()?;
    let chat_id    = msg.chat().id;
    let message_id = msg.id();

    ensure_user_exists(chat_id.0).await;

    let language = match user::get_user_language(chat_id.0).await {
        Ok(lang) => lang,
        Err(e) => {
            error!("❌ Failed to get user language: {:?}", e);
            return None;
        }
    };

    Some(CallbackContext { chat_id, message_id, language })
}

async fn ensure_user_exists(tg_id: i64) {
    match user::get_user_info(tg_id).await {
        Ok(false) | Err(_) => {
            if let Err(e) = user::create_user(tg_id).await {
                error!("❌ Failed to create user {}: {:?}", tg_id, e);
            }
        }
        Ok(true) => {}
    }
}

// ─── Pricing Helpers ─────────────────────────────────────────────────────────

async fn fetch_crypto_prices(coingecko_id: &str) -> Option<(f64, f64, f64)> {
    let prices = payments::process_subscription_prices(coingecko_id).await;
    let one  = *prices.get("one_month_crypto")?;
    let six  = *prices.get("six_month_crypto")?;
    let year = *prices.get("twelve_month_crypto")?;
    Some((one, six, year))
}

fn invoice_description(duration: &str, lang: &str) -> String {
    match (duration, lang) {
        ("month", "ru") => "⏳ 1 Месяц подписки",
        ("month", _)    => "⏳ 1 Month subscription",
        ("six",   "ru") => "🕰️ 6 Месяцев подписки",
        ("six",   _)    => "🕰️ 6 Months subscription",
        ("year",  "ru") => "🌍 1 Год подписки",
        ("year",  _)    => "🌍 1 Year subscription",
        _               => "Subscription",
    }
    .to_string()
}

fn stars_price_for_duration(duration: &str) -> u32 {
    match duration {
        "month" => 200,
        "six"   => 1_000,
        "year"  => 1_800,
        _       => 200,
    }
}

// ─── Public Handlers ─────────────────────────────────────────────────────────

pub async fn top_up(
    bot:    Bot,
    query:  CallbackQuery,
    _state: Arc<AppState>,
) -> HandlerResult {
    let Some(ctx) = resolve(&query).await else { return Ok(()); };

    let (caption, markup) = match ctx.language.as_str() {
        "ru" => (text::TOP_UP_BALANCE_RU, payment::top_up_balance_ru(ctx.chat_id.0)),
        _    => (text::TOP_UP_BALANCE_EN, payment::top_up_balance(ctx.chat_id.0)),
    };

    bot.edit_message_caption(ctx.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn select_crypto(
    bot:    Bot,
    query:  CallbackQuery,
    _state: Arc<AppState>,
) -> HandlerResult {
    let Some(ctx) = resolve(&query).await else { return Ok(()); };

    let (caption, markup) = match ctx.language.as_str() {
        "ru" => (text::PAY_WITH_CRYPTO_RU, payment::pay_with_crypto_ru(ctx.chat_id.0)),
        _    => (text::PAY_WITH_CRYPTO_EN, payment::pay_with_crypto(ctx.chat_id.0)),
    };

    bot.edit_message_caption(ctx.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn pay(
    bot:    Bot,
    query:  CallbackQuery,
    _state: Arc<AppState>,
    ticker: &str,
) -> HandlerResult {
    let Some(ctx) = resolve(&query).await else { return Ok(()); };

    let asset = match PaymentMethod::from_str(ticker) {
        Some(PaymentMethod::Crypto(a)) => a,
        _ => {
            error!("❌ Unknown or non-crypto ticker in pay(): {}", ticker);
            return Ok(());
        }
    };

    let (one, six, year) = match asset.coingecko_id() {
        None     => (constants::ONE_MONTH_PRICE, constants::SIX_MONTH_PRICE, constants::YEAR_PRICE),
        Some(id) => match fetch_crypto_prices(id).await {
            Some(prices) => prices,
            None => {
                error!("❌ Failed to fetch prices for {}", ticker);
                return Ok(());
            }
        },
    };

    let (caption, markup) = match (ctx.language.as_str(), ticker) {
        ("ru", "USDT") => (text::usdt_sub_ru(one, six, year), payment::pay_with_usdt_ru(ctx.chat_id.0, one, six, year)),
        (_,    "USDT") => (text::usdt_sub_en(one, six, year), payment::pay_with_usdt(ctx.chat_id.0, one, six, year)),
        ("ru", "BTC")  => (text::btc_sub_ru(six, year),       payment::pay_with_btc_ru(ctx.chat_id.0, six, year)),
        (_,    "BTC")  => (text::btc_sub_en(six, year),       payment::pay_with_btc(ctx.chat_id.0, six, year)),
        ("ru", "LTC")  => (text::ltc_sub_ru(one, six, year),  payment::pay_with_ltc_ru(ctx.chat_id.0, one, six, year)),
        (_,    "LTC")  => (text::ltc_sub_en(one, six, year),  payment::pay_with_ltc(ctx.chat_id.0, one, six, year)),
        ("ru", "TON")  => (text::ton_sub_ru(one, six, year),  payment::pay_with_ton_ru(ctx.chat_id.0, one, six, year)),
        (_,    "TON")  => (text::ton_sub_en(one, six, year),  payment::pay_with_ton(ctx.chat_id.0, one, six, year)),
        _ => {
            error!("❌ No UI handler for ticker: {}", ticker);
            return Ok(());
        }
    };

    bot.edit_message_caption(ctx.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_invoice(
    bot:      Bot,
    query:    CallbackQuery,
    _state:   Arc<AppState>,
    duration: &str,
    method:   &str,
    amount:   &str,
) -> HandlerResult {
    let Some(ctx) = resolve(&query).await else { return Ok(()); };

    let payment_method = match PaymentMethod::from_str(method) {
        Some(m) => m,
        None => {
            error!("❌ Unknown payment method: {}", method);
            return Ok(());
        }
    };

    match payment_method {
        PaymentMethod::Crypto(asset) => {
            create_crypto_invoice(&bot, &query, &ctx, duration, asset, amount).await?;
        }
        PaymentMethod::TelegramStars => {
            create_stars_invoice(&bot, &query, &ctx, duration).await?;
        }
        // PaymentMethod::Card => {
        //     create_card_invoice(&bot, &query, &ctx, duration, amount).await?;
        // }
    }

    bot.answer_callback_query(&query.id).await?;
    Ok(())
}

// ─── Private Invoice Providers ───────────────────────────────────────────────

async fn create_crypto_invoice(
    bot:      &Bot,
    _query:   &CallbackQuery,
    ctx:      &CallbackContext,
    duration: &str,
    asset:    CryptoAsset,
    amount:   &str,
) -> HandlerResult {
    let description = invoice_description(duration, &ctx.language);

    let invoice = match payments::create_invoice_directly(
        ctx.chat_id.0,
        asset.ticker().to_string(),  // теперь передаём "USDT" / "BTC" / etc
        amount.to_string(),
        description,
    )
    .await
    {
        Some(info) => info,
        None => {
            error!("❌ Failed to create CryptoBot invoice for user {}", ctx.chat_id.0);
            return Ok(());
        }
    };

    let pay_url = match invoice.get("pay_url") {
        Some(url) => url,
        None => {
            error!("❌ CryptoBot invoice response missing pay_url");
            return Ok(());
        }
    };

    let (caption, markup) = match ctx.language.as_str() {
        "ru" => (text::CREATE_INVOICE_RU, payment::cryptopay_ru(ctx.chat_id.0, pay_url)),
        _    => (text::CREATE_INVOICE_EN, payment::cryptopay_en(ctx.chat_id.0, pay_url)),
    };

    bot.edit_message_caption(ctx.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    Ok(())
}


async fn create_stars_invoice(
    bot:      &Bot,
    _query:   &CallbackQuery,
    ctx:      &CallbackContext,
    duration: &str,
) -> HandlerResult {
    let stars_amount = stars_price_for_duration(duration);
    let title        = invoice_description(duration, &ctx.language);

    bot.send_invoice(
        ctx.chat_id,
        title,
        "VPN subscription",
        "stars_payload",
        "",      // provider_token — пустой для Telegram Stars
        "XTR",   // currency
        vec![LabeledPrice {
            label:  "VPN".to_string(),
            amount: stars_amount as u32,
        }],
    )
    .await?;

    Ok(())
}

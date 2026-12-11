use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup};
use url::Url;

use super::{cb, link};
use crate::app::bot::callback::Callback;
use crate::app::bot::utils::text;
use crate::app::domain::{Asset, Lang};
use crate::app::services::payments_service::{CryptoQuote, StarsQuote};

fn nav(lang: Lang, back: Callback) -> Vec<Btn> {
    vec![
        cb(lang.pick("← Назад", "← Back"), back),
        cb(
            lang.pick("← В меню", "← Back to Menu"),
            Callback::BackToMenu,
        ),
    ]
}

pub fn payment_methods(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb("⭐ Telegram Stars", Callback::PayWithStars)],
        vec![cb(
            lang.pick("🪙 Криптовалюта", "🪙 Crypto"),
            Callback::PayWithCrypto,
        )],
        nav(lang, Callback::Account),
    ])
}

pub fn stars_plans(lang: Lang, quotes: &[StarsQuote]) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = quotes
        .iter()
        .map(|q| {
            vec![cb(
                format!(
                    "{} - {} ⭐",
                    text::plan_label(lang, q.duration_days),
                    q.stars
                ),
                Callback::StarsBuy(q.plan),
            )]
        })
        .collect();
    rows.push(nav(lang, Callback::PaymentMethods));
    InlineKeyboardMarkup::new(rows)
}

pub fn crypto_currencies(lang: Lang) -> InlineKeyboardMarkup {
    let label = |asset: Asset| match asset {
        Asset::Usdt => "USDT",
        Asset::Btc => "₿ Bitcoin",
        Asset::Ltc => "Ł Litecoin",
        Asset::Ton => "💎 Toncoin",
    };
    let mut rows: Vec<Vec<Btn>> = Asset::ALL
        .into_iter()
        .map(|asset| vec![cb(label(asset), Callback::CryptoPlans(asset))])
        .collect();
    rows.push(nav(lang, Callback::PaymentMethods));
    InlineKeyboardMarkup::new(rows)
}

/// The amount is shown but never sent back: the server computes it again.
pub fn crypto_plans(lang: Lang, asset: Asset, quotes: &[CryptoQuote]) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = quotes
        .iter()
        .map(|q| {
            vec![cb(
                format!(
                    "{} - {} {}",
                    text::plan_label(lang, q.duration_days),
                    q.amount,
                    asset
                ),
                Callback::CryptoBuy(q.plan, asset),
            )]
        })
        .collect();
    rows.push(nav(lang, Callback::PayWithCrypto));
    InlineKeyboardMarkup::new(rows)
}

pub fn invoice(lang: Lang, pay_url: Url, back: Callback) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![link(lang.pick("💸 Оплатить", "💸 Pay"), pay_url)],
        nav(lang, back),
    ])
}

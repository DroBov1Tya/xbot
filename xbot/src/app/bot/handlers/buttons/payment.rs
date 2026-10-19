use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup};
use url::Url;

use crate::app::bot::utils::text;
use crate::app::services::payments_service::CryptoQuote;

fn t<'a>(lang: &str, ru: &'a str, en: &'a str) -> &'a str {
    if lang == "ru" { ru } else { en }
}

fn nav(lang: &str, back_data: &str) -> Vec<Btn> {
    vec![
        Btn::callback(t(lang, "← Назад", "← Back"), back_data),
        Btn::callback(t(lang, "← В меню", "← Back to Menu"), "back_to_menu"),
    ]
}

pub fn payment_methods(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback("⭐ Telegram Stars", "pay_with_stars")],
        vec![Btn::callback(
            t(lang, "🪙 Криптовалюта", "🪙 Crypto"),
            "pay_with_crypto",
        )],
        nav(lang, "account_menu"),
    ])
}

/// One button per plan: (duration code, price in Stars, plan length in days).
pub fn stars_plans(lang: &str, plans: &[(&str, u32, i32)]) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = plans
        .iter()
        .map(|(duration, stars, days)| {
            vec![Btn::callback(
                format!("{} - {} ⭐", text::plan_label(lang, *days), stars),
                format!("stars_buy:{}", duration),
            )]
        })
        .collect();
    rows.push(nav(lang, "payment_methods"));
    InlineKeyboardMarkup::new(rows)
}

pub fn crypto_currencies(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback("USDT", "crypto_plans:USDT")],
        vec![Btn::callback("₿ Bitcoin", "crypto_plans:BTC")],
        vec![Btn::callback("Ł Litecoin", "crypto_plans:LTC")],
        vec![Btn::callback("💎 Gram", "crypto_plans:GRAM")],
        nav(lang, "payment_methods"),
    ])
}

/// One button per plan; the amount is shown but never sent back in the callback.
pub fn crypto_plans(lang: &str, currency: &str, quotes: &[CryptoQuote]) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = quotes
        .iter()
        .map(|q| {
            vec![Btn::callback(
                format!(
                    "{} - {} {}",
                    text::plan_label(lang, q.duration_days),
                    q.amount,
                    currency
                ),
                format!("sub_buy:{}:{}", q.duration, currency),
            )]
        })
        .collect();
    rows.push(nav(lang, "pay_with_crypto"));
    InlineKeyboardMarkup::new(rows)
}

pub fn invoice(lang: &str, pay_url: Url) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::url(t(lang, "💸 Оплатить", "💸 Pay"), pay_url)],
        nav(lang, "pay_with_crypto"),
    ])
}

pub fn invoice_stars(lang: &str, invoice_link: Url) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::url(t(lang, "💸 Оплатить", "💸 Pay"), invoice_link)],
        nav(lang, "pay_with_stars"),
    ])
}

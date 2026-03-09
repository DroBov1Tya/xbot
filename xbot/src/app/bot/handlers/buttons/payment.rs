use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup};
use url::Url;

use crate::constants;

fn t<'a>(lang: &str, ru: &'a str, en: &'a str) -> &'a str {
    if lang == "ru" { ru } else { en }
}

fn nav(lang: &str, back_data: &str) -> Vec<Btn> {
    vec![
        Btn::callback(t(lang, "🔙 Назад", "🔙 Back"), back_data),
        Btn::callback(t(lang, "🏠 Меню", "🏠 Menu"), "back_to_menu"),
    ]
}

// ─── Методы оплаты ───────────────────────────────────────────────────────────

pub fn payment_methods(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback(
            t(lang, "⭐ Telegram Stars", "⭐ Telegram Stars"),
            "pay_with_stars",
        )],
        vec![Btn::callback(
            t(lang, "₿ Крипто (CryptoBot)", "₿ Crypto (CryptoBot)"),
            "pay_with_crypto",
        )],
        nav(lang, "account_menu"),
    ])
}

// ─── Stars — выбор плана ─────────────────────────────────────────────────────

pub fn stars_plans(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback(
            format!(
                "⏳ {} — {} ⭐️",
                t(lang, "1 месяц", "1 Month"),
                constants::STARS_MONTH
            ),
            "stars_buy month",
        )],
        vec![Btn::callback(
            format!(
                "⏳ {} — {} ⭐️",
                t(lang, "3 месяца", "3 Months"),
                constants::STARS_THREE
            ),
            "stars_buy month",
        )],
        vec![Btn::callback(
            format!(
                "🕰 {} — {} ⭐️",
                t(lang, "6 месяцев", "6 Months"),
                constants::STARS_SIX
            ),
            "stars_buy six",
        )],
        vec![Btn::callback(
            format!(
                "🌍 {} — {} ⭐️",
                t(lang, "1 год", "1 Year"),
                constants::STARS_YEAR
            ),
            "stars_buy year",
        )],
        nav(lang, "payment_methods"),
    ])
}

// ─── Крипто — выбор валюты ───────────────────────────────────────────────────

pub fn crypto_currencies(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback("🅣 USDT", "crypto_plans USDT")],
        vec![Btn::callback("₿ Bitcoin", "crypto_plans BTC")],
        vec![Btn::callback("Ł Litecoin", "crypto_plans LTC")],
        vec![Btn::callback("💎 TON", "crypto_plans TON")],
        nav(lang, "payment_methods"),
    ])
}

// ─── Крипто — выбор плана ────────────────────────────────────────────────────

pub fn crypto_plans(
    lang: &str,
    currency: &str,
    one: f64,
    six: f64,
    year: f64,
) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback(
            format!(
                "⏳ {} ~${}",
                t(lang, "1 месяц", "1 Month"),
                constants::ONE_MONTH_PRICE
            ),
            format!("sub_buy month {} {}", currency, one),
        )],
        vec![Btn::callback(
            format!(
                "⏳ {} ~${}",
                t(lang, "3 месяца", "3 Months"),
                constants::THREE_MONTHS_PRICE
            ),
            format!("sub_buy month {} {}", currency, one),
        )],
        vec![Btn::callback(
            format!(
                "🕰 {} ~${}",
                t(lang, "6 месяцев", "6 Months"),
                constants::SIX_MONTH_PRICE
            ),
            format!("sub_buy six {} {}", currency, six),
        )],
        vec![Btn::callback(
            format!(
                "🌍 {} ~${}",
                t(lang, "1 год", "1 Year"),
                constants::YEAR_PRICE
            ),
            format!("sub_buy year {} {}", currency, year),
        )],
        nav(lang, "pay_with_crypto"),
    ])
}

// ─── Инвойс (ссылка на оплату) ───────────────────────────────────────────────

pub fn invoice(lang: &str, link: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::url(
            t(lang, "💸 Оплатить", "💸 Pay Now"),
            Url::parse(link).unwrap(),
        )],
        nav(lang, "pay_with_crypto"),
    ])
}

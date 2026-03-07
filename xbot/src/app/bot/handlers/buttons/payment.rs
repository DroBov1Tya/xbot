use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};
use url::Url;

use crate::constants;

pub fn pay_with_crypto(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🅣 USDT", format!("pay_with_usdt"));
    let btn2 = InlineKeyboardButton::callback("₿ Bitcoin", format!("pay_with_btc"));
    let btn3 = InlineKeyboardButton::callback("Ł Litecoin", format!("pay_with_ltc"));
    let btn4 = InlineKeyboardButton::callback("💎 TON", format!("pay_with_ton"));
    let btn5 = InlineKeyboardButton::callback("🔙 Back", format!("top_up_balance"));
    let btn6 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));
    InlineKeyboardMarkup::new(vec![
        vec![btn1],
        vec![btn2],
        vec![btn3],
        vec![btn4],
        vec![btn5, btn6],
    ])
}

pub fn pay_with_crypto_ru(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🅣 USDT", format!("pay_with_usdt"));
    let btn2 = InlineKeyboardButton::callback("₿ Bitcoin", format!("pay_with_btc"));
    let btn3 = InlineKeyboardButton::callback("Ł Litecoin", format!("pay_with_ltc"));
    let btn4 = InlineKeyboardButton::callback("💎 TON", format!("pay_with_ton"));
    let btn5 = InlineKeyboardButton::callback("🔙 Назад", format!("top_up_balance"));
    let btn6 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));
    InlineKeyboardMarkup::new(vec![
        vec![btn1],
        vec![btn2],
        vec![btn3],
        vec![btn4],
        vec![btn5, btn6],
    ])
}

pub fn top_up_balance(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        "₿ Pay with cryptobot (Standard anonymity level)",
        format!("pay_with_crypto"),
    );
    // let btn2 = InlineKeyboardButton::callback("💵 Pay with fiat currencies (Low anonymity level)", format!("pay_with_fiat"));
    let btn3 = InlineKeyboardButton::callback(
        "🔐 Pay with Monero (High anonymity level)",
        format!("pay_with_monero"),
    );
    let btn4 = InlineKeyboardButton::callback("👤 Back", format!("account_menu"));
    let btn5 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));
    InlineKeyboardMarkup::new(vec![
        vec![btn1],
        // vec![btn2],
        vec![btn3],
        vec![btn4, btn5],
    ])
}

pub fn top_up_balance_ru(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        "₿ Оплатить через криптобот (Обычный уровень анонимности)",
        format!("pay_with_crypto"),
    );
    // let btn2 = InlineKeyboardButton::callback("💵 Оплатить через фиатные валюты (Низкий уровень анонимности)", format!("pay_with_fiat"));
    let btn3 = InlineKeyboardButton::callback(
        "🔐 Оплатить через Monero (Высокий уровень анонимности)",
        format!("pay_with_monero"),
    );
    let btn4 = InlineKeyboardButton::callback("👤 Назад", format!("account_menu"));
    let btn5 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));
    InlineKeyboardMarkup::new(vec![
        vec![btn1],
        // vec![btn2],
        vec![btn3],
        vec![btn4, btn5],
    ])
}

pub fn pay_with_usdt(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ 1 Month Subscription ~${}", constants::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "USDT".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~${}", constants::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "USDT".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~${}", constants::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "USDT".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Back", format!("pay_with_crypto"));
    let btn5 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn pay_with_usdt_ru(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ Подписка на 1 месяц ~{}$", constants::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "USDT".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", constants::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "USDT".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", constants::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "USDT".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Назад", format!("pay_with_crypto"));
    let btn5 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn pay_with_btc(_tgid: i64, six_month_price: f64, year_price: f64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", constants::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "BTC".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~{}$", constants::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "BTC".to_string()),
    );
    let btn3 = InlineKeyboardButton::callback("🔙 Back", format!("pay_with_crypto"));
    let btn4 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3, btn4]])
}

pub fn pay_with_btc_ru(_tgid: i64, six_month_price: f64, year_price: f64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~{}$", constants::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "BTC".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", constants::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "BTC".to_string()),
    );
    let btn3 = InlineKeyboardButton::callback("🔙 Назад", format!("pay_with_crypto"));
    let btn4 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3, btn4]])
}

pub fn pay_with_ltc(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ 1 Month Subscription ~{}$", constants::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "LTC".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~{}$", constants::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "LTC".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~{}$", constants::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "LTC".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Back", format!("pay_with_crypto"));
    let btn5 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn pay_with_ltc_ru(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ Подписка на 1 месяц ~{}$", constants::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "LTC".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", constants::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "LTC".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", constants::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "LTC".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Назад", format!("pay_with_crypto"));
    let btn5 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn pay_with_ton(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ 1 Month Subscription ~{}$", constants::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "TON".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~{}$", constants::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "TON".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~{}$", constants::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "TON".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Back", format!("pay_with_crypto"));
    let btn5 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn pay_with_ton_ru(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ Подписка на 1 месяц ~{}$", constants::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "TON".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", constants::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "TON".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", constants::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "TON".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Назад", format!("pay_with_crypto"));
    let btn5 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}


pub fn cryptopay_en(_tgid: i64, link: &str) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::url("💸 Pay", Url::parse(link).unwrap());
    let btn2 = InlineKeyboardButton::callback("🔙 Back", format!("pay_with_crypto"));
    let btn3 = InlineKeyboardButton::callback("👤 Account", format!("account_menu"));
    let btn4 = InlineKeyboardButton::callback("🏠 Menu", format!("menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3, btn4]])
}

pub fn cryptopay_ru(_tgid: i64, link: &str) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::url("💸 Оплатить", Url::parse(link).unwrap());
    let btn2 = InlineKeyboardButton::callback("🔙 Назад", format!("pay_with_crypto"));
    let btn3 = InlineKeyboardButton::callback("👤 Аккаунт", format!("account_menu"));
    let btn4 = InlineKeyboardButton::callback("🏠 Меню", format!("menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3, btn4]])
}

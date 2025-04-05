use rand::seq::IteratorRandom;
use std::collections::HashMap;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};
use url::Url;

use crate::config::{self, CC};

pub fn admin(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🎫 Создать ваучер", format!("admin_voucher_menu"));
    let btn2 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));
    let btn3 = InlineKeyboardButton::callback("❌ Delete", format!("delete"));
    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3]])
}

pub fn admin_create_voucher(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🧖 1 Day", format!("admin_create_voucher oneday"));
    let btn2 = InlineKeyboardButton::callback("📅 1 Week", format!("admin_create_voucher week"));
    let btn3 = InlineKeyboardButton::callback("⏳ 1 Month", format!("admin_create_voucher month"));
    let btn4 = InlineKeyboardButton::callback("🕰️ 6 Months", format!("admin_create_voucher six"));
    let btn5 = InlineKeyboardButton::callback("🌍 1 Year", format!("admin_create_voucher year"));
    let btn6 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));
    InlineKeyboardMarkup::new(vec![
        vec![btn1, btn2],
        vec![btn3, btn4],
        vec![btn5],
        vec![btn6],
    ])
}

pub fn menu(__tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🏴‍☠️ Create config", format!("config_menu"));
    let btn2 = InlineKeyboardButton::callback("👤 Account", format!("account_menu"));
    let btn3 = InlineKeyboardButton::callback("📋 Learn more", format!("learn_more"));
    let btn4 = InlineKeyboardButton::callback("⚠️ Help", format!("help"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3, btn4]])
}

pub fn menu_ru(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🏴‍☠️ Создать конфиг", format!("config_menu"));
    let btn2 = InlineKeyboardButton::callback("👤 Аккаунт", format!("account_menu"));
    let btn3 = InlineKeyboardButton::callback("📋 Узнать больше", format!("learn_more"));
    let btn4 = InlineKeyboardButton::callback("⚠️ Помощь", format!("help"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3, btn4]])
}

pub fn account_menu(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("💳 Pay subscription", format!("top_up_balance"));
    let btn2 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2]])
}

pub fn account_menu_ru(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("💳 Оплатить подписку", format!("top_up_balance"));
    let btn2 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2]])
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

pub fn pay_with_usdt(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ 1 Month Subscription ~${}", config::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "USDT".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~${}", config::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "USDT".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~${}", config::YEAR_PRICE),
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
        format!("⏳ Подписка на 1 месяц ~{}$", config::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "USDT".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "USDT".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", config::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "USDT".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Назад", format!("pay_with_crypto"));
    let btn5 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn pay_with_btc(_tgid: i64, six_month_price: f64, year_price: f64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "BTC".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~{}$", config::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "BTC".to_string()),
    );
    let btn3 = InlineKeyboardButton::callback("🔙 Back", format!("pay_with_crypto"));
    let btn4 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3, btn4]])
}

pub fn pay_with_btc_ru(_tgid: i64, six_month_price: f64, year_price: f64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "BTC".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", config::YEAR_PRICE),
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
        format!("⏳ 1 Month Subscription ~{}$", config::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "LTC".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "LTC".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~{}$", config::YEAR_PRICE),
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
        format!("⏳ Подписка на 1 месяц ~{}$", config::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "LTC".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "LTC".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", config::YEAR_PRICE),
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
        format!("⏳ 1 Month Subscription ~{}$", config::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "TON".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "TON".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~{}$", config::YEAR_PRICE),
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
        format!("⏳ Подписка на 1 месяц ~{}$", config::ONE_MONTH_PRICE),
        format!(
            "one_month_subscription {} {}",
            one_month_price,
            "TON".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "six_month_subscription {} {}",
            six_month_price,
            "TON".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", config::YEAR_PRICE),
        format!("year_subscription {} {}", year_price, "TON".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Назад", format!("pay_with_crypto"));
    let btn5 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn pay_with_monero(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ 1 Month Subscription ~{}$", config::ONE_MONTH_PRICE),
        format!(
            "monero_subscription {} {}",
            one_month_price,
            "month".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ 6 Months Subscription ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "monero_subscription {} {}",
            six_month_price,
            "six".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 1 Year Subscription ~{}$", config::YEAR_PRICE),
        format!("monero_subscription {} {}", year_price, "year".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Back", format!("top_up_balance"));
    let btn5 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn pay_with_monero_ru(
    _tgid: i64,
    one_month_price: f64,
    six_month_price: f64,
    year_price: f64,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        format!("⏳ Подписка на 1 месяц ~{}$", config::ONE_MONTH_PRICE),
        format!(
            "monero_subscription {} {}",
            one_month_price,
            "month".to_string()
        ),
    );
    let btn2 = InlineKeyboardButton::callback(
        format!("🕰️ Подписка на 6 месяцев ~{}$", config::SIX_MONTH_PRICE),
        format!(
            "monero_subscription {} {}",
            six_month_price,
            "six".to_string()
        ),
    );
    let btn3 = InlineKeyboardButton::callback(
        format!("🌍 Подписка на 1 год ~{}$", config::YEAR_PRICE),
        format!("monero_subscription {} {}", year_price, "year".to_string()),
    );
    let btn4 = InlineKeyboardButton::callback("🔙 Назад", format!("top_up_balance"));
    let btn5 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3], vec![btn4, btn5]])
}

pub fn monero_refresh_en(
    _tgid: i64,
    subaddress_index: String,
    amount: String,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        "🔄 Refresh",
        format!("monero_refresh {} {}", subaddress_index, amount),
    );

    InlineKeyboardMarkup::new(vec![vec![btn1]])
}

pub fn monero_refresh_ru(
    _tgid: i64,
    subaddress_index: String,
    amount: String,
) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback(
        "🔄 Обновить",
        format!("monero_refresh {} {}", subaddress_index, amount),
    );

    InlineKeyboardMarkup::new(vec![vec![btn1]])
}

pub fn monero_processed() -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🎉 Your order has been completed!", format!(" "));
    InlineKeyboardMarkup::new(vec![vec![btn1]])
}

pub fn monero_processed_ru() -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🎉 Ваш заказ успешно завершен!", format!(" "));
    InlineKeyboardMarkup::new(vec![vec![btn1]])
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

pub fn help(_tgid: i64) -> InlineKeyboardMarkup {
    let telegraph_links = vec![
        (
            "android",
            "https://telegra.ph/VPN-Configuration-Guide-for-Android-04-01",
        ),
        (
            "ios",
            "https://telegra.ph/iOS-VPN-Configuration-Guide-04-01",
        ),
        (
            "pc",
            "https://telegra.ph/Guide-to-Setting-Up-a-VPN-on-PC-04-01",
        ),
    ];

    let btn1 = InlineKeyboardButton::url("🤖 Android", Url::parse(telegraph_links[0].1).unwrap());
    let btn2 = InlineKeyboardButton::url("🍏 iOS", Url::parse(telegraph_links[1].1).unwrap());
    let btn3 = InlineKeyboardButton::url("💻 PC", Url::parse(telegraph_links[2].1).unwrap());
    let btn4 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1, btn2, btn3], vec![btn4]])
}

pub fn help_ru(_tgid: i64) -> InlineKeyboardMarkup {
    let telegraph_links = vec![
        (
            "android",
            "https://telegra.ph/Rukovodstvo-po-nastrojke-VPN-dlya-Android-04-01",
        ),
        (
            "ios",
            "https://telegra.ph/iOS-Rukovodstvo-po-nastrojke-VPN-dlya-iOS-04-01",
        ),
        (
            "pc",
            "https://telegra.ph/Rukovodstvo-po-nastrojke-VPN-dlya-PK-04-01",
        ),
    ];

    let btn1 = InlineKeyboardButton::url("🤖 Android", Url::parse(telegraph_links[0].1).unwrap());
    let btn2 = InlineKeyboardButton::url("🍏 iOS", Url::parse(telegraph_links[1].1).unwrap());
    let btn3 = InlineKeyboardButton::url("💻 ПК", Url::parse(telegraph_links[2].1).unwrap());
    let btn4 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1, btn2, btn3], vec![btn4]])
}

pub fn delete_message(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("❌ Delete", format!("delete"));
    InlineKeyboardMarkup::new(vec![vec![btn1]])
}

pub fn delete_message_ru(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("❌ Удалить", format!("delete"));
    InlineKeyboardMarkup::new(vec![vec![btn1]])
}

pub fn choose_language(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🇬🇧 English", format!("language_en"));
    let btn2 = InlineKeyboardButton::callback("🇷🇺 Русский", format!("language_ru"));
    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2]])
}

pub fn back(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));
    InlineKeyboardMarkup::new(vec![vec![btn1]])
}

pub fn back_ru(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    InlineKeyboardMarkup::new(vec![vec![btn1]])
}

pub fn config_menu(
    _tgid: i64,
    servers: Option<HashMap<String, HashMap<String, String>>>,
) -> InlineKeyboardMarkup {
    let mut buttons: Vec<Vec<InlineKeyboardButton>> = vec![];
    let mut row: Vec<InlineKeyboardButton> = vec![];

    let menu_button = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));

    if let Some(servers) = servers {
        for (_id, server_info) in servers.clone() {
            let country_code = server_info
                .get("country")
                .expect("Cant parse servers in config_menu buttons");
            let full_country = CC
                .get(country_code)
                .map(|s| s.to_string())
                .unwrap_or("🏳️ Unknown".to_string());

            let button = InlineKeyboardButton::callback(
                full_country.clone(),
                format!(
                    "create_config {}",
                    server_info.get("hostname").unwrap_or(&"".to_string())
                ),
            );
            row.push(button);

            if row.len() % 3 == 0 {
                buttons.push(row.clone());
                row.clear();
            }
        }

        if !row.is_empty() {
            buttons.push(row);
        }

        if let Some(random_server) = servers.values().choose(&mut rand::rng()) {
            let random_hostname = random_server.get("hostname").unwrap();
            let random_button = InlineKeyboardButton::callback(
                "🎰 Random",
                format!("create_config {}", random_hostname),
            );
            buttons.push(vec![random_button]);
        }
    }

    buttons.push(vec![menu_button]);

    InlineKeyboardMarkup::new(buttons)
}

pub fn config_menu_ru(
    _tgid: i64,
    servers: Option<HashMap<String, HashMap<String, String>>>,
) -> InlineKeyboardMarkup {
    let mut buttons: Vec<Vec<InlineKeyboardButton>> = vec![];
    let mut row: Vec<InlineKeyboardButton> = vec![];

    let menu_button = InlineKeyboardButton::callback("🏠 Меню", format!("back_to_menu"));

    if let Some(servers) = servers {
        for (_id, server_info) in servers.clone() {
            let country_code = server_info
                .get("country")
                .expect("Cant parse servers in config_menu buttons");
            let full_country = CC
                .get(country_code)
                .map(|s| s.to_string())
                .unwrap_or("🏳️ Неизвестно".to_string());

            let button = InlineKeyboardButton::callback(
                full_country.clone(),
                format!(
                    "create_config {}",
                    server_info.get("hostname").unwrap_or(&"".to_string())
                ),
            );
            row.push(button);

            if row.len() % 3 == 0 {
                buttons.push(row.clone());
                row.clear();
            }
        }

        if !row.is_empty() {
            buttons.push(row);
        }

        if let Some(random_server) = servers.values().choose(&mut rand::rng()) {
            let random_hostname = random_server.get("hostname").unwrap();
            let random_button = InlineKeyboardButton::callback(
                "🎰 Случайный",
                format!("create_config {}", random_hostname),
            );
            buttons.push(vec![random_button]);
        }
    }

    buttons.push(vec![menu_button]);

    InlineKeyboardMarkup::new(buttons)
}

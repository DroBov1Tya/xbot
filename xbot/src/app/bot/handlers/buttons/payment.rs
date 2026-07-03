use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup};
use url::Url;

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

pub fn stars_plans(lang: &str, prices_stars: [i64; 6]) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback(
            format!("3 дня - {} ⭐", prices_stars[0]),
            "stars_buy:3day",
        )],
        vec![Btn::callback(
            format!("1 неделя - {} ⭐", prices_stars[1]),
            "stars_buy:week",
        )],
        vec![Btn::callback(
            format!("1 месяц - {} ⭐", prices_stars[2]),
            "stars_buy:month",
        )],
        vec![Btn::callback(
            format!("3 месяца - {} ⭐", prices_stars[3]),
            "stars_buy:three",
        )],
        vec![Btn::callback(
            format!("6 месяцев - {} ⭐", prices_stars[4]),
            "stars_buy:six",
        )],
        vec![Btn::callback(
            format!("1 год - {} ⭐", prices_stars[5]),
            "stars_buy:year",
        )],
        nav(lang, "payment_methods"),
    ])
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

pub fn crypto_plans(
    lang: &str,
    currency: &str,
    day3: f64,
    week: f64,
    one: f64,
    three: f64,
    six: f64,
    year: f64,
) -> InlineKeyboardMarkup {
    let mut rows = vec![];

    if day3 > 0.0 {
        rows.push(vec![Btn::callback(
            format!("3 дня - {} {}", day3, currency),
            format!("sub_buy:3day:{}:{}", currency, day3),
        )]);
    }
    if week > 0.0 {
        rows.push(vec![Btn::callback(
            format!("1 неделя - {} {}", week, currency),
            format!("sub_buy:week:{}:{}", currency, week),
        )]);
    }
    if one > 0.0 {
        rows.push(vec![Btn::callback(
            format!("1 месяц - {} {}", one, currency),
            format!("sub_buy:month:{}:{}", currency, one),
        )]);
    }
    if three > 0.0 {
        rows.push(vec![Btn::callback(
            format!("3 месяца - {} {}", three, currency),
            format!("sub_buy:three:{}:{}", currency, three),
        )]);
    }
    if six > 0.0 {
        rows.push(vec![Btn::callback(
            format!("6 месяцев - {} {}", six, currency),
            format!("sub_buy:six:{}:{}", currency, six),
        )]);
    }
    if year > 0.0 {
        rows.push(vec![Btn::callback(
            format!("1 год - {} {}", year, currency),
            format!("sub_buy:year:{}:{}", currency, year),
        )]);
    }

    rows.push(nav(lang, "pay_with_crypto"));
    InlineKeyboardMarkup::new(rows)
}

pub fn invoice(lang: &str, link: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::url(
            t(lang, "💸 Оплатить", "💸 Pay"),
            Url::parse(link).unwrap(),
        )],
        nav(lang, "pay_with_crypto"),
    ])
}

pub fn invoice_stars(lang: &str, invoice_link: String, _price: i64) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::url(
            t(lang, "💸 Оплатить", "💸 Pay"),
            Url::parse(&invoice_link).unwrap(),
        )],
        nav(lang, "pay_with_stars"),
    ])
}

pub fn stars_done(lang: &str, sub_link: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::url(
            t(lang, "🔗 Подключить VPN", "🔗 Connect VPN"),
            Url::parse(sub_link).unwrap(),
        )],
        nav(lang, "payment_methods"),
    ])
}

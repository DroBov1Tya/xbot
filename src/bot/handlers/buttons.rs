use teloxide::{types::{InlineKeyboardButton, InlineKeyboardMarkup}, prelude::*};

pub fn menu(tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🏴‍☠️ Create config", format!("config_menu {}", tgid));
    let btn2 = InlineKeyboardButton::callback("📋 Learn more", format!("learn_more {}", tgid));
    let btn3 = InlineKeyboardButton::callback("👤 Account", format!("account_menu {}", tgid));

    InlineKeyboardMarkup::new(vec![
        vec![btn1],
        vec![btn2],
        vec![btn3],
    ])
}

pub fn menu_ru(tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🏴‍☠️ Создать конфиг", format!("config_menu {}", tgid));
    let btn2 = InlineKeyboardButton::callback("📋 Узнать больше", format!("learn_more {}", tgid));
    let btn3 = InlineKeyboardButton::callback("👤 Аккаунт", format!("account_menu {}", tgid));

    InlineKeyboardMarkup::new(vec![
        vec![btn1],
        vec![btn2],
        vec![btn3],
    ])
}

pub fn account_menu(tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("💳 Pay subscription", format!("pay_subscription {}", tgid));
    let btn2 = InlineKeyboardButton::callback("🏠 Menu", format!("menu {}", tgid));

    InlineKeyboardMarkup::new(vec![
        vec![btn1],
        vec![btn2],
    ])
}
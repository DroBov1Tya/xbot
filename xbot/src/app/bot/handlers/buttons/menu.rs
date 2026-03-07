use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};
use url::Url;

pub fn menu(__tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🏴‍☠️ Create constants", format!("constants_menu"));
    let btn2 = InlineKeyboardButton::callback("👤 Account", format!("account_menu"));
    let btn3 = InlineKeyboardButton::callback("📋 Learn more", format!("learn_more"));
    let btn4 = InlineKeyboardButton::callback("⚠️ Help", format!("help"));

    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3, btn4]])
}

pub fn menu_ru(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🏴‍☠️ Создать конфиг", format!("constants_menu"));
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

pub fn help(_tgid: i64) -> InlineKeyboardMarkup {
    let telegraph_links = [
        (
            "android",
            "https://telegra.ph/VPN-constantsuration-Guide-for-Android-04-01",
        ),
        (
            "ios",
            "https://telegra.ph/iOS-VPN-constantsuration-Guide-04-01",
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
    let telegraph_links = [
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

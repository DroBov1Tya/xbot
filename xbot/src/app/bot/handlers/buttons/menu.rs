use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup};
use url::Url;

macro_rules! cb {
    ($label:expr, $data:expr) => {
        Btn::callback($label, $data)
    };
}

fn t<'a>(lang: &str, ru: &'a str, en: &'a str) -> &'a str {
    if lang == "ru" { ru } else { en }
}

// ─── Главное меню ─────────────────────────────────────────────────────────────

pub fn main_menu(lang: &str, trial_used: bool) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = vec![
        vec![cb!(
            t(lang, "🛡 Моя подписка", "🛡 My Subscription"),
            "account_menu"
        )],
        vec![cb!(
            t(lang, "💳 Купить подписку", "💳 Buy Subscription"),
            "payment_methods"
        )],
    ];

    if !trial_used {
        rows.push(vec![cb!(
            t(lang, "🎁 Пробный период (1 день)", "🎁 Free Trial (1 day)"),
            "trial_activate"
        )]);
    }

    rows.push(vec![
        cb!(t(lang, "📖 Гайды", "📖 Setup Guide"), "help_menu"),
    ]);

    InlineKeyboardMarkup::new(rows)
}

// ─── Аккаунт ─────────────────────────────────────────────────────────────────

pub fn account_menu(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb!(
            t(lang, "🔗 Ссылка на подписку", "🔗 Subscription Link"),
            "get_sub_link"
        )],
        vec![cb!(t(lang, "♻️ Продлить", "♻️ Renew"), "payment_methods")],
        vec![cb!(t(lang, "🏠 Меню", "🏠 Menu"), "back_to_menu")],
    ])
}

// ─── Гайды ───────────────────────────────────────────────────────────────────

pub fn help_menu(lang: &str) -> InlineKeyboardMarkup {
    let (android, ios, pc) = if lang == "ru" {
        (
            "https://telegra.ph/Rukovodstvo-po-nastrojke-VPN-dlya-Android-04-01",
            "https://telegra.ph/iOS-Rukovodstvo-po-nastrojke-VPN-dlya-iOS-04-01",
            "https://telegra.ph/Rukovodstvo-po-nastrojke-VPN-dlya-PK-04-01",
        )
    } else {
        (
            "https://telegra.ph/VPN-constantsuration-Guide-for-Android-04-01",
            "https://telegra.ph/iOS-VPN-constantsuration-Guide-04-01",
            "https://telegra.ph/Guide-to-Setting-Up-a-VPN-on-PC-04-01",
        )
    };

    InlineKeyboardMarkup::new(vec![
        vec![
            Btn::url("🤖 Android", Url::parse(android).unwrap()),
            Btn::url("🍏 iOS", Url::parse(ios).unwrap()),
            Btn::url("💻 PC", Url::parse(pc).unwrap()),
        ],
        vec![cb!(t(lang, "🏠 Меню", "🏠 Menu"), "back_to_menu")],
    ])
}

// ─── Вспомогательные ─────────────────────────────────────────────────────────

pub fn back(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(
        t(lang, "🏠 Меню", "🏠 Menu"),
        "back_to_menu"
    )]])
}

pub fn choose_language() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb!("🇬🇧 English", "language_en")],
        vec![cb!("🇷🇺 Русский", "language_ru")],
    ])
}

pub fn delete(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(
        t(lang, "❌ Удалить", "❌ Delete"),
        "delete"
    )]])
}

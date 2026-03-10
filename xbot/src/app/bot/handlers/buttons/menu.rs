use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup, SwitchInlineQueryChosenChat, InlineKeyboardButtonKind};
use url::Url;

macro_rules! cb {
    ($label:expr, $data:expr) => {
        Btn::callback($label, $data)
    };
}

fn t<'a>(lang: &str, ru: &'a str, en: &'a str) -> &'a str {
    if lang == "ru" { ru } else { en }
}

pub fn main_menu(lang: &str, trial_used: bool) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = vec![
        vec![cb!(
            t(lang, "👤 Личный кабинет", "👤 My Account"),
            "account_menu"
        )],
        vec![cb!(
            t(lang, "💳 Купить подписку", "💳 Buy Subscription"),
            "payment_methods"
        )],
    ];

    if !trial_used {
        rows.push(vec![cb!(
            t(lang, "🎁 Пробный период — 1 день", "🎁 Free Trial — 1 day"),
            "trial_activate"
        )]);
    }

    rows.push(vec![cb!(
        t(lang, "🤝 Реферальная программа", "🤝 Referral Program"),
        "referral_menu"
    )]);
    rows.push(vec![cb!(
        t(lang, "📖 Инструкция", "📖 Setup Guide"),
        "help_menu"
    )]);

    InlineKeyboardMarkup::new(rows)
}

pub fn account_menu(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb!(
            t(lang, "🔗 Ссылка для подключения", "🔗 Connection Link"),
            "get_sub_link"
        )],
        vec![cb!(
            t(lang, "💳 Продлить подписку", "💳 Renew Subscription"),
            "payment_methods"
        )],
        vec![cb!(t(lang, "← Меню", "← Menu"), "back_to_menu")],
    ])
}

pub fn referral_menu(lang: &str, tg_id: i64, bot_username: &str) -> InlineKeyboardMarkup {
    let referral_link = format!("https://t.me/{}?start=ref_{}", bot_username, tg_id);

    InlineKeyboardMarkup::new(vec![
        vec![Btn {
            text: t(lang, "📤 Поделиться ссылкой", "📤 Share Link").to_string(),
            kind: InlineKeyboardButtonKind::SwitchInlineQueryChosenChat(
                SwitchInlineQueryChosenChat {
                    query: Some(referral_link),
                    allow_user_chats: true,
                    allow_bot_chats: false,
                    allow_group_chats: true,
                    allow_channel_chats: false,
                },
            ),
        }],
        vec![cb!(t(lang, "← Меню", "← Menu"), "back_to_menu")],
    ])
}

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
            Btn::url("Android", Url::parse(android).unwrap()),
            Btn::url("iOS", Url::parse(ios).unwrap()),
            Btn::url("PC / Mac", Url::parse(pc).unwrap()),
        ],
        vec![cb!(t(lang, "← Меню", "← Menu"), "back_to_menu")],
    ])
}

pub fn back(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(t(lang, "← Меню", "← Menu"), "back_to_menu")]])
}

pub fn choose_language() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb!("🇬🇧 English", "language_en")],
        vec![cb!("🇷🇺 Русский", "language_ru")],
    ])
}

pub fn delete(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(t(lang, "✕ Закрыть", "✕ Close"), "delete")]])
}

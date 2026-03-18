use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup, SwitchInlineQueryChosenChat, InlineKeyboardButtonKind};

macro_rules! cb {
    ($label:expr, $data:expr) => {
        Btn::callback($label, $data)
    };
}

fn t<'a>(lang: &str, ru: &'a str, en: &'a str) -> &'a str {
    if lang == "ru" { ru } else { en }
}

pub fn main_menu(lang: &str, trial_used: bool, is_owner: bool) -> InlineKeyboardMarkup {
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
            t(lang, "🎁 Пробный период - 1 день", "🎁 Free Trial - 1 day"),
            "trial_activate"
        )]);
    }

    if is_owner {
        rows.push(vec![cb!(
            t(lang, "⚙️ Управление моим ботом", "⚙️ Manage my Bot"),
            "manage_my_bot"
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
    // let webapp_url = crate::config::cfg().webapp_url.clone();
    
    InlineKeyboardMarkup::new(vec![
        // vec![Btn::web_app(
        //     t(lang, "🌐 Открыть приложение", "🌐 Open Web App").to_string(),
        //     WebAppInfo { url: Url::parse(&webapp_url).unwrap_or_else(|_| Url::parse("https://example.com").unwrap()) }
        // )],
        vec![cb!(
            t(lang, "🔗 Ссылка для подключения", "🔗 Connection Link"),
            "get_sub_link"
        )],
        vec![cb!(
            t(lang, "💳 Продлить подписку", "💳 Renew Subscription"),
            "payment_methods"
        )],
        vec![cb!(
            t(lang, "🤖 Создать своего бота", "🤖 Create your own Bot"),
            "create_bot_info"
        )],
        vec![cb!(t(lang, "← Меню", "← Menu"), "back_to_menu")],
    ])
}

pub fn create_bot_menu(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn {
            text: t(lang, "➕ Создать бота", "➕ Create Bot").to_string(),
            kind: InlineKeyboardButtonKind::SwitchInlineQueryCurrentChat("/createbot".to_string()), 
        }],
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
        vec![cb!(
            t(lang, "💸 Вывести средства (CryptoBot)", "💸 Withdraw Funds (CryptoBot)"),
            "withdraw_funds"
        )],
        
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

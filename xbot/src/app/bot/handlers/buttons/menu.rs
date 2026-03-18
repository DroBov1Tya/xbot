use teloxide::types::{
    InlineKeyboardButton as Btn, InlineKeyboardButtonKind, InlineKeyboardMarkup,
    SwitchInlineQueryChosenChat,
};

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
            t(lang, "🛂 Личное дело (Кабинет)", "👤 My Account"),
            "account_menu"
        )],
        vec![cb!(
            t(
                lang,
                "🧾 Уплатить госпошлину (Купить VPN)",
                "💳 Buy Subscription"
            ),
            "payment_methods"
        )],
    ];

    if !trial_used {
        rows.push(vec![cb!(
            t(
                lang,
                "🎫 Льготный талон на 1 сутки",
                "🎁 Free Trial - 1 day"
            ),
            "trial_activate"
        )]);
    }

    if is_owner {
        rows.push(vec![cb!(
            t(lang, "💼 Кабинет начальника узла", "⚙️ Manage my Bot"),
            "manage_my_bot"
        )]);
    }

    rows.push(vec![cb!(
        t(
            lang,
            "🤝 Программа вербовки (Рефералка)",
            "🤝 Referral Program"
        ),
        "referral_menu"
    )]);

    rows.push(vec![cb!(
        t(lang, "📜 ГОСТ по прокладке линии", "📖 Setup Guide"),
        "help_menu"
    )]);

    InlineKeyboardMarkup::new(rows)
}

pub fn account_menu(lang: &str, allow_multibot: bool) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = vec![
        vec![cb!(
            t(lang, "🔗 Ссылка на VPN-кабель", "🔗 Connection Link"),
            "get_sub_link"
        )],
        vec![cb!(
            t(
                lang,
                "💳 Внести новую пошлину (Продлить)",
                "💳 Renew Subscription"
            ),
            "payment_methods"
        )],
    ];

    if allow_multibot {
        rows.push(vec![cb!(
            t(
                lang,
                "🏢 Зарегистрировать филиал (Свой бот)",
                "🤖 Create your own Bot"
            ),
            "create_bot_info"
        )]);
    }

    rows.push(vec![cb!(
        t(lang, "← В Реестр (Меню)", "← Menu"),
        "back_to_menu"
    )]);

    InlineKeyboardMarkup::new(rows)
}

pub fn create_bot_menu(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(
        t(lang, "← В Реестр (Меню)", "← Menu"),
        "back_to_menu"
    )]])
}

pub fn referral_menu(lang: &str, tg_id: i64, bot_username: &str) -> InlineKeyboardMarkup {
    let referral_link = format!("https://t.me/{}?start=ref_{}", bot_username, tg_id);

    InlineKeyboardMarkup::new(vec![
        vec![Btn {
            text: t(lang, "📤 Разослать агитацию", "📤 Share Link").to_string(),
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
            t(
                lang,
                "💸 Получить выплату из казны (CryptoBot)",
                "💸 Withdraw Funds (CryptoBot)"
            ),
            "withdraw_funds"
        )],
        vec![cb!(t(lang, "← В Реестр (Меню)", "← Menu"), "back_to_menu")],
    ])
}

// ____Bot Management ___________________________________________________________

pub fn bot_management_menu(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb!(
            t(lang, "📊 Статистика филиала", "📊 Statistics"),
            "manage_bot_stats"
        )],
        vec![cb!(
            t(lang, "🏷 Размер госпошлин", "🏷 Manage Prices"),
            "manage_bot_prices"
        )],
        vec![cb!(
            t(
                lang,
                "🌐 Филиальная сеть (вкл/выкл)",
                "🌐 Branch network (on/off)"
            ),
            "toggle_multi_bot"
        )],
        // vec![
        //     cb!(
        //         t(lang, "🖼 Утвердить герб (Лого)", "🖼 Change Logo"),
        //         "manage_bot_logo"
        //     ),
        //     cb!(
        //         t(lang, "📝 Директива /start", "📝 Start Text"),
        //         "manage_bot_text"
        //     ),
        // ],
        vec![cb!(
            t(lang, "📢 Радиовещание (Рассылка)", "📢 Broadcast"),
            "manage_bot_broadcast"
        )],
        vec![cb!(
            t(lang, "← В Реестр (Меню)", "← Main Menu"),
            "back_to_menu"
        )],
    ])
}

pub fn bot_plans_keyboard(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            cb!(t(lang, "1 месяц", "1 month"), "edit_tariff:1"),
            cb!(t(lang, "3 месяца", "3 months"), "edit_tariff:2"),
        ],
        vec![
            cb!(t(lang, "6 месяцев", "6 months"), "edit_tariff:3"),
            cb!(t(lang, "1 год", "1 year"), "edit_tariff:4"),
        ],
        vec![cb!(t(lang, "← Назад", "← Back"), "manage_my_bot")],
    ])
}

pub fn edit_price_keyboard(lang: &str, plan_id: i32) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            cb!("- $1.0", format!("adj_p:{}:-1.0", plan_id)),
            cb!("- $0.50", format!("adj_p:{}:-0.50", plan_id)),
            cb!("- $0.10", format!("adj_p:{}:-0.10", plan_id)),
            cb!("- $0.01", format!("adj_p:{}:-0.01", plan_id)),
        ],
        vec![
            cb!("+ $0.01", format!("adj_p:{}:0.01", plan_id)),
            cb!("+ $0.10", format!("adj_p:{}:0.10", plan_id)),
            cb!("+ $0.50", format!("adj_p:{}:0.50", plan_id)),
            cb!("+ $1.0", format!("adj_p:{}:1.0", plan_id)),
        ],
        vec![cb!(
            t(lang, "← Назад к тарифам", "← Back to plans"),
            "manage_bot_prices"
        )],
    ])
}

pub fn back(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(
        t(lang, "← В Реестр (Меню)", "← Menu"),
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
        t(lang, "✕ Уничтожить документ", "✕ Close"),
        "delete"
    )]])
}

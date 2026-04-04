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

// ======================== Главное меню ========================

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
            t(lang, "🎁 Пробный период — 3 дня", "🎁 Free Trial — 3 days"),
            "trial_activate"
        )]);
    }

    if is_owner {
        rows.push(vec![cb!(
            t(lang, "⚙️ Управление ботом", "⚙️ Manage my Bot"),
            "manage_my_bot"
        )]);
    }

    rows.push(vec![cb!(
        t(lang, "🤝 Реферальная программа", "🤝 Referral Program"),
        "referral_menu"
    )]);

    rows.push(vec![cb!(
        t(lang, "📖 Инструкция по подключению", "📖 Setup Guide"),
        "help_menu"
    )]);

    InlineKeyboardMarkup::new(rows)
}

// ======================== Меню аккаунта ========================

pub fn account_menu(lang: &str) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = vec![
        vec![cb!(
            t(lang, "🔗 Получить ссылку подключения", "🔗 Connection Link"),
            "get_sub_link"
        )],
        vec![cb!(
            t(lang, "💳 Продлить подписку", "💳 Renew Subscription"),
            "payment_methods"
        )],
    ];

    rows.push(vec![cb!(
        t(lang, "← В главное меню", "← Main Menu"),
        "back_to_menu"
    )]);

    InlineKeyboardMarkup::new(rows)
}

// ======================== Создание бота ========================

pub fn create_bot_menu(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(
        t(lang, "← В главное меню", "← Main Menu"),
        "back_to_menu"
    )]])
}

// ======================== Реферальное меню ========================

pub fn referral_menu(lang: &str, tg_id: i64, bot_username: &str, allow_multibot: bool) -> InlineKeyboardMarkup {
    let referral_link = format!("https://t.me/{}?start=ref_{}", bot_username, tg_id);

    let mut rows =  vec![
        vec![Btn {
            text: t(lang, "📤 Поделиться ссылкой", "📤 Share Referral Link").to_string(),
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
        
    ];
    
    if allow_multibot {
        rows.push(vec![cb!(
            t(lang, "🤖 Создать свой бот", "🤖 Create your own Bot"),
            "create_bot_info"
        )]);
    }
    
    rows.push(vec![cb!(
        t(lang, "← В главное меню", "← Main Menu"),
        "back_to_menu"
    )]);
    
    InlineKeyboardMarkup::new(rows)
}

// ======================== Управление ботом ========================

pub fn bot_management_menu(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb!(
            t(lang, "📊 Статистика", "📊 Statistics"),
            "manage_bot_stats"
        )],
        vec![cb!(
            t(lang, "🏷 Настроить цены", "🏷 Manage Prices"),
            "manage_bot_prices"
        )],
        vec![cb!(
            t(lang, "🌐 Сеть филиалов (вкл/выкл)", "🌐 Branch Network (on/off)"),
            "toggle_multi_bot"
        )],
        vec![
            cb!(
                t(lang, "🖼 Изменить логотип", "🖼 Change Logo"),
                "manage_bot_logo"
            ),
            cb!(
                t(lang, "📝 Текст приветствия (/start)", "📝 Start Text"),
                "manage_bot_text"
            ),
        ],
        vec![cb!(
            t(lang, "📢 Рассылка пользователям", "📢 Broadcast"),
            "manage_bot_broadcast"
        )],
        vec![cb!(
            t(lang, "← В главное меню", "← Main Menu"),
            "back_to_menu"
        )],
    ])
}

// ======================== Тарифы ========================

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
        vec![cb!(
            t(lang, "← Назад", "← Back"),
            "manage_my_bot"
        )],
    ])
}

pub fn edit_price_keyboard(lang: &str, plan_id: i32) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            cb!("− $1.00", format!("adj_p:{}:-1.0", plan_id)),
            cb!("− $0.50", format!("adj_p:{}:-0.50", plan_id)),
            cb!("− $0.10", format!("adj_p:{}:-0.10", plan_id)),
            cb!("− $0.01", format!("adj_p:{}:-0.01", plan_id)),
        ],
        vec![
            cb!("+ $0.01", format!("adj_p:{}:0.01", plan_id)),
            cb!("+ $0.10", format!("adj_p:{}:0.10", plan_id)),
            cb!("+ $0.50", format!("adj_p:{}:0.50", plan_id)),
            cb!("+ $1.00", format!("adj_p:{}:1.0", plan_id)),
        ],
        vec![cb!(
            t(lang, "← Назад к тарифам", "← Back to plans"),
            "manage_bot_prices"
        )],
    ])
}

// ======================== Вспомогательные клавиатуры ========================

pub fn back(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(
        t(lang, "← В главное меню", "← Main Menu"),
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
        t(lang, "✕ Закрыть", "✕ Close"),
        "delete"
    )]])
}
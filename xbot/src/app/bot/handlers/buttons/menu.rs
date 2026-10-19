use teloxide::types::{
    InlineKeyboardButton as Btn, InlineKeyboardButtonKind, InlineKeyboardMarkup,
    SwitchInlineQueryChosenChat,
};

fn url(s: &str) -> reqwest::Url {
    reqwest::Url::parse(s).expect("Invalid URL")
}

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
            t(lang, "👤 Мой аккаунт", "👤 My Account"),
            "account_menu"
        )],
        vec![cb!(
            t(lang, "💳 Оплатить VPN", "💳 Buy VPN"),
            "payment_methods"
        )],
    ];

    if !trial_used {
        rows.push(vec![cb!(
            t(lang, "🎁 Бесплатно на 3 дня", "🎁 3 Days Free Trial"),
            "trial_activate"
        )]);
    }

    if is_owner {
        rows.push(vec![cb!(
            t(lang, "⚙️ Настройки бота", "⚙️ Bot Settings"),
            "manage_my_bot"
        )]);
    }

    rows.push(vec![cb!(
        t(lang, "🤝 Пригласить друга", "🤝 Invite Friends"),
        "referral_menu"
    )]);

    rows.push(vec![cb!(t(lang, "📖 Помощь?", "📖 Help?"), "help_menu")]);

    InlineKeyboardMarkup::new(rows)
}

// ======================== Меню аккаунта ========================

pub fn account_menu(lang: &str) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = vec![
        vec![cb!(
            t(lang, "🔗 Ссылка для подключения", "🔗 Connection Link"),
            "get_sub_link"
        )],
        vec![cb!(
            t(lang, "💳 Продлить подписку", "💳 Renew Subscription"),
            "payment_methods"
        )],
    ];

    rows.push(vec![cb!(
        t(lang, "← В меню", "← Back to Menu"),
        "back_to_menu"
    )]);

    InlineKeyboardMarkup::new(rows)
}

// ======================== Создание бота ========================

pub fn create_bot_menu(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(
        t(lang, "← В меню", "← Back to Menu"),
        "back_to_menu"
    )]])
}

// ======================== Реферальное меню ========================

pub fn referral_menu(
    lang: &str,
    tg_id: i64,
    bot_username: &str,
    allow_multibot: bool,
) -> InlineKeyboardMarkup {
    let referral_link = format!("https://t.me/{}?start=ref_{}", bot_username, tg_id);

    let mut rows = vec![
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
            t(lang, "💸 Вывести деньги", "💸 Withdraw Money"),
            "withdraw_funds"
        )],
    ];

    if allow_multibot {
        rows.push(vec![cb!(
            t(lang, "🤖 Создать своего бота", "🤖 Create Your Bot"),
            "create_bot_info"
        )]);
    }

    rows.push(vec![cb!(
        t(lang, "← В меню", "← Back to Menu"),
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
            t(lang, "🏷 Изменить цены", "🏷 Change Prices"),
            "manage_bot_prices"
        )],
        vec![cb!(
            t(lang, "🌐 Копии бота (вкл/выкл)", "🌐 Bot Clones (on/off)"),
            "toggle_multi_bot"
        )],
        vec![
            cb!(
                t(lang, "🖼 Изменить картинку", "🖼 Change Image"),
                "manage_bot_logo"
            ),
            cb!(
                t(lang, "📝 Текст приветствия", "📝 Welcome Message"),
                "manage_bot_text"
            ),
        ],
        vec![cb!(
            t(lang, "📢 Написать всем", "📢 Message to All"),
            "manage_bot_broadcast"
        )],
        vec![cb!(t(lang, "← В меню", "← Back to Menu"), "back_to_menu")],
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
        vec![cb!(t(lang, "← Назад", "← Back"), "manage_my_bot")],
    ])
}

/// Price steps offered to bot owners: (callback value, delta in USD).
/// The callback handler accepts only these values.
pub const PRICE_STEPS: [(&str, f64); 8] = [
    ("-1.0", -1.0),
    ("-0.50", -0.50),
    ("-0.10", -0.10),
    ("-0.01", -0.01),
    ("0.01", 0.01),
    ("0.10", 0.10),
    ("0.50", 0.50),
    ("1.0", 1.0),
];

pub fn edit_price_keyboard(lang: &str, plan_id: i32) -> InlineKeyboardMarkup {
    let step = |(data, delta): (&str, f64)| {
        let sign = if delta < 0.0 { "−" } else { "+" };
        cb!(
            format!("{} ${:.2}", sign, delta.abs()),
            format!("adj_p:{}:{}", plan_id, data)
        )
    };

    InlineKeyboardMarkup::new(vec![
        PRICE_STEPS[..4].iter().copied().map(step).collect(),
        PRICE_STEPS[4..].iter().copied().map(step).collect(),
        vec![cb!(t(lang, "← Назад", "← Back"), "manage_bot_prices")],
    ])
}

// ======================== Справка по платформам ========================

pub fn help_platforms(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb!("🪟 Windows", "help_windows"), cb!("🍏 Mac", "help_mac")],
        vec![cb!("📱 iOS", "help_ios"), cb!("🤖 Android", "help_android")],
        vec![Btn {
            text: t(lang, "⬇️ Скачать Happ", "⬇️ Download Happ").to_string(),
            kind: InlineKeyboardButtonKind::Url(url("https://github.com/Happ-proxy")),
        }],
        vec![Btn {
            text: t(lang, "🙋 Поддержка", "🙋 Support").to_string(),
            kind: InlineKeyboardButtonKind::Url(url("https://t.me/talon_admin")),
        }],
        vec![Btn {
            text: t(lang, "📜 Условия использования", "📜 Terms of Service").to_string(),
            kind: InlineKeyboardButtonKind::Url(url(
                "https://telegra.ph/Usloviya-ispolzovaniya-07-03-2",
            )),
        }],
        vec![cb!(t(lang, "← В меню", "← Back to Menu"), "back_to_menu")],
    ])
}

pub fn tos_accept(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn {
            text: t(
                lang,
                "📄 Ознакомиться с условиями",
                "📄 Read Terms of Service",
            )
            .to_string(),
            kind: InlineKeyboardButtonKind::Url(url(
                "https://telegra.ph/Usloviya-ispolzovaniya-07-03-2",
            )),
        }],
        vec![cb!(t(lang, "✅ Принимаю", "✅ I Agree"), "accept_tos")],
    ])
}

pub fn help_platform_footer(lang: &str, download_url: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn {
            text: t(lang, "⬇️ Скачать Happ", "⬇️ Download Happ").to_string(),
            kind: InlineKeyboardButtonKind::Url(url(download_url)),
        }],
        vec![cb!(
            t(lang, "← К выбору устройств", "← Back to Devices"),
            "help_menu"
        )],
    ])
}

// ======================== Вспомогательные клавиатуры ========================

pub fn back(lang: &str) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![vec![cb!(
        t(lang, "← В меню", "← Back to Menu"),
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
    InlineKeyboardMarkup::new(vec![vec![cb!(t(lang, "✕ Закрыть", "✕ Close"), "delete")]])
}

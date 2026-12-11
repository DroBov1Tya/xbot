use teloxide::types::{
    InlineKeyboardButton as Btn, InlineKeyboardButtonKind, InlineKeyboardMarkup,
    SwitchInlineQueryChosenChat, WebAppInfo,
};
use url::Url;

use super::{cb, link};
use crate::app::bot::callback::{Callback, PRICE_STEPS_CENTS};
use crate::app::bot::utils::text;
use crate::app::database::plans::PlanWithBotPrice;
use crate::app::domain::{Lang, Platform};

fn to_menu(lang: Lang) -> Vec<Btn> {
    vec![cb(
        lang.pick("← В меню", "← Back to Menu"),
        Callback::BackToMenu,
    )]
}

// ======================== Главное меню ========================

pub fn main_menu(
    lang: Lang,
    trial_used: bool,
    is_owner: bool,
    trial_days: i64,
    webapp: Option<Url>,
) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = Vec::new();
    if let Some(url) = webapp {
        rows.push(vec![Btn::web_app(
            lang.pick("📱 Открыть приложение", "📱 Open the app"),
            WebAppInfo { url },
        )]);
    }
    rows.extend([
        vec![cb(
            lang.pick("👤 Мой аккаунт", "👤 My Account"),
            Callback::Account,
        )],
        vec![cb(
            lang.pick("💳 Оплатить VPN", "💳 Buy VPN"),
            Callback::PaymentMethods,
        )],
    ]);

    if !trial_used {
        rows.push(vec![cb(
            lang.pick(
                format!("🎁 Бесплатно на {} дн.", trial_days),
                format!("🎁 {}-Day Free Trial", trial_days),
            ),
            Callback::Trial,
        )]);
    }

    if is_owner {
        rows.push(vec![cb(
            lang.pick("⚙️ Настройки бота", "⚙️ Bot Settings"),
            Callback::ManageBot,
        )]);
    }

    rows.push(vec![cb(
        lang.pick("🤝 Пригласить друга", "🤝 Invite Friends"),
        Callback::Referrals,
    )]);
    rows.push(vec![cb(
        lang.pick("📖 Помощь?", "📖 Help?"),
        Callback::Help,
    )]);

    InlineKeyboardMarkup::new(rows)
}

// ======================== Меню аккаунта ========================

pub fn account_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            lang.pick("🔗 Ссылка для подключения", "🔗 Connection Link"),
            Callback::SubLink,
        )],
        vec![cb(
            lang.pick("💳 Продлить подписку", "💳 Renew Subscription"),
            Callback::PaymentMethods,
        )],
        to_menu(lang),
    ])
}

// ======================== Создание бота ========================

pub fn create_bot_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![to_menu(lang)])
}

// ======================== Реферальное меню ========================

pub fn referral_menu(
    lang: Lang,
    referral_link: &str,
    allow_multibot: bool,
) -> InlineKeyboardMarkup {
    let mut rows = vec![
        vec![Btn {
            text: lang
                .pick("📤 Поделиться ссылкой", "📤 Share Link")
                .to_string(),
            kind: InlineKeyboardButtonKind::SwitchInlineQueryChosenChat(
                SwitchInlineQueryChosenChat {
                    query: Some(referral_link.to_string()),
                    allow_user_chats: true,
                    allow_bot_chats: false,
                    allow_group_chats: true,
                    allow_channel_chats: false,
                },
            ),
        }],
        vec![cb(
            lang.pick("💸 Вывести деньги", "💸 Withdraw Money"),
            Callback::WithdrawFunds,
        )],
    ];

    if allow_multibot {
        rows.push(vec![cb(
            lang.pick("🤖 Создать своего бота", "🤖 Create Your Bot"),
            Callback::CreateBotInfo,
        )]);
    }

    rows.push(to_menu(lang));
    InlineKeyboardMarkup::new(rows)
}

// ======================== Управление ботом ========================

pub fn bot_management_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            lang.pick("📊 Статистика", "📊 Statistics"),
            Callback::ManageStats,
        )],
        vec![cb(
            lang.pick("🏷 Изменить цены", "🏷 Change Prices"),
            Callback::ManagePrices,
        )],
        vec![cb(
            lang.pick("🌐 Копии бота (вкл/выкл)", "🌐 Bot Clones (on/off)"),
            Callback::ToggleMultiBot,
        )],
        vec![
            cb(
                lang.pick("🖼 Изменить картинку", "🖼 Change Image"),
                Callback::ManageLogo,
            ),
            cb(
                lang.pick("📝 Текст приветствия", "📝 Welcome Message"),
                Callback::ManageText,
            ),
        ],
        vec![cb(
            lang.pick("📢 Написать всем", "📢 Message to All"),
            Callback::ManageBroadcast,
        )],
        to_menu(lang),
    ])
}

// ======================== Тарифы ========================

pub fn bot_plans_keyboard(lang: Lang, plans: &[PlanWithBotPrice]) -> InlineKeyboardMarkup {
    let mut rows: Vec<Vec<Btn>> = plans
        .chunks(2)
        .map(|pair| {
            pair.iter()
                .map(|p| {
                    cb(
                        text::plan_label(lang, p.duration_days),
                        Callback::EditTariff(p.id),
                    )
                })
                .collect()
        })
        .collect();
    rows.push(vec![cb(
        lang.pick("← Назад", "← Back"),
        Callback::ManageBot,
    )]);
    InlineKeyboardMarkup::new(rows)
}

pub fn edit_price_keyboard(lang: Lang, plan_id: i32) -> InlineKeyboardMarkup {
    let step = |cents: i64| {
        let sign = if cents < 0 { "−" } else { "+" };
        let abs = cents.abs();
        cb(
            format!("{} ${}.{:02}", sign, abs / 100, abs % 100),
            Callback::AdjustPrice { plan_id, cents },
        )
    };

    InlineKeyboardMarkup::new(vec![
        PRICE_STEPS_CENTS[..4].iter().copied().map(step).collect(),
        PRICE_STEPS_CENTS[4..].iter().copied().map(step).collect(),
        vec![cb(lang.pick("← Назад", "← Back"), Callback::ManagePrices)],
    ])
}

// ======================== Справка по платформам ========================

fn static_url(raw: &str) -> Url {
    Url::parse(raw).expect("static URL is valid")
}

pub fn help_platforms(lang: Lang, support_url: Url, tos_url: Url) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            cb("🪟 Windows", Callback::HelpPlatform(Platform::Windows)),
            cb("🍏 Mac", Callback::HelpPlatform(Platform::Mac)),
        ],
        vec![
            cb("📱 iOS", Callback::HelpPlatform(Platform::Ios)),
            cb("🤖 Android", Callback::HelpPlatform(Platform::Android)),
        ],
        vec![link(
            lang.pick("⬇️ Скачать Happ", "⬇️ Download Happ"),
            static_url(Platform::Windows.download_url()),
        )],
        vec![link(lang.pick("🙋 Поддержка", "🙋 Support"), support_url)],
        vec![link(
            lang.pick("📜 Условия использования", "📜 Terms of Service"),
            tos_url,
        )],
        to_menu(lang),
    ])
}

pub fn tos_accept(lang: Lang, tos_url: Url) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![link(
            lang.pick("📄 Ознакомиться с условиями", "📄 Read Terms of Service"),
            tos_url,
        )],
        vec![cb(
            lang.pick("✅ Принимаю", "✅ I Agree"),
            Callback::AcceptTos,
        )],
    ])
}

pub fn help_platform_footer(lang: Lang, platform: Platform) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![link(
            lang.pick("⬇️ Скачать Happ", "⬇️ Download Happ"),
            static_url(platform.download_url()),
        )],
        vec![cb(
            lang.pick("← К выбору устройств", "← Back to Devices"),
            Callback::Help,
        )],
    ])
}

// ======================== Вспомогательные клавиатуры ========================

pub fn back(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![to_menu(lang)])
}

pub fn choose_language() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb("🇬🇧 English", Callback::Language(Lang::En))],
        vec![cb("🇷🇺 Русский", Callback::Language(Lang::Ru))],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_download_urls_are_valid() {
        for platform in Platform::ALL {
            assert!(Url::parse(platform.download_url()).is_ok());
        }
    }
}

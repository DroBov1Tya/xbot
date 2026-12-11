use crate::app::database::bot::BotOwnerStats;
use crate::app::domain::{Asset, Lang};
use chrono::{DateTime, Utc};
use rust_decimal::prelude::ToPrimitive;

/// Escapes text for Telegram HTML parse mode.
pub fn escape(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn t(lang: Lang, ru: &str, en: &str) -> String {
    lang.pick(ru, en).to_string()
}

pub fn language() -> String {
    "🇷🇺 Пожалуйста, выберите язык интерфейса.\n\n\
     🇬🇧 Please choose your interface language."
        .to_string()
}

pub fn menu(lang: Lang, bot_name: &str) -> String {
    let name = escape(bot_name.strip_suffix("_bot").unwrap_or(bot_name));
    match lang {
        Lang::Ru => format!(
            r#"<b>{}</b>

🌍 Без границ. Без компромиссов.

Свободный доступ к любым сайтам и сервисам.
⚡ Быстро. 🔒 Надёжно. 📱 На всех устройствах.

Выберите действие в меню ниже:"#,
            name
        ),
        Lang::En => format!(
            r#"<b>{}</b>

🌍 No limits. No compromises.

Free and open access to any website and service.
⚡ Fast. 🔒 Secure. 📱 All your devices.

Choose an action from the menu below:"#,
            name
        ),
    }
}

pub fn tos(lang: Lang) -> String {
    t(
        lang,
        "📜 <b>Условия использования</b>\n\n\
         Использование сервиса означает полное согласие с условиями.\n\
         Без принятия условий использование сервиса запрещено.",
        "📜 <b>Terms of Service</b>\n\n\
         By using this service you agree to the Terms of Service.\n\
         Without accepting the terms, use of the service is prohibited.",
    )
}

pub fn welcome(lang: Lang, trial_days: i64) -> String {
    match lang {
        Lang::Ru => format!(
            r#"👋 <b>Добро пожаловать!</b>

Теперь у вас есть доступ к свободному интернету.

🚀 <b>Что дальше?</b>
1️⃣ Попробуйте <b>бесплатный триал</b> на {trial_days} дн.
2️⃣ Или сразу выберите <b>тариф</b> и оплатите
3️⃣ Если нужна помощь — загляните в <b>«Как подключиться?»</b>

Начнём? 👇"#
        ),
        Lang::En => format!(
            r#"👋 <b>Welcome!</b>

You now have access to an open internet.

🚀 <b>What's next?</b>
1️⃣ Try a <b>free {trial_days}-day trial</b>
2️⃣ Or choose a <b>plan</b> and subscribe right away
3️⃣ Need help? Check <b>«How to connect?»</b>

Let's get started! 👇"#
        ),
    }
}

pub fn help(lang: Lang) -> String {
    t(
        lang,
        "📜 <b>Как подключиться</b>\n\nВыберите ваше устройство, чтобы получить инструкцию:",
        "📜 <b>How to connect</b>\n\nChoose your device to get instructions:",
    )
}

pub fn help_windows(lang: Lang) -> String {
    match lang {
        Lang::Ru => r#"💻 <b>Windows - установка Happ</b>

1️⃣ <b>Скачайте Happ</b>
Нажмите на кнопку <b>«Скачать Happ»</b> под этим сообщением.

2️⃣ <b>Установите программу</b>
Запустите скачанный файл и нажимайте «Далее» - всё по умолчанию.

3️⃣ <b>Подключитесь</b>
- Откройте Happ.
- Нажмите «+» или «Добавить профиль».
- Вставьте вашу ссылку из бота и нажмите «Подключить».

Готово ✅"#
            .to_string(),
        Lang::En => r#"💻 <b>Windows - Happ setup</b>

1️⃣ <b>Download Happ</b>
Tap the <b>«Download Happ»</b> button below.

2️⃣ <b>Install</b>
Run the downloaded file and click «Next» - defaults are fine.

3️⃣ <b>Connect</b>
- Open Happ.
- Click «+» or «Add Profile».
- Paste your subscription link from the bot and click «Connect».

Done ✅"#
            .to_string(),
    }
}

pub fn help_mac(lang: Lang) -> String {
    match lang {
        Lang::Ru => r#"🍏 <b>Mac - установка Happ</b>

1️⃣ <b>Скачайте Happ</b>
Нажмите на кнопку <b>«Скачать Happ»</b> под этим сообщением.

2️⃣ <b>Установите программу</b>
Откройте скачанный файл и перетащите Happ в папку «Программы».

3️⃣ <b>Подключитесь</b>
- Откройте Happ.
- Нажмите «+» или «Добавить профиль».
- Вставьте вашу ссылку из бота и нажмите «Подключить».

Готово ✅"#
            .to_string(),
        Lang::En => r#"🍏 <b>Mac - Happ setup</b>

1️⃣ <b>Download Happ</b>
Tap the <b>«Download Happ»</b> button below.

2️⃣ <b>Install</b>
Open the downloaded file and drag Happ into the «Applications» folder.

3️⃣ <b>Connect</b>
- Open Happ.
- Click «+» or «Add Profile».
- Paste your subscription link from the bot and click «Connect».

Done ✅"#
            .to_string(),
    }
}

pub fn help_ios(lang: Lang) -> String {
    match lang {
        Lang::Ru => r#"📱 <b>iOS (iPhone/iPad) - установка Happ</b>

1️⃣ <b>Скачайте Happ из App Store</b>
Нажмите на кнопку <b>«Скачать Happ»</b> под этим сообщением.

<b>⚠️ Если Happ нет в App Store (российский регион):</b>
• Зайдите в App Store
• Нажмите на иконку профиля (вверху справа)
• Нажмите на своё имя → «Страна или регион» → «Изменить страну или регион»
• Выберите <b>США</b> (или другую страну)
• В способе оплаты выберите <b>«Нет»</b>
• Адрес и телефон возьмите на сайте <b>usaddressgenerator.com</b> - он сгенерирует случайный настоящий адрес
• Найдите в App Store <b>«Happ Proxy Utility»</b> и скачайте
• После установки верните регион обратно тем же способом

2️⃣ <b>Подключитесь</b>
- Откройте Happ.
- Вставьте вашу ссылку из бота.
- Нажмите «Подключить».

Готово ✅"#.to_string(),
        Lang::En => r#"📱 <b>iOS (iPhone/iPad) - Happ setup</b>

1️⃣ <b>Download Happ from the App Store</b>
Tap the <b>«Download Happ»</b> button below.

<b>⚠️ If Happ is not available in your App Store region:</b>
• Open the App Store and tap your profile icon (top right)
• Tap your name → «Country/Region» → «Change Country or Region»
• Select <b>United States</b> (or another country)
• Choose <b>«None»</b> as payment method
• Get a random address and phone number at <b>usaddressgenerator.com</b>
• Search for <b>«Happ Proxy Utility»</b> in the App Store and download
• After installation, switch back to your original region the same way

2️⃣ <b>Connect</b>
- Open Happ.
- Paste your subscription link from the bot.
- Tap «Connect».

Done ✅"#.to_string(),
    }
}

pub fn help_android(lang: Lang) -> String {
    match lang {
        Lang::Ru => r#"🤖 <b>Android - установка Happ</b>

1️⃣ <b>Скачайте Happ из Google Play</b>
Нажмите на кнопку <b>«Скачать Happ»</b> под этим сообщением.

2️⃣ <b>Подключитесь</b>
- Откройте Happ.
- Вставьте вашу ссылку из бота.
- Нажмите «Подключить».

Готово ✅"#
            .to_string(),
        Lang::En => r#"🤖 <b>Android - Happ setup</b>

1️⃣ <b>Download Happ from Google Play</b>
Tap the <b>«Download Happ»</b> button below.

2️⃣ <b>Connect</b>
- Open Happ.
- Paste your subscription link from the bot.
- Tap «Connect».

Done ✅"#
            .to_string(),
    }
}

pub fn account(lang: Lang, expires_at: Option<DateTime<Utc>>) -> String {
    match lang {
        Lang::Ru => {
            let status = match expires_at {
                Some(dt) => format!("✅ Активна до {}", dt.format("%d.%m.%Y")),
                None => "❌ Нет активной подписки".to_string(),
            };
            format!(
                r#"👤 <b>Личный кабинет</b>

Статус подписки: <b>{}</b>"#,
                status
            )
        }
        Lang::En => {
            let status = match expires_at {
                Some(dt) => format!("✅ Active until {}", dt.format("%d.%m.%Y")),
                None => "❌ No active subscription".to_string(),
            };
            format!(
                r#"👤 <b>My Account</b>

Subscription status: <b>{}</b>"#,
                status
            )
        }
    }
}

pub fn create_bot_info(lang: Lang) -> String {
    t(
        lang,
        r#"<b>🤖 Создайте свой VPN-бот и зарабатывайте!</b>

Подключите собственного бота к нашей сети и получайте <b>50% от платежей</b> ваших пользователей.

<b>Наши преимущества:</b>
• 💰 Вы сами устанавливаете цены и тарифы.
• 🤫 Полный White Label: пользователи не знают, чью сеть они используют.
• ⚙️ Всё техническое обслуживание и поддержка серверов - на нас.

<b>Как запустить своего бота:</b>
1. Перейдите в @BotFather и создайте нового бота.
2. Скопируйте полученный API токен.
3. Отправьте нам команду:
<code>/createbot ваш_токен</code>"#,
        r#"<b>🤖 Create your own VPN bot and start earning!</b>

Connect your own bot to our network and get <b>50% of all payments</b> from your users.

<b>Benefits:</b>
• 💰 You set your own prices and plans.
• 🤫 White Label: users won't know you are using our infrastructure.
• ⚙️ We fully manage the servers and all technical aspects.

<b>How to connect your bot:</b>
1. Go to @BotFather and create a new bot.
2. Copy the API token.
3. Send us the command:
<code>/createbot your_token</code>"#,
    )
}

pub fn create_bot_usage(lang: Lang) -> String {
    t(
        lang,
        "❌ Вы не указали токен. Пример использования:\n<code>/createbot 12345:ABCDEF...</code>",
        "❌ No token given. Usage:\n<code>/createbot 12345:ABCDEF...</code>",
    )
}

pub fn create_bot_done(lang: Lang, bot_name: &str) -> String {
    t(
        lang,
        &format!("✅ Бот @{} добавлен и скоро запустится!", bot_name),
        &format!("✅ Bot @{} added and will start shortly!", bot_name),
    )
}

pub fn create_bot_failed(lang: Lang) -> String {
    t(
        lang,
        "❌ Не удалось добавить бота: проверьте токен. Возможно, этот бот уже подключён.",
        "❌ Could not add the bot: check the token. It may already be connected.",
    )
}

pub fn create_bot_disabled(lang: Lang) -> String {
    t(
        lang,
        "❌ Создание своих ботов в этом боте отключено.",
        "❌ Creating your own bots is disabled in this bot.",
    )
}

pub fn manage_my_bot(lang: Lang, multibot_enabled: bool) -> String {
    let base = t(
        lang,
        "⚙️ <b>Управление ботом</b>\n\nВ этом меню вы можете настраивать тарифы, просматривать статистику и управлять своим VPN-ботом.",
        "⚙️ <b>Bot Management</b>\n\nHere you can set prices, view statistics, and manage your VPN bot.",
    );

    let multibot_status = if multibot_enabled {
        t(
            lang,
            "\n\n🌐 <b>Сеть филиалов:</b> <code>Включена</code>\nВаши пользователи могут создавать копии вашего бота.\n\n",
            "\n\n🌐 <b>Branch network:</b> <code>Enabled</code>\nUsers can create copies of your bot.\n\n",
        )
    } else {
        t(
            lang,
            "\n\n🌐 <b>Сеть филиалов:</b> <code>Отключена</code>\nСоздание новых копий бота отключено.\n\n",
            "\n\n🌐 <b>Branch network:</b> <code>Disabled</code>\nCreating new copies of the bot is unavailable.\n\n",
        )
    };

    let footer = t(
        lang,
        "<i>Выберите действие:</i>",
        "<i>Choose an action:</i>",
    );

    format!("{base}{multibot_status}{footer}")
}

pub fn manage_bot_plans_text(lang: Lang) -> String {
    t(
        lang,
        "⚙️ <b>Настройка тарифов</b>\n\nВыберите тариф, чтобы изменить его цену.\n\n<i>Ваши пользователи будут видеть установленные вами цены.</i>",
        "⚙️ <b>Plan Configuration</b>\n\nSelect a plan to change its price.\n\n<i>Your users will see the prices you set.</i>",
    )
}

pub fn manage_bot_stats_text(lang: Lang, stats: &BotOwnerStats) -> String {
    match lang {
        Lang::Ru => format!(
            r#"📊 <b>Статистика бота</b>

👥 <b>Пользователи:</b>
• Всего пользователей: <code>{}</code>
• Активно за 30 дней: <code>{}</code>
• Оплативших подписку: <code>{}</code>
• Активных подписок: <code>{}</code>

💰 <b>Финансы:</b>
• Общая выручка: <b>${:.2}</b>
• Ваша доля: <b>{}%</b>
• Вы заработали: <b>${:.2}</b>
• Доступно к выводу: <b>${:.2}</b>

🤝 <b>Рефералы:</b>
• Приглашено: <code>{}</code>
• С оплатой: <code>{}</code>

📈 <b>Дополнительно:</b>
• Средний чек: <b>${:.2}</b>
• Последняя продажа: <i>{}</i>"#,
            stats.total_users,
            stats.active_users_30d,
            stats.users_with_subscription,
            stats.active_subscriptions,
            stats.total_revenue_usd,
            stats.your_share_percent,
            stats.your_earned_usd,
            stats.your_balance_usd,
            stats.total_referrals,
            stats.paid_referrals,
            stats
                .avg_order_value
                .and_then(|v| v.to_f64())
                .unwrap_or(0.0),
            stats
                .last_sale_at
                .map(|dt| dt.format("%d.%m.%Y %H:%M").to_string())
                .unwrap_or_else(|| "-".to_string())
        ),
        Lang::En => format!(
            r#"📊 <b>Bot Statistics</b>

👥 <b>Users:</b>
• Total: <code>{}</code>
• Active (30 days): <code>{}</code>
• Subscribed: <code>{}</code>
• Active subscriptions: <code>{}</code>

💰 <b>Finances:</b>
• Total revenue: <b>${:.2}</b>
• Your share: <b>{}%</b>
• Total earned: <b>${:.2}</b>
• Available for withdrawal: <b>${:.2}</b>

🤝 <b>Referrals:</b>
• Invited: <code>{}</code>
• Paid: <code>{}</code>

📈 <b>Details:</b>
• Average order value: <b>${:.2}</b>
• Last sale: <i>{}</i>"#,
            stats.total_users,
            stats.active_users_30d,
            stats.users_with_subscription,
            stats.active_subscriptions,
            stats.total_revenue_usd,
            stats.your_share_percent,
            stats.your_earned_usd,
            stats.your_balance_usd,
            stats.total_referrals,
            stats.paid_referrals,
            stats
                .avg_order_value
                .and_then(|v| v.to_f64())
                .unwrap_or(0.0),
            stats
                .last_sale_at
                .map(|dt| dt.format("%d.%m.%Y %H:%M").to_string())
                .unwrap_or_else(|| "-".to_string())
        ),
    }
}

pub fn edit_plan_price_text(
    lang: Lang,
    plan_name: &str,
    base_price: rust_decimal::Decimal,
    current_price: rust_decimal::Decimal,
) -> String {
    match lang {
        Lang::Ru => format!(
            r#"⚙️ <b>Изменение цены тарифа</b>

• <b>Тариф:</b> {}
• <b>Минимальная цена:</b> {:.2} USD
• <b>Текущая цена:</b> {:.2} USD

Используйте кнопки ниже, чтобы настроить стоимость тарифа для ваших пользователей."#,
            escape(plan_name),
            base_price,
            current_price
        ),
        Lang::En => format!(
            r#"⚙️ <b>Edit Plan Price</b>

• <b>Plan:</b> {}
• <b>Minimum price:</b> {:.2} USD
• <b>Current price:</b> {:.2} USD

Use the buttons below to set the price for your users."#,
            escape(plan_name),
            base_price,
            current_price
        ),
    }
}

pub fn payment_methods(lang: Lang) -> String {
    t(
        lang,
        "💳 <b>Оплата подписки</b>\n\nВыберите удобный способ оплаты. После подтверждения платежа подписка активируется автоматически.",
        "💳 <b>Payment Methods</b>\n\nChoose a convenient payment method. Your subscription will activate automatically once the payment is confirmed.",
    )
}

pub fn stars_plans(lang: Lang) -> String {
    t(
        lang,
        "⭐️ <b>Оплата через Telegram Stars</b>\n\nВыберите срок подписки:",
        "⭐️ <b>Telegram Stars</b>\n\nChoose subscription period:",
    )
}

pub fn stars_invoice(lang: Lang) -> String {
    t(
        lang,
        "💳 <b>Оплата Telegram Stars</b>\n\nНажмите кнопку ниже для перехода к оплате.",
        "💳 <b>Pay with Telegram Stars</b>\n\nTap the button below to proceed.",
    )
}

pub fn plan_label(lang: Lang, duration_days: i32) -> String {
    let (ru, en) = match duration_days {
        1 => ("1 день", "1 day"),
        3 => ("3 дня", "3 days"),
        7 => ("1 неделя", "1 week"),
        30 => ("1 месяц", "1 month"),
        90 => ("3 месяца", "3 months"),
        180 => ("6 месяцев", "6 months"),
        365 => ("1 год", "1 year"),
        d => return t(lang, &format!("{} дн.", d), &format!("{} days", d)),
    };
    t(lang, ru, en)
}

pub fn payment_done(lang: Lang, duration_days: i32, expire_at: &str, sub_url: &str) -> String {
    let plan = plan_label(lang, duration_days);
    let sub_url = escape(sub_url);
    match lang {
        Lang::Ru => format!(
            "✅ <b>Оплата прошла успешно!</b>\n\n\
             📦 <b>Тариф:</b> {}\n\
             📅 <b>Активен до:</b> {}\n\n\
             🔗 Ваша персональная ссылка для подключения:\n\
             <code>{}</code>\n\n\
             💡 <b>Важно:</b> Если вы уже подключали подписку раньше - \
             ничего вводить заново не нужно. Подписка продлится автоматически.",
            plan, expire_at, sub_url
        ),
        Lang::En => format!(
            "✅ <b>Payment successful!</b>\n\n\
             📦 <b>Plan:</b> {}\n\
             📅 <b>Active until:</b> {}\n\n\
             🔗 Your personal connection link:\n\
             <code>{}</code>\n\n\
             💡 <b>Note:</b> If you've already connected before, \
             no need to re-enter anything. Your subscription will renew automatically.",
            plan, expire_at, sub_url
        ),
    }
}

pub fn payment_received_activation_pending(lang: Lang) -> String {
    t(
        lang,
        "⏳ Оплата получена! Подписка активируется в течение пары минут — мы пришлём сообщение.",
        "⏳ Payment received! Your subscription will be activated within a couple of minutes — we'll message you.",
    )
}

pub fn crypto_currencies(lang: Lang) -> String {
    t(
        lang,
        "🪙 <b>Оплата криптовалютой</b>\n\nВыберите валюту для оплаты:",
        "🪙 <b>Cryptocurrency Payment</b>\n\nChoose a currency:",
    )
}

/// `plans` holds (plan length in days, amount) for every offered plan.
pub fn crypto_plan(lang: Lang, asset: Asset, plans: &[(i32, String)]) -> String {
    let lines: String = plans
        .iter()
        .map(|(days, amount)| {
            format!(
                "\n• <b>{}</b> - <code>{} {}</code>",
                plan_label(lang, *days),
                amount,
                asset
            )
        })
        .collect();
    match lang {
        Lang::Ru => format!(
            "💳 <b>Оплата в {} {}</b>\n\nВыберите желаемый период подписки:{}",
            asset.icon(),
            asset,
            lines
        ),
        Lang::En => format!(
            "💳 <b>Pay in {} {}</b>\n\nSelect the desired subscription period:{}",
            asset.icon(),
            asset,
            lines
        ),
    }
}

pub fn invoice(lang: Lang) -> String {
    t(
        lang,
        "💳 <b>Оплата подписки</b>\n\nНажмите кнопку ниже, чтобы перейти к безопасной оплате.",
        "💳 <b>Invoice</b>\n\nTap the button below to proceed to secure payment.",
    )
}

pub fn trial_activated(lang: Lang, link: &str, days: i64, traffic_bytes: i64) -> String {
    let gb = traffic_bytes / (1024 * 1024 * 1024);
    let link = escape(link);
    match lang {
        Lang::Ru => format!(
            r#"🎁 <b>Пробный период активирован!</b>

⏳ <b>Длительность:</b> {} дн.
📦 <b>Лимит трафика:</b> {} ГБ
🔗 <b>Ссылка для подключения:</b>
<code>{}</code>

💡 Скопируйте ссылку, откройте Happ и вставьте её — всё настроится само."#,
            days, gb, link
        ),
        Lang::En => format!(
            r#"🎁 <b>Trial activated!</b>

⏳ <b>Duration:</b> {} days
📦 <b>Traffic limit:</b> {} GB
🔗 <b>Connection link:</b>
<code>{}</code>

💡 Copy the link, open Happ and paste it — everything sets up automatically."#,
            days, gb, link
        ),
    }
}

pub fn trial_already_used(lang: Lang) -> String {
    t(
        lang,
        "❌ Пробный период уже был использован",
        "❌ The trial has already been used",
    )
}

pub fn sub_link(lang: Lang, url: &str) -> String {
    let url = escape(url);
    match lang {
        Lang::Ru => format!(
            "🔗 <b>Ваша ссылка на подписку:</b>\n<code>{}</code>\n\n\
             💡 Скопируйте эту ссылку, откройте приложение Happ и вставьте её там.",
            url
        ),
        Lang::En => format!(
            "🔗 <b>Your subscription link:</b>\n<code>{}</code>\n\n\
             💡 Copy this link, open the Happ app, and paste it there.",
            url
        ),
    }
}

pub fn no_subscription(lang: Lang) -> String {
    t(
        lang,
        "❌ Подписка не найдена",
        "❌ No active subscription found",
    )
}

pub fn prices_unavailable(lang: Lang) -> String {
    t(
        lang,
        "❌ Не удалось загрузить цены, попробуйте позже.",
        "❌ Could not load prices, please try again later.",
    )
}

pub fn invoice_failed(lang: Lang) -> String {
    t(
        lang,
        "❌ Ошибка создания инвойса. Попробуйте позже.",
        "❌ Could not create the invoice. Please try again later.",
    )
}

// ─── Errors ──────────────────────────────────────────────────────────────────

pub fn access_denied(lang: Lang) -> String {
    t(
        lang,
        "⛔ У вас нет прав на это действие.",
        "⛔ You are not allowed to do this.",
    )
}

pub fn generic_error(lang: Lang) -> String {
    t(
        lang,
        "❌ Что-то пошло не так. Попробуйте позже.",
        "❌ Something went wrong. Please try again later.",
    )
}

// ─── Referral ────────────────────────────────────────────────────────────────

pub struct ReferralMenu<'a> {
    pub ref_count: i64,
    pub bonus_days_earned: i64,
    pub ref_link: &'a str,
    pub balance: rust_decimal::Decimal,
    pub bonus_days: i32,
    pub referral_pct: u32,
    pub support_username: &'a str,
}

pub fn referral_menu(lang: Lang, m: &ReferralMenu<'_>) -> String {
    match lang {
        Lang::Ru => format!(
            r#"🤝 <b>Реферальная программа</b>

Приглашайте друзей и получайте приятные бонусы:

• За приглашённого друга, оплатившего подписку, - <b>+{} дней подписки</b>.
• <b>{}% кэшбэк</b> с каждого платежа ваших рефералов.

👥 Приглашено друзей: <b>{}</b>
🎁 Начислено бонусных дней: <b>{}</b>
💸 Ваш баланс: <b>${:.2}</b>

💬 По вопросам вывода средств обращайтесь в поддержку: <b>@{}</b>

🔗 Ваша реферальная ссылка:
<code>{}</code>"#,
            m.bonus_days,
            m.referral_pct,
            m.ref_count,
            m.bonus_days_earned,
            m.balance,
            m.support_username,
            m.ref_link
        ),
        Lang::En => format!(
            r#"🤝 <b>Referral Program</b>

Invite friends and earn rewards:

• <b>+{} days</b> to your subscription for every friend who makes their first payment.
• <b>{}% cashback</b> from every payment of your referrals.

👥 Friends invited: <b>{}</b>
🎁 Bonus days earned: <b>{}</b>
💸 Balance: <b>${:.2}</b>

💬 For withdrawal inquiries, please contact support: <b>@{}</b>

🔗 Your referral link:
<code>{}</code>"#,
            m.bonus_days,
            m.referral_pct,
            m.ref_count,
            m.bonus_days_earned,
            m.balance,
            m.support_username,
            m.ref_link
        ),
    }
}

pub fn referral_reward_credited(lang: Lang, days: i32) -> String {
    t(
        lang,
        &format!(
            "🎁 Начислено +{} дней к вашей подписке за приглашенного друга!",
            days
        ),
        &format!(
            "🎁 +{} days added to your subscription for inviting a friend!",
            days
        ),
    )
}

pub fn withdraw_empty(lang: Lang) -> String {
    t(
        lang,
        "На балансе пока нет средств для вывода.",
        "There is nothing to withdraw yet.",
    )
}

pub fn withdraw_already_requested(lang: Lang) -> String {
    t(
        lang,
        "Заявка уже отправлена — поддержка скоро свяжется с вами.",
        "Your request is already sent — support will contact you soon.",
    )
}

pub fn withdraw_requested(lang: Lang, support_username: &str) -> String {
    t(
        lang,
        &format!("✅ Заявка на вывод отправлена. Поддержка свяжется с вами: @{support_username}"),
        &format!("✅ Withdrawal request sent. Support will contact you: @{support_username}"),
    )
}

// ─── Voucher ─────────────────────────────────────────────────────────────────

pub fn voucher_created(lang: Lang, code: &str, days: i32) -> String {
    match lang {
        Lang::Ru => format!(
            "📝 <b>Ваучер успешно создан!</b>\n\nКод: <code>{}</code>\nСрок действия: <b>{}</b>",
            code,
            plan_label(lang, days)
        ),
        Lang::En => format!(
            "📝 <b>Voucher created!</b>\n\nCode: <code>{}</code>\nDuration: <b>{}</b>",
            code,
            plan_label(lang, days)
        ),
    }
}

pub fn voucher_activated(lang: Lang, expires: &str) -> String {
    t(
        lang,
        &format!(
            "✅ <b>Ваучер успешно активирован!</b>\n\nПодписка активна до <code>{}</code>.",
            expires
        ),
        &format!(
            "✅ <b>Voucher activated successfully!</b>\n\nSubscription is active until <code>{}</code>.",
            expires
        ),
    )
}

pub fn voucher_prompt(lang: Lang) -> String {
    t(
        lang,
        "<b>Введите код ваучера: 🚀</b>",
        "<b>Enter your voucher code: 🚀</b>",
    )
}

pub fn voucher_expired(lang: Lang) -> String {
    t(
        lang,
        "❌ Этот ваучер уже использован или срок его действия истёк.",
        "❌ This voucher has already been used or has expired.",
    )
}

pub fn voucher_invalid(lang: Lang) -> String {
    t(lang, "❌ Неверный код ваучера.", "❌ Invalid voucher code.")
}

// ─── Admin ───────────────────────────────────────────────────────────────────

pub fn admin_menu(lang: Lang) -> String {
    t(lang, "⚙️ <b>Админ-панель</b>", "⚙️ <b>Admin Panel</b>")
}

pub fn admin_create_voucher(lang: Lang) -> String {
    t(
        lang,
        "📝 <b>Создать ваучер</b>\n\nВыберите срок действия:",
        "🎫 <b>Create Voucher</b>\n\nChoose duration:",
    )
}

pub fn change_bot_logo(lang: Lang) -> String {
    t(
        lang,
        "Пожалуйста, отправьте изображение (фото).",
        "Please send an image (photo).",
    )
}

pub fn request_start_text(lang: Lang) -> String {
    t(
        lang,
        "📝 Отправьте новый текст для приветственного сообщения (/start).\nПоддерживается HTML-форматирование.",
        "📝 Send new text for the /start welcome message.\nHTML formatting is supported.",
    )
}

pub fn start_text(lang: Lang) -> String {
    t(
        lang,
        "📝 Отправьте текст для команды /start.\nПоддерживается HTML.",
        "📝 Send the text for the /start command.\nHTML is supported.",
    )
}

pub fn logo_updated(lang: Lang) -> String {
    t(lang, "✅ Картинка бота обновлена!", "✅ Bot image updated!")
}

pub fn start_text_updated(lang: Lang) -> String {
    t(
        lang,
        "✅ Текст приветствия (/start) обновлён!",
        "✅ Welcome text (/start) updated!",
    )
}

pub fn start_text_invalid(lang: Lang) -> String {
    t(
        lang,
        "❌ Telegram не принял этот текст: проверьте HTML-разметку и попробуйте ещё раз.",
        "❌ Telegram rejected this text: check the HTML markup and try again.",
    )
}

pub fn request_bot_broadcast(lang: Lang) -> String {
    t(
        lang,
        "📢 Отправьте сообщение для рассылки всем пользователям вашего бота.",
        "📢 Send the message you want to broadcast to all users of your bot.",
    )
}

pub fn bot_broadcast(lang: Lang) -> String {
    t(
        lang,
        "У вашего бота пока нет пользователей для рассылки.",
        "Your bot has no users to send a broadcast to yet.",
    )
}

pub fn starting_bot_broadcast(lang: Lang, user_count: usize) -> String {
    t(
        lang,
        &format!("📢 Начинаю рассылку {} пользователям...", user_count),
        &format!("📢 Starting broadcast to {} users...", user_count),
    )
}

pub fn broadcast_completed(lang: Lang, success: usize, failed: usize, total: usize) -> String {
    t(
        lang,
        &format!(
            "✅ Рассылка завершена!\n\n\
             Успешно отправлено: <b>{}</b>\n\
             Не удалось отправить: <b>{}</b>\n\
             Всего пользователей: <b>{}</b>",
            success, failed, total
        ),
        &format!(
            "✅ Broadcast completed!\n\n\
             Sent successfully: <b>{}</b>\n\
             Failed to send: <b>{}</b>\n\
             Total users: <b>{}</b>",
            success, failed, total
        ),
    )
}

// ─── Reminders ───────────────────────────────────────────────────────────────

pub fn expiry_reminder(lang: Lang, days_left: i64) -> String {
    if days_left < 1 {
        t(
            lang,
            "⚠️ <b>Подписка истекает сегодня!</b>\n\n\
             Продлите её, чтобы не потерять доступ к VPN.\n\
             Нажмите 💳 Оплатить VPN в меню.",
            "⚠️ <b>Your subscription expires today!</b>\n\n\
             Renew now to keep your VPN access.\n\
             Tap 💳 Buy VPN in the menu.",
        )
    } else {
        match lang {
            Lang::Ru => format!(
                "⏳ <b>Подписка истекает через {} дн.</b>\n\n\
                 Продлите её, чтобы доступ не прервался.\n\
                 Нажмите 💳 Оплатить VPN в меню.",
                days_left
            ),
            Lang::En => format!(
                "⏳ <b>Your subscription expires in {} days</b>\n\n\
                 Renew it so your access is not interrupted.\n\
                 Tap 💳 Buy VPN in the menu.",
                days_left
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html() {
        assert_eq!(escape("<b>&x</b>"), "&lt;b&gt;&amp;x&lt;/b&gt;");
    }

    #[test]
    fn bot_name_cannot_inject_markup() {
        assert!(menu(Lang::En, "<i>evil</i>_bot").contains("&lt;i&gt;evil&lt;/i&gt;"));
    }

    #[test]
    fn every_text_has_both_languages() {
        for lang in [Lang::Ru, Lang::En] {
            assert!(!welcome(lang, 3).is_empty());
            assert!(!expiry_reminder(lang, 0).is_empty());
            assert!(!expiry_reminder(lang, 3).is_empty());
        }
        assert_ne!(tos(Lang::Ru), tos(Lang::En));
    }
}

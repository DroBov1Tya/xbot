pub const LANGUAGE: &str = r#"
For the best results, please select your preferred language for the bot. 🏆
"#;

pub const FIRST_DAY_SUB: &str = r#"
🎉 As a new user, you’ve been given a 1-day subscription 🚀. Make the most of it! ⏳
"#;

// pub const FIRST_DAY_SUB_RU: &str = r#"
// 🎉 Как новому пользователю, вам активирована подписка на 1 день 🚀. Используйте все возможности на полную! ⏳
// "#;

pub const MENU_EN: &str = r#"
🦋 <b>Welcome to KolibriVPN!</b>

<i>Your internet freedom starts here</i>

🌐 <b>Discover a world without digital borders</b> — KolibriVPN provides instant access to safe and fast internet.

<b>With us you get:</b>

✅ <b>Instant connection</b> — one-tap VPN setup
🔐 <b>Maximum security</b> — reliable protection of personal data and complete anonymity
⚡️ <b>High speed</b> — stable connection on all your devices
🌎 <b>Unlimited access</b> — any content without regional restrictions

<b>Simple. Fast. Reliable.</b>

Free your internet with KolibriVPN — fly through the network as easily as a hummingbird! 🚀
"#;

pub const MENU_RU: &str = r#"
🦋 <b>Добро пожаловать в KolibriVPN!</b>

<i>Ваша свобода в интернете начинается здесь</i>

🌐 <b>Откройте мир без цифровых границ</b> — KolibriVPN обеспечивает мгновенный доступ к безопасному и быстрому интернету.

<b>С нами вы получаете:</b>

✅ <b>Мгновенное подключение</b> — настройка VPN в одно касание
🔐 <b>Максимальную безопасность</b> — надежная защита личных данных и полная анонимность 
⚡️ <b>Высокую скорость</b> — стабильное соединение на всех ваших устройствах
🌎 <b>Неограниченный доступ</b> — любой контент без региональных ограничений

<b>Просто. Быстро. Надежно.</b>

Освободите свой интернет с KolibriVPN — летайте по сети легко, как колибри! 🚀
"#;

pub const HELP_CMD_EN: &str = r#"
<b>🛠 Configuration Guide</b>

We're here to help you set up the configs on any platform all by yourself! Whether you're using Android, iOS, or a PC, our guides are designed to make the process as simple and hassle-free as possible.

📖 <b>Step-by-step instructions</b> will walk you through the entire setup process. No technical headaches—just follow the steps, and everything will work perfectly.

💡 <b>No unnecessary steps</b>—we've streamlined the process so you can get everything set up quickly and easily, without needing expert help.

🔧 <b>Support is available</b> if you run into any questions, but we're confident you'll be able to handle it on your own!

Choose your platform below and follow the guide:
"#;

pub const HELP_CMD_RU: &str = r#"
<b>🛠 Руководство по настройке</b>

Мы готовы помочь вам самостоятельно настроить конфигурации на любой платформе! Независимо от того, используете ли вы Android, iOS или ПК, наши руководства созданы для того, чтобы сделать процесс максимально простым и удобным.

📖 <b>Пошаговые инструкции</b> проведут вас через весь процесс настройки. Никаких технических заморочек — просто следуйте шагам, и всё будет работать идеально.

💡 <b>Без лишних шагов</b> — мы оптимизировали процесс, чтобы вы могли всё настроить быстро и легко, без необходимости обращаться за помощью к экспертам.

🔧 <b>Поддержка доступна</b>, если у вас возникнут вопросы, но мы уверены, что вы справитесь самостоятельно!

Выберите свою платформу ниже и следуйте руководству:
"#;

pub const LEARN_MORE_EN: &str = r#"
<b>🌟 Benefits of Our VPN Service</b>

🌍 <b>Unlimited Access</b>
Freely use any websites and applications — no blocks or restrictions.

⚡️ <b>Lightning-Fast Speed</b>
Enjoy connections up to 300 Mbps for flawless streaming and browsing.

🔒 <b>Robust Protection</b>
Your data is secured with encryption even on public Wi-Fi networks.

📱 <b>Multi-Platform Support</b>
One account for all your devices — iOS, Android, Windows, and macOS.

🛡 <b>Cutting-Edge Technology</b>
VLESS protocol makes your traffic invisible to prying eyes.

💼 <b>Global Coverage</b>
Powerful servers in the US, Europe, and Asia provide stable connections.

🔐 <b>Complete Anonymity</b>
Stay invisible online — with cryptocurrency payment option for 100% confidentiality.

<i>KolibriVPN — your internet freedom.</i>
"#;

pub const LEARN_MORE_RU: &str = r#"
<b>🌟 Преимущества нашего VPN-сервиса</b>

🌍 <b>Безграничный доступ</b>
Свободно используйте любые сайты и приложения — никаких блокировок и ограничений.

⚡️ <b>Молниеносная скорость</b>
Наслаждайтесь соединением до 300 Мбит/с для безупречного стриминга и серфинга.

🔒 <b>Надежная защита</b>
Ваши данные под надежной защитой шифрования даже в общественных Wi-Fi сетях.

📱 <b>Мультиплатформенность</b>
Один аккаунт для всех устройств — iOS, Android, Windows и macOS.

🛡 <b>Передовые технологии</b>
Протокол VLESS делает ваш трафик невидимым для посторонних глаз.

💼 <b>Глобальное покрытие</b>
Мощные серверы в США, Европе и Азии обеспечивают стабильное соединение.

🔐 <b>Полная анонимность</b>
Оставайтесь невидимыми в сети — с возможностью оплаты криптовалютой для 100% конфиденциальности.

<i>KolibriVPN — ваша свобода в интернете.</i>
"#;

pub fn account_menu(subscription_status: String) -> String {
    let text: String = format!(
        r#"
👤 <b>My Account</b>

Manage your account and settings in one place:

💼 <b>Subscription:</b> 📅
<b>Active until:</b> <i>{}</i>
    "#,
        subscription_status
    );
    text
}

pub fn account_menu_ru(subscription_status: String) -> String {
    let text: String = format!(
        r#"
👤 <b>Личный кабинет</b>

Управляйте своим аккаунтом и настройками в одном месте:

💼 <b>Подписка:</b> 📅
<b>Действует до:</b> <i>{}</i>
    "#,
        subscription_status
    );
    text
}

pub const CONFIG_MENU_WITHOUT_EN: &str = r#"
<b>🏴‍☠️ Choose a Country for VPN 🏴‍☠️</b>

⚠️ <b>Servers temporarily unavailable:</b>  
New servers are currently being purchased. We will update the server list shortly, and you will be able to select a new location for your VPN connection.

🔒 <b>Stay secure:</b>  
Your data remains protected. We recommend waiting a bit until the new servers are available. ✨
"#;

pub const CONFIG_MENU_WITHOUT_RU: &str = r#"
<b>🏴‍☠️ Выберите страну для VPN 🏴‍☠️</b>

⚠️ <b>Серверы временно недоступны:</b>  
В данный момент новые серверы находятся в процессе закупки. Мы скоро обновим список серверов, и вы сможете выбрать новое местоположение для VPN-подключения.

🔒 <b>Оставайтесь в безопасности:</b>  
Ваши данные по-прежнему под надежной защитой. Мы рекомендуем подождать немного до появления новых серверов. ✨
"#;

pub const CONFIG_LIMIT_EXCEEDED_RU: &str = r#"
❗️ Вы исчерпали свой дневной лимит в 10 конфигов и не можете создавать новые конфиги до следующего дня.

💡 Лимит будет сброшен в конце дня, и вы сможете продолжить создание конфигов.

Спасибо за ваше понимание!
"#;

pub const CONFIG_LIMIT_EXCEEDED_EN: &str = r#"
❗️ You have exhausted your daily limit of 10 configs and cannot create new configs until the next day.

💡 The limit will be reset at the end of the day, and you will be able to continue creating configs.

Thank you for your understanding!
"#;

pub const CONFIG_MENU_EN: &str = r#"
<b>🏴‍☠️ Choose Your VPN Country 🏴‍☠️</b>

🌍 <b>Select a Country:</b>  
Choose a server location to enhance your browsing experience. Pick from various countries to access geo-restricted content and enjoy seamless connectivity!

🔒 <b>Stay Secure:</b>  
Connect through your chosen country for privacy and security while surfing the internet. Make your selection below! ✨

⏳ <b>Configuration Lifetime:</b>  
Configurations are valid for the duration of your subscription. If you renew your subscription, you'll need to create a new configuration to continue using the service.
"#;

pub const CONFIG_MENU_RU: &str = r#"
<b>🏴‍☠️ Выберите страну для VPN 🏴‍☠️</b>

🌍 <b>Выбор страны:</b>  
Выберите местоположение сервера для улучшения вашего интернет-опыта. Выбирайте из различных стран для доступа к гео-ограниченному контенту и наслаждайтесь бесперебойным соединением!

🔒 <b>Оставайтесь в безопасности:</b>  
Подключайтесь через выбранную страну для обеспечения конфиденциальности и безопасности в сети. Сделайте свой выбор ниже! ✨

⏳ <b>Время жизни конфигурации:</b>  
Конфигурации действуют на протяжении времени, равного сроку вашей подписки. Если вы продлите подписку, для продолжения работы потребуется создать новую конфигурацию.
"#;

pub const TOP_UP_BALANCE_EN: &str = r#"
💸 <b>Convenient Payment Options</b>

Choose the payment method that works best for you:

    • <b>Cryptocurrency</b> — instant transactions with complete anonymity and security.

All payments are processed automatically, access is granted immediately after payment confirmation!
"#;

pub const TOP_UP_BALANCE_RU: &str = r#"
💸 <b>Удобные способы оплаты</b>

Выберите наиболее комфортный для вас метод оплаты:

    • <b>Криптовалюта</b> — мгновенные транзакции с полной анонимностью и безопасностью.

Все платежи обрабатываются автоматически, доступ предоставляется сразу после подтверждения оплаты!
"#;

pub const PAY_WITH_CRYPTO_EN: &str = r#"
💼 <b>Select a payment method for your VPN subscription:</b>

You can pay for your subscription using the following cryptocurrencies:

1. 🅣 USDT 
2. ₿ Bitcoin
3. Ł Litecoin
4. 💎 TON

<b>Choose your preferred payment method below:</b>
"#;

pub const PAY_WITH_CRYPTO_RU: &str = r#"
💼 <b>Выберите способ оплаты для подписки на VPN:</b>

Вы можете оплатить подписку с помощью следующих криптовалют:

1. 🅣 USDT 
2. ₿ Bitcoin
3. Ł Litecoin
4. 💎 TON

<b>Выберите предпочтительный способ оплаты ниже:</b>
"#;

pub const ADMIN_CREATE_VOUCHER: &str = r#"
<b>Создание ваучеров</b>
<i>Здесь вы можете создать ваучер на подписку для пользователей на указанный срок. Выберите один из вариантов ниже, чтобы сгенерировать соответствующий ваучер:</i>

- <b>⏳ 1 Month</b>: Создаёт ваучер на 1 месяц подписки.

- <b>🕰️ 6 Months</b>: Создаёт ваучер на 6 месяцев подписки.

- <b>🌍 1 Year</b>: Создаёт ваучер на 1 год подписки.

Нажмите соответствующую кнопку для создания ваучера.
"#;

pub const CREATE_INVOICE_EN: &str = r#"
<b>To complete the payment, press the button below ⬇️</b>
After payment, your subscription will be activated within 30 seconds ⏳
Thank you for choosing our service! 🙌

"#;

pub const CREATE_INVOICE_RU: &str = r#"
<b>Для оплаты нажмите кнопку ниже ⬇️</b>

После оплаты ваша подписка активируется в течение 30 секунд ⏳
Спасибо за использование нашего сервиса! 🙌
"#;

// pub fn monero_description_en(
//     one_month_xmr: f64,
//     six_month_xmr: f64,
//     twelve_month_xmr: f64,
// ) -> String {
//     let text: String = format!(
//         r#"
// 🔒 <b>Monero</b>

// • <b>Absolute Privacy:</b> Your transactions remain completely anonymous.
// • <b>No Third Parties:</b> Payments go directly without intermediaries.
// • <b>New Address for Every Transaction:</b> Each payment generates a unique address.
// • <b>Secure & Untraceable:</b> No one can track or link your payments.

// 🛡 <i>Monero is the best choice for those who value financial privacy.</i>
//     "#
//     );
//     text
// }

// pub fn monero_description_ru(
//     one_month_xmr: f64,
//     six_month_xmr: f64,
//     twelve_month_xmr: f64,
// ) -> String {
//     let text: String = format!(
//         r#"
// 🔒 <b>Monero</b>

// • <b>Полная приватность:</b> Ваши транзакции остаются анонимными.
// • <b>Без посредников:</b> Платежи отправляются напрямую.
// • <b>Уникальный адрес для каждого платежа:</b> Генерируется новый кошелек.
// • <b>Защищённость и анонимность:</b> Никто не сможет отследить или связать платежи.

// 🛡 <i>Monero — лучший выбор для тех, кто ценит финансовую конфиденциальность.</i>
//     "#
//     );
//     text
// }

pub fn monero_sub(one_month_xmr: f64, six_month_xmr: f64, twelve_month_xmr: f64) -> String {
    let text: String = format!(
        r#"
🛡 <b>Monero Payment – Private & Secure</b>

🔸 <b>1 Month Access:</b> {:.6} ɱ XMR  
🔹 <b>6 Months Access:</b> {:.6} ɱ XMR (10% discount 🎫)  
🔸 <b>12 Months Access:</b> {:.6} ɱ XMR (18% discount 🎫)

🔄 <i>Each payment generates a new unique address</i>  
🔒 <i>Direct transaction – no third parties involved</i>
    "#,
        one_month_xmr, six_month_xmr, twelve_month_xmr
    );
    text
}

pub fn monero_sub_ru(one_month_xmr: f64, six_month_xmr: f64, twelve_month_xmr: f64) -> String {
    let text: String = format!(
        r#"
🛡 <b>Оплата через Monero – приватно и безопасно</b>

🔸 <b>Доступ на 1 месяц:</b> {:.6} ɱ XMR  
🔹 <b>Доступ на 6 месяцев:</b> {:.6} ɱ XMR (скидка 10% 🎫)  
🔸 <b>Доступ на 12 месяцев:</b> {:.6} ɱ XMR (скидка 18% 🎫)

🔄 <i>Для каждой оплаты создаётся новый уникальный адрес</i>  
🔒 <i>Прямая транзакция – без третьих лиц</i>
    "#,
        one_month_xmr, six_month_xmr, twelve_month_xmr
    );
    text
}

pub fn monero_order_en(address: String, amount: f64, ttl_seconds: String) -> String {
    let text: String = format!(
        r#"
<b>Your payment order has been created</b>

🔸 Amount to transfer: <code>{:.8}</code> ɱ XMR

🔑 Transfer address: <code>{}</code>

⏳ Time remaining: <i>{}</i>
    "#,
        amount, address, ttl_seconds
    );
    text
}

pub fn monero_order_ru(address: String, amount: f64, ttl_seconds: String) -> String {
    let text: String = format!(
        r#"
<b>Ваш ордер на оплату создан</b>

🔸 Сумма для перевода: <code>{:.8}</code> ɱ XMR  

🔑Адрес перевода: <code>{}</code>

⏳ Осталось времени: <i>{}</i>
    "#,
        amount, address, ttl_seconds
    );
    text
}

pub fn monero_order_processed_en(address: String, amount: String) -> String {
    let text: String = format!(
        r#"
<b>Your order has been successfully paid and processed!</b>

🔸 Amount transferred: <code>{:.8}</code> ɱ XMR  

🔑 Transfer address: <code>{}</code>

🎉 Thank you for your payment! Your order has been successfully completed.
    "#,
        amount, address
    );
    text
}

pub fn monero_order_processed_ru(address: String, amount: String) -> String {
    let text: String = format!(
        r#"
<b>Ваш ордер успешно оплачен и обработан!</b>

🔸 Сумма перевода: <code>{:.8}</code> ɱ XMR  

🔑 Адрес перевода: <code>{}</code>

🎉 Спасибо за оплату! Ваш заказ успешно завершен.
    "#,
        amount, address
    );
    text
}

pub fn monero_order_expired_en(address: String) -> String {
    let text: String = format!(
        r#"
<b>Attention! Order Expired</b>

❌ Order Status: <i>Expired</i>

⏳ Payment Address: <code>{}</code>

⚠️ Please create a new order to continue with the payment.
    "#,
        address
    );
    text
}

pub fn monero_order_expired_ru(address: String) -> String {
    let text: String = format!(
        r#"
<b>Внимание! Ордер просрочен</b>

❌ Статус ордера: <i>Просрочен</i>

⏳ Адрес перевода: <code>{}</code>

⚠️ Пожалуйста, создайте новый ордер для продолжения оплаты.
    "#,
        address
    );
    text
}

pub fn usdt_sub_en(
    one_month_crypto: f64,
    six_month_crypto: f64,
    twelve_month_crypto: f64,
) -> String {
    let text: String = format!(
        r#"
💼 <b>Choose a payment method for your VPN subscription:</b>

 • <b>1 Month Subscription:</b> ${} 🅣 USDT
 • <b>6 Months Subscription:</b> ${} 🅣 USDT (10% discount 🎫)  
 • <b>12 Months Subscription:</b> ${} 🅣 USDT (18% discount 🎫)

📊 <i>The price is fixed</i>
    "#,
        one_month_crypto, six_month_crypto, twelve_month_crypto
    );
    text
}

pub fn usdt_sub_ru(
    one_month_crypto: f64,
    six_month_crypto: f64,
    twelve_month_crypto: f64,
) -> String {
    let text: String = format!(
        r#"
💼 <b>Выберите способ оплаты для вашей подписки на VPN:</b>

 • <b>1 месяц подписки:</b> ${} 🅣 USDT
 • <b>6 месяцев подписки:</b> ${} 🅣 USDT (🎫 скидка 10%)
 • <b>12 месяцев подписки:</b> ${} 🅣 USDT (🎫 скидка 18%)

📊 <i>Цена фиксированная</i>
    "#,
        one_month_crypto, six_month_crypto, twelve_month_crypto
    );
    text
}

pub fn btc_sub_en(six_month_crypto: f64, twelve_month_crypto: f64) -> String {
    let text: String = format!(
        r#"
💼 <b>Choose a payment method for your VPN subscription:</b>

 • <b>6 Months Subscription:</b> {} ₿ BTC
 • <b>12 Months Subscription:</b> {} ₿ BTC (10% discount 🎫)

📊 <i>The price is fixed</i>
    "#,
        six_month_crypto, twelve_month_crypto
    );
    text
}

pub fn btc_sub_ru(six_month_crypto: f64, twelve_month_crypto: f64) -> String {
    let text: String = format!(
        r#"
💼 <b>Выберите способ оплаты для вашей подписки на VPN:</b>

 • <b>6 месяцев подписки:</b> ${} ₿ BTC 
 • <b>12 месяцев подписки:</b> ${} ₿ BTC (🎫 скидка 10%)

📊 <i>Цена фиксированная</i>
    "#,
        six_month_crypto, twelve_month_crypto
    );
    text
}

pub fn ltc_sub_en(
    one_month_crypto: f64,
    six_month_crypto: f64,
    twelve_month_crypto: f64,
) -> String {
    let text: String = format!(
        r#"
💼 <b>Choose a payment method for your VPN subscription:</b>

 • <b>1 Month Subscription:</b> {} Ł LTC
 • <b>6 Months Subscription:</b> {} Ł LTC (10% discount 🎫)  
 • <b>12 Months Subscription:</b> {} Ł LTC (18% discount 🎫)

📊 <i>The price is fixed</i>
    "#,
        one_month_crypto, six_month_crypto, twelve_month_crypto
    );
    text
}

pub fn ltc_sub_ru(
    one_month_crypto: f64,
    six_month_crypto: f64,
    twelve_month_crypto: f64,
) -> String {
    let text: String = format!(
        r#"
💼 <b>Выберите способ оплаты для вашей подписки на VPN:</b>

 • <b>1 месяц подписки:</b> {} Ł LTC
 • <b>6 месяцев подписки:</b> {} Ł LTC (🎫 скидка 10%)
 • <b>12 месяцев подписки:</b> {} Ł LTC (🎫 скидка 18%)

📊 <i>Цена фиксированная</i>
    "#,
        one_month_crypto, six_month_crypto, twelve_month_crypto
    );
    text
}

pub fn ton_sub_en(
    one_month_crypto: f64,
    six_month_crypto: f64,
    twelve_month_crypto: f64,
) -> String {
    let text: String = format!(
        r#"
💼 <b>Choose a payment method for your VPN subscription:</b>

 • <b>1 Month Subscription:</b> {} 💎 TON
 • <b>6 Months Subscription:</b> {} 💎 TON (10% discount 🎫)  
 • <b>12 Months Subscription:</b> {} 💎 TON (18% discount 🎫)

📊 <i>The price is fixed</i>
    "#,
        one_month_crypto, six_month_crypto, twelve_month_crypto
    );
    text
}

pub fn ton_sub_ru(
    one_month_crypto: f64,
    six_month_crypto: f64,
    twelve_month_crypto: f64,
) -> String {
    let text: String = format!(
        r#"
💼 <b>Выберите способ оплаты для вашей подписки на VPN:</b>

 • <b>1 месяц подписки:</b> {} 💎 TON
 • <b>6 месяцев подписки:</b> {} 💎 TON (🎫 скидка 10%)
 • <b>12 месяцев подписки:</b> {} 💎 TON (🎫 скидка 18%)

📊 <i>Цена фиксированная</i>
    "#,
        one_month_crypto, six_month_crypto, twelve_month_crypto
    );
    text
}

pub fn voucher_text(duration: String, voucher_code: String) -> String {
    let text = format!(
        r#"
🎉✨ Congratulations! ✨🎉

🎁 Your unique voucher code:
    • <code>{}</code>

⏳ This voucher is valid for: {} ⏳

🎯 Make the most of it and enjoy special benefits! 🎯

✨ Hurry, the clock is ticking! ✨


🔗 Activate your voucher by visiting: <a href="https://t.me/Kolibri_VPN_bot">Kolibri VPN</a>

💡 To enter your voucher, simply type the command:
    • /voucher
    "#,
        voucher_code, duration
    )
    .to_string();

    text
}

pub fn activate_voucher_en(duration: String) -> String {
    let text = format!(
        r#"
🎉 Congratulations! Your voucher has been activated! 🥳
Your subscription will be valid until {duration}.
"#
    );

    text
}

pub fn activate_voucher_ru(duration: String) -> String {
    let text = format!(
        r#"
🎉 Поздравляем! Ваш ваучер активирован! 🥳
Ваша подписка будет действовать до {duration}.
"#
    );

    text
}

pub const EXPIRED_VOUCHER: &str = r#"
⚠️ This voucher has already been activated.
"#;

pub const EXPIRED_VOUCHER_RU: &str = r#"
⚠️ Этот ваучер уже был активирован.
"#;

pub const INVALID_VOUCHER: &str = r#"
❌ Invalid voucher. Please make sure you entered the correct code.
"#;

pub const INVALID_VOUCHER_RU: &str = r#"
❌ Некорректный ваучер. Пожалуйста, убедитесь, что вы ввели правильный код.
"#;

pub const KOLIBRI_LOGO: &str = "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AAAAAAAAAAAAAAAAAAoAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUAAAAAAEAAQIlAAQIAQImAAkARIAAAAAAAAAAEAAAAAAAAAAAAAUAAAAAAAAAAAAAAAAAAAAAAoAAAAAAAAAAAAAAoAAAAAAAAAAAAAAAAAAAAAEAAAAAAAAAAAAAEAAAAAAQoIAEAlAAQAAQImAAkAiAAAAAAAAAAQAAAAAAEAAAAAAUAAAAAAAAIAAAAAAAAAAAAAoAAAAAAAAAAAAAAoAAAAAAAAAAAAAIAAAAAAAUAAAAAAUAAAAAAQAAAAAAARNIAkAlAAnAAQIkAAkBAAAAAAAAAAAAAAAAAAAAAAAAUAAAAAAAAoAAAAAAAAAAAAAgAAAAAAAAAAAAAAgAAAAAAAAAAAAAoAAAAAAAUAAAAAAAAAAAAAAIAAAAAAAQ8AAkAlAAnAAQIkAAkHAAAAAAAAAoAAAAAAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAfBIkAlAAnAAEAkAAzAAAAAAAAUAAAAAAAgAAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAoAAAAAAAAAAAAAAAAAAAAAAAQYjlnJgAJiAAkAkABAAAAAAAAQAAAAAAAAAAAAAAoAAAAAAAEAAAAAAAAAAAAAEAAAAAAAAAAAAAAAEAAAAAAAAAAAAAUAAAAAAAAAAAAAAAQAAAAAAAAAAAAAAAAAAEAAxgyxQtAAkAkDAAAAAAAEgAAAAAAAAAAAAAEAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUAAAAAAAAAAAAAAAIAAAAAAAAAAQEIAAAACnAAkA1AAAAAAAAAAAAAAAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAAAAAAAAIAAAAAAEAAAAAAAEAAAAAAAAAAAAAwwwgAAnAAlVAAAAAAAAAAAAAAAAAAAAAAoAAAAAAAAgAAAAAAAAAAAAAIAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAgAAAAAAAIAAAAAAAAAAAAAAAAAAAAAAA5kAAnAA3AAAAAAgAAAAAAAAAAAAAAEgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAAAAAUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUkCkAAnAVAAAAEAAAAAAAAAAAAAAAAQAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAAAAAAAAoAAAAAAAAAAAAAAAAgAAAAAAAAAAAEJAkCIAAnCAAAEgAAAAAAAAAAAAAAAAgAAAAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUAAAAAAAAAAAAAAAAAEAAAAAAAAAciACAkSIAAkAAEAAAAAAAAAIAAAAAAAUAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAAAAAAIAAAAAAAEAAAAAAAAAgIAAAAAHVQIAACAkSIADAIgAAAAAAAAAAAAAAAAAoAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAAAAAAAAAAAAAAIAAAAAAAAUAAAAAAAAkAAAAAAAAAgsAJKpqQKQIAACAkSMmwAAAAAAAAAEgAAAAAAAQAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAAAAAAAAAgAAAAAAAAAAAAAAWm2yrAagASIQKQIAACAIVgAAAAAAAAAEgAAAAAAAEgAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAIAAAAAAAAQIAAAAAAAAAAAAAQtkAkAQKAASIQKTIAACQKAAAAAAAAAEgAAAAAAAAIAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAAAAAAAAAEAAAAAAAAAkAAAA2AkAkAQKAASIQKTIAACBAAAAAAAAEgAAAAAAAAQAAAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAAAAAAAAAkAAAAAAAAAkAAABnAkAkAECAASIQKTIAXAAAAAAAAAgAAAAAAAAEgAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAAAAAAAgAAAAAAAAAQIAAEAAIAkAkCAASIQITI7AAAAAAEQAAAAAAAAAAAAAAAAAAAAYAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAAAAAAAAAAAAkAAAAAAAAAQIAAAAAAAAAAgIAQBQIAkAkCAASIQISIAAAAAIgAAAAAAAAAAgAAAAAAAAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAIAAAAAAAAAQMAAAAAAAAAAAgIkAQJAkAkCCCQIQJAAAEIgAAAAAAAAAAEwAAAAAAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAAAAAAAAMAAAAAAAAAAAAwnDQJAkAkCCCQMrEIQAAAAAAAAAAAAAgAAAAAAAAAAYAAAAAAAAAAAAAAAIAAAAAAAAAAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAkAAAAAAAAAAAgAAAAAAAAAAAAATPRJAkAkCCCRxAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAkAAAAAAAAAAAEIAAAAAAAAAAAAAA/KAkAkAGzAAAAAAAAAAAAAAQAAAAAAAAAAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAAkAAAAAAAAAAAAMAAAAAAAAAAAAAASTJmEhEhAAAAAAAAAAAAAgAAAAAAAAAAAEgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAQAAAAAAAAAAAAAAAAAAZgAAAAAAAAAAAEQAAAAAAAAAAAAEgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAEAAAAAAAAAAAAAAAAAMAAAAAAAAAAAAQEEAAAAAAAAAAAAAAAAAAAAAAAAAAEQAAAAAAAAAAAAAEgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAMAAAAAAAAAAAAAAQAIAAAAAAAAAAAAAAAAAAAAAIQAAAAAAAAAAAAAAEgAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcAAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAcAAAAAAAAAAAAAAAAAgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA//8QAKxEBAAEBBQgDAQEBAQEAAAAAAREAECExQVEgMGBhcYGRobHB0fDhgPFA/9oACAEDAQE/EP8Ak4g9yvdeXSsIBJ47BkvcWnL9siVio+z546CdvejXrSKWydcyfHHN3L3gfbT9ZW3qK7zxxnxcDX/KfvK7HSp88bpu0atIm6GhobLk8z542fPAe+VYGTI02r/WKONH7wFTRcMD+z24ByfJxo6SArSZwPvruITzPV/GaBICotcOB9tTuJtoLu8eJ0CQFYCDgfbbO3Ny4fe5uqnTN7VP9HMXq/RSkpb/AJeJlCQFYaBgfbU7E7XX5frbUABrUoEGrHsftM5i5tnVsvt4lSvAqPFxwPt52zsTsArBXJkNlM8Bm1MhLVw/31Uua/sCptnXR7J4kQwAq9NxwPt52TbOxNuksz4v2ESQFTf1n+1IJzIyO2xNKHig80BDA4jQNAe+lYFRgaf7RtGxNkiMrj5bESQFSH1HnPtXiyLiydlGuE/x74jSP0M1qSt2RkWzuij1RdLN17UufqP9/r6yc6Fx4sm2diQc0HQ/344ixRrA1/ymUx9HIsndoEtRKZjXCpU6aZHbDZm2bBeMsFZJD3n74hjq9YH2/wBfSGctk2TuMQVNgpWVabM2zV2v6OHjHxxCC3vof7TdJXPYmydqMOupVvbJ2J2ZsCoKHO171fziAkpfno6ftIpbJ2JsKRea1pWPO1OxOzNXRfdk8Y+OH3jwFErRnc38PnZnYx1pmikJU7mbCydgQZSCsk3Hm5vDyGIFYAjA15v5t4q0TBWOts7qbJsm25/Q5Gvf44enPK4Gb/a1I27IyNlQvawi+sKupV5snYndTZNk0kZq83T9oAIOHQ36g6/lK5it61n9M0UrKo2Z2J3RZNZnOLoZtEBd7avDiApgKdk8n8ftKrLYLR3BWLtk7idid2bUq4rPLGfXQ4TPk+tv7GLUG5yEHtH1T24HUq62fM/J+qgA6EdqQcqIM+bYWO4b2didyFQJWigfqaddfHCSqG9vQzp16pm75dvNLnVc2+wsHKiZmNMntD7eZqC5RwdnDzFF95bFGB9l3xGw532didsvoiXzg05vP44SxQvuc3Q/ikc59HIqdidiK8ROzidvFEi819Of9dZGnF+m782HL387Btd4ifL9HCV8zkGrkftPTK9cjkWzsTaUCSEqI+cHXXrj1oFklCf2tIqG1zuA3E7iLqSfL9HnhIArApkmQOWvVsm2dibZsx8mKwaK2JVjSamxSnandzsgrBV1v2Ohzeehwmwtr8s3nDztzsTbNgoyUWppQncTbO4LTAytQITkMurV+OFIBbj2C73e99xOxNs2uLc02m5koLAopePjkPt8cJRfdTf2MWplT1bjxi+qDY65B+vdd1OxNs2zuZtnbvAHNyObUPvvHN20OEFZQZrB7qZl5Vx5foaUSayxfbxFJnVc3HZir69DgtTCyRfGfLZnYm2bZ3M7iDrjH6Gr8UPgHt5vByglbqm1Cyve8KmBjXF7uPDUhD5s/wDnbYegS8qajuCD3FfJ1n4GoQp2fb+VAyvmv1FMyprBPnGopwtT8O1OxNs2zuZ2Scqgg0cz10PbQUIDAMuDZMEdC98H3TMwef4frS0uNMDwXWehwWjhuHUH++qvLpgv5V+o9g+F90TcP8ZzREMcgPjbkbQ/DtzsTbNs7mbQEoyqEgyjL9PPxrwZCceb9Y0gp1G4/XwVcJzII+WF7tXq+qy+hqHKdke1fimxXrP1FMS50J840AEBvJXqXuPveTbNs7kvq4qDisO2r/MVjnZrF/tDgxvqE187/mi4MciPj/4oA1Pi/wCrJ3c2zbO2iBK1CjGTM9dOmOsUbADAOIUQSNNihjw2Tu5tnamy8a1cjq0Yjzhh00+eJILCM9y59Q2zu5tnZEoC+oH5Y9dD30oqIMjiWdjIdsTubE7stm3qQFgd/ovoojzmXQy+efE6TdSCPiHLs3bE76avQliGed7p80XEGAXHFIKeZ9jv80iCE2J302s51yfN3R4rnDucP88+ddmd6KMlSS4I6i5849+KnASNMilPLTpo7M73LEYdTHyfHFboJVyOdKBk88jy5+dmbZ3ItzD2z9UBYDxWiCRppFzf69eNKRQhNibZ3M5YiXa49RxaVHyH3r/X0s9znkxPjnUWzbO4nG5D4fri+fGdA94ue41cweVx8n5UvKmv4TTkKuZFsO4fIC+kns4yOgjWN3s/KxodpPhsgwUef1UoBAHYn3tctfm42AKwKdPMfLU7MFZI++NpkaLvj6m2bZr2Dja8zL65vGHZ2JtbUUPfGrJMvk17MufelKXZmznL8xxo/foZrofelIHe5ZBkHI25qBaS+B4zkLlwGL10OfiaY9IZBof1+5kr/wBE+h4xRF1m6r8ff9Pt8UsUmK4u6kMvg7D9Xi6IMaqHzRGI0H2we6FQDVvfw8NSwPm/0byesbz1vfccUS7hWNYr+V/a0/b+1hR7L91gB0D7mgIhcmPiKflLzv3yjZB++qAAYHFDK8GnRgMnMbz173ptRSuHtuPviqFGpz/w+l307LkV68MD4nvxU4CRxp+DMXLTqYeN9NuLCw8tD3cAdDiu6gF60fxweVQNEhN9NkVbjB1fw+eLYzQHho89Ht0TnCYjvi+oIXvI3+iDtxcgiDx1c9Hs0kUC5HEsndwMzfu2B3fU8YS1c4fR1PZlV0Vo5PRsndRo570yfffjFsdMn60elSCek/fT1p4MJk1O4VHBf0H7h3oABgcZj9kLvLPozU4/Kw8MHt4pyoMkh27kM/pkPvvxtCceZ8OJ2qSUtG5++2ppEar6YfVThLmJ82uazOjI7t3SaACDjkOETmTXxQPwr4ND7Gk443q4vX/rL//EACoRAAICAQQCAQMEAwEAAAAAAAERABAgITFBYDBRYXGRsYChwfGB4fBA/9oACAECAQE/EP0nFAdQ0+Pn6wpd4Fd7fA9OBTEOD70Thf7wACFPG4K+/efUQ3MCBICOOfRuv2PeOHXJgePQU44Cx9H8d3Fv64Lf34OawfB7sD785scmngX2j3UZGyYmcneO3Zs/B/HdAoDJnylvAY47dPHx3MYAyY5HdvHQNO3Ho9kdyGgMmNR3bx06Bp3+4/D90LiIf4ofQQSgtvwOzDAGTGo7rdOgadfSwGes4YAjP4H8xG0I59mfgdlWDWOXNO3ToGmt58knFKGYpMnrn/U0nhHHHPrWeyAQJ8g5p07dOgZ/zm+AIkBE/wDKQQtb3zbjgyHAJ+whEiTz2TAgDf3Hbp26FaAPrQIkBOPH7wRye+YI47cWOdHZMCBANO3TsGzsD4E4RfvAfJ75pxxxx2jvkfqexLA2wkA07Bp2GYwI6QCkfnBxxxxxwZtgQp/k9hMXxBiCnYNOwaAwPeDTaOAxx244461S1/HnsJ/QgAQjjp2DToqAeYFbjgMcduOOErWHNx2H07A78MGkdOOnTg1heYAFOOO3HAY47cc/roH/AGnXwCShPnFOnTjgMBGB5gAG1OOOOOO3HAY47N9kTnS/HXiGhAa+YDbpxEwHzAA2oGO3HHHHHbjgMcdeixv8n/XXiCEAIWDW8BwCINLdAx2444447cBjjgGn8A9zfrptZ2gAQp0CMHvAhBHTjp0DHbjjjjjtwGHsDTdPXeWBQBMHtAhTjjp048AY7cccccdlBEBGjht1MFsgNH9wjhIb5BAECnNtuOOOOnTjjpxx2444444SBrPTL9+pAiQgRvABhvPgJrGDk9UDR6YOOOOOnTjjpxx244444wSacn31I5wAAhg8dxvSVgZoGLjgp0KccduO3HHHM/1PUmFAACyeQTrAetN7G0eTgNOO3HHHTgOGkf8AOepqU8ni4MdYAQxeDpwGnHbjjjpwGNRj/wAp6mwvwCni6UGpjt4OnAacduOOOiADMO+x+eqCofgdPF0tadvB04DTjtxxwJtiGdjqREwFzAAt+B08XQNO3g4II6cduqDYdvXUQfMAorduMQAdsnTxdA07cFuOOO3Q/wBmPB08GYBgAG2KCj6aCR58M6eLoGnbjtxxxxxqfLISSWemgjB7RBtBCRFESEzGm/nnTxdA07cduOOBFmcIjpgBO0BczREo5jJ8wPA6eLoGnbjtwbrvDPTTR/8AiJB4nTxdA08HGBE6ffCSSz2IFjxOni6Bp04MZmm7DshMeN08wacDo3QkTPZTR8jp577NB47QbHkeZtIhJOp7Sox+R9xji8ryYDtbvKMdJ9rGkZp4H4QRdt4T4H4XPbSQE5vwDse3gxB7wCeY8HmD7k2jCfNPknyQuWW93cBCPE6juwOz70gM4Ozt3Vxp4OtzuhCgLS3g4a7mBGAIKnbwLuIAnaD2m2Dt2eq7eDQCIKWLt0b7QAZUSJ7iVIM1i7JQfaiYyWSgwdGgu1Fqs1ko8HDZ7WwZrN2Sh2wkZvms3RILtqvAvATPbl7xvNRw4Eh3EAg7ZqOKzZXcQSIA58DihKHdAQgA7x5OGz3YEjaD2ix2S72AcxoS/wBWX//EACwQAAIBAgQFBAMBAQEBAAAAAAERACAhEDFAUTBBUGFxYIGRobHB0fDhcPH/2gAIAQEAAT8Q6wv/AAxerV/4cvVa9BOOPgv0GvVIHW3QoooooouCoooooqHrfNtcvUyi6u8VFFrFFFi9OW8iAuTD7JOcvE8X1y9SAPqrwUUXRlFFpAJICT2hLEdh8vMEGgQQeYMzVLgeZZa8j1EoLdUUXTlFg+Pvf3NHdG0wMFDYMfYi4/J6Av8AxF4LqqiwfD5yJ4sW0DhywGQGCgDzFPsZ/RPQV6fA6goutKLgGyvnLoEX+sd4FOEhZCh/hPMdiFBLooh46CoQvTalumvBegFS4KNFz5SHWBueZO5pUCcBCveF/sHoRv8A+DuKL0IsHCQs8uQ3JgB+YYX/AJRVFFixDPcH/vQyPTK6YovRCiaBvFVBtm7CLBU5QBgXci346IvS4HSnF6KJUNAALkmDoQF2abCLvgsFQc4Zn/lfvoq9Krpa9FAEACSSgBvtLmQCAmm/mPcfFCwWKnYf2Doy9JrpS9FgMoZxzIg+WG57y1he1qlgsOcX8pzXRiF6RXSV6M52gy+dAd0+AO3AWCgShD9UIv46Mb/+jCCw94X7vEAAIALABLhLBblxy/KE36OtEvRoDlujOL0cNLqW5+XtB6gUDIDBcJQRTIZfiG5MXRzf0aLdHXo3bvlDNLt/AQAgIASwG0cWC4TwyV+sV0cj0WB0ZdNUXQQQGSDM7IDtl/lFg4sFwbJskD5HS16JXRXF0tRRcNRRRaP9wEBZNX0O8BoBQP3visHiuAN5f76pf+Jroyi1S4rgSEnl2A2HeCLD+5O5wWKwKMWCrPZkU/A/7Wo+iEehwOiC/RFF0JRYKlfcRs35RYf7Ahg+QuXehYqOHFVOf5L5IHAUfRF6FA6KEOgrpSwUzDGUFRm4yg/2AvZg8z3JqWKjhRwMVJr2HiuZ4K4fiNS2CFqSF6DXRF0BdPNgzL1VyXIdvPaDhZ05k9zwFio4RgYsXNpCQHgW0a7UUW3kixUN3ce37GFjRLkMgdSb/wDgawXUM8oI85XAH+wEjMMyauT34SocIwMWBH0DC8QpEyw/OgbymUgw4n/keMBkNmO7+QeBEFhgaF/lf1qiPQK6GtYup55QVCb8gsP9gDOZJE9zguEsFg4RgYo0lgdwk8Y2hgEUTIAMn+xcTnk+iBw6A2/mMN4sA7xnsvXtatdU5M28xZSSGZBsO85nKOZ8yYosFwlgsHFgYASfxgLikKEMqABLtcAOwnNwZG0ezlOQF4sVHNZvzIfrVkdfA6EvR+cKGmMjDsHeI/K+5bnvg4osFwlgsHCMBnaM85niOCgRzsD7xxQK4IXuw5wVCCsBARYrEJE3g7ln9jWEddAfXV1T2vDxNMj6G5gWboAZnuYsXFFguEsFg49MEWOUzRvYDwltfxD94VZYeTCqF8byectlGCwE+8VisEVf6o/x6ZFugr0f+8owpHLuTsNzBGwbBzO53xWLiiwXCWCwIeQsj78LLCoHfccaHIn5MBQSEgz8mbOT5VLEDQBknkIcCusHcidaR1sDoKg1K6qxzKgEzv8A9ogT4AfsUrFxRYLhLBTPoQB3HkK1l3gicTZqNc3K7yYPA3Zc+TGPvBVrAB9kj2E/PrlQejtnA0ksyLmw7d4D2SEQEXBcUWC4Sn4j+O49hSLpc5kQ6C5cpO6fkwLHRmAZeTCW+eCxVajHI0W4P7ryOsgdAF4NOoursBoIwf8AmAqWIggBtwDeh4LBYLgOLBj7ghCGIySye7xNk8jCFyQCzPtTR5MBTTmIu95u8FisVUCDClDCAdwZ/XQF6YAXWlFFFFFFFFFFFFFFV9rOFf2ArNeeyBAgcgCAHihRUm9SwUcVbAQVAHIZYNZ2hW73S8nKXzzvF5M71AAu8nOG9KxWKpCsBJjyUJSzQS0z/PS4HQFpxfXqKKKW0FooooASULnK0bkBbh3gWADsMrYKlUm9SwUcVJKDOScMJuiFgmULz5TsD3yh7iQLgq+TAcG+Q+TGySWb8BYrFUDB4DTnzGGLoC9KrTi8FtWoopbUE7MgBknxA4XPvu4e85HvfBYLhG8NqVgo4qG5B3IE5E9oWeYs/YnODYrCQJ+Ybj32ixVaxWKxFtm2T54GG3pQDXi8GnFtUotWW8aBknaDYrqhk7d+8Wd/qhYKhVG8NqVgp9RTlmNzLmf4opAhtEPHvgsFiq1isVCSI0XzchCkMzZMk9sSH0Aj0mAunqKW1hbZICZ3Zkt2wmWfgYKhYKhVG8NqgRIAk7QA3cmXcjvGAAbBgqFgsVwliC3kCDkGT90rXm/UwNetMnqFFrdu8NaJmZO5PIRSFQ0XLtsICvlx4qhYKhVG8NsE8oTRC7S8doGcGID3MV7xUKhYLFVKhQCUydyAgxc9sBYPikxa9ekBeDSi8AWmUWufuILEBuJb+3abMEn9wf5gsHiqFgqFT4EKMKovk5QS/iCDEMCF8gosVQqFgsVUqEgMtnI5e5jqPpADXgLSi8FtMugM0E65Z9huYH8NhzJ3J3wWCweKqVCwF+cAJKF/Ev57ky5D5IABAADtOfahYqhULBYqpYBFGzuQGZhWH2ZYcBerVpU4LaVS3QCmyAQwgnkO0HhJZYULBYPFYrFUHEUpdENhBlsncx9r4KpYqhVLFVKbbbjfke4zxa3AMNtcR08B68aRQBaRRdAAJAASSUgOe0AOcI0fcgQAACwAsnapYLB4rFYebRGXo4G9kuZvqgtCDZS3ILBYqpYqhYrFYqkb9m3J5AdzCctSGw5DwBwg9Gi2uXSV0Eh1UAyYDzIGuO7uYduWCqWCweKxQiF2l/R2l0ZuNCxWKqWKoNsVisVijt3i3yAYrHZ7cMw21xHosXg0i0i6BbexyhBvZ2DcnaBVDWRfDsm9/qhVLBYOMQXyzlzSN7JcyPbACCB4l+QAqWKxVSxWJDhtisVisDkgI88Hn7IT4YSVxJOZ4hD9Fga4BaRPRqAdBb+xZB8xkAyl3+doqlX7RXhpFKX5LtMqydzHtQqlisVUsViQ4bYrFYl0KLIADMwhSBbnJy9zz4y1x6YLa0X0icAWiWveHi/tM5EkPhugsPIAL+SeZxVSpKICfEvRHklwYu8DoQbDBVKpYrFVLFYkOG2KxU5E7QYLlZGZ5T9hLjHXEdLGuAWkAWiWtAcUbB+6y5xgGcdg+Y5CBwImQApVfbntM31ubS/OeyDLAMTzyioVSqWKxXBWJDhtisWthu5hz8BDfiRIuTvoF6IA1ovpE9EtUA40SIbQWxNcVAMmH8xJL/1MSyA8cHLPA8vYIddI7QHbJ3MBWWVKoVSqWKxVKoWJDhtiozAw+Z2HeZtDNWHloR1x6ULa0NGnAFoVqPaNEgtSbQAsVkYBuTygsYDhw57bBAEf+YKk2ihlELsJcDT7l5R3jAggAPE8YKpUKpVLFYqlULEhw2wMASYAGSSgIZ38Dk3340a1pHSRrhowF0cXgDicDmO8bApf+g3gMYK/mLMn9UrE4jF2EuYDuS9ETg5AA2Ai2tisVUqFUqliuAqFiQ48+0QqRGbj+0SOdtGfQwGtWjT0VtKA4Ap44ABJtd5LnEawDMs77CAwykgoWBRELsHLoHml5MnACEB4UzzyoWKxVSoXEWKwVSoWJiNKPdd8MrYMyRN4Q4lo1rSPQo0YC0K0icBZwW4HvZWhmvXIkwSgdh3F+43zt+aQGQzcEMSGIIdhCjmIq1isVUqFSq1isFUqPMECNkZ8oLaF0GMnIAcgBsMsSHozrTf0ItGnoQOILiPe2BIHOZ5T/CKItZGNAuE/o3ArMAxghmi8bCPJL4qXNwn4oVaxWKqVCpUXBWCqWL+zGcydh3loC7Pb80pelgNaNEoAtAA+GbW5zOq8ZPAGcGDKQbtLZn2RFZDCCAhBsQGT8w42e4/JhOFZ8IyzJf8AwGPiZk9C2wGEnYzoA+5GvaHiYDePH8IStSLAjyOGCVNnuQCZ9jgqrG5HBUKtYrFVKhcNULBVKGk2PIADnCA55YDZfuGoh6NegxbWC+jb0ItwVN+rQXk5DzAhaFigA+X4UyDS1Alcycye8CsUAc8s6Fi80Lk75RPEaWj5g5j5hEkrJ35wfuH0xk38D+obZ237Tmufit7i2t14fTxVKnsDiqFwliqlQqVUqFgqQ/yxBADeXDn25HN2mav9ZVpaI60j0EGjAWgA4KiVFAEhHYch5UALIAkD3cwmPNnP4iqVJXKw8RidIWzJ3IyhgdcoQO/8uHJgCiCEZ+qSPRIY/wAXBIgIIBBscVQ7aIsVQqlQsVUuCqlQsFiRjADJJsBvDmJ4B2bYGD4B88A6M29AjWjRJ6ADgj+YEsltApG3ItgTv9BP9kIsVUqr2AKXOA25sk88vdAiLBLgV/mzhBBRtP48Sjyt+Y2hABjzsE/NCxYfEMFiqFUqFiqliqlUqFgoQs5aGAkqn3tu8z5DgkOJaIPQIGsF9GAtALcAZaolkjygurCrgn2bnnDcXJ7YrFVKvzeIMcIuj4DDgwKNnwH9G882xGQEwkchH7vSsEH3OKxVCqVCxVSxVSqVCnJu3PtAgxA3MN78mHPhnRHWn0AGiT0AHALOFAGSTyECSObM8c7nufaNgApeKViqlwBfqTAe20tR1yvdLnD1TRog7EGMe0V8OUbPMRIqlQE25oWKoVSoWKqWKqVSx32HOLPAP9q9zPN7viEPRm2sI9ADRDTm0ybpi/QfqZ558oqliqlwCBZACBYjB542DmPuOgG5x9jCZkBKsUD/ACFkYPiIcVPkQJpWK4SoWKqWKqVShIDZSuXCEvEt8+5t3nfnm+Mlog6+OnKALjgcDLePLl+1EwGAVAyAxVSxVS4CgMJENl428wEAlyl/0EDQi8Q3BB/mCoQDtUsViq1QsVUsVUqSQAyQBuTaLGPmL8QQhd1vxyHoj18axaJvTinCBFyWQilA5BEmZ/C8UqpYqpcBTe68DKELcJIFvLTx/MUWAYhuoofatYrFVqhYqpYqpYj8mScgA3jYxNi3ANvygHuPz2hvoEtEbdeA1g0Q44FZBGftAHxpCFk3DxHuzxFiqlwFgSgF/ULkBLzE/wA4oKG5EAQXaKtYrFVqhYqpYqpQK+WKAd4YcqOQo5nt2nJF5b4njnRBrCOvDQqALTNlB+8f/p8CDVARO7mT5MVSrWKqXAWAAUDMwY6boGcIjOxGY2iL3GKrWKxVaoXBWKpGzpkfQHM9oV0kPM/NPblPH5oI45D0R9Vm+OBwEhPwhhTJHcJiVSrWKqXAWBytBpAgzG8KAEBK7oVaxWKrVCwVaxWBsnzguqCF7QOZhmly1nc7909lpVoTrDfoI1i0Q44tV7QYCSFAC5cSEU1BHMI+EPahVKtYqpcBYcs4AKCKlVqpVqhYKtYkKG+RR1/k9hDpbwsNsH758AjjtaI264BrBogFotu8bKFzBY5lZ4+cpyxKbB5yH3CtRc4e0MvZP9tFQqlWsVUuAsVxFgqFWqFguBbcdu8IODQYHud3aOGK3jnl47ag6IPTAaFPjgRH6c23MID1Fy8AM40ZEZyjsIt7qMZvj6f9l0Itb4BLXQVCoVS4SqXAWKoXAWCoVaoWCqNjOSb7QoPDY4EuwczCYTFmS3J4Z4xD0R1h6ALdNHHMQAQABJPtAwPSyUgbpAJv2h0BYtDPOZPzAtRBqBTc5n3M5m0e/AVCxNgzPBB98FUqFxliqFwlQq1QsFj/AGNFadACBSnEAoftkmYyXjiEcdLQnWH0aAuHv2gL/wBnBI+EB0HuVosgZE2V3Bb4gUGhzBfdCiQUvfLBcJQ2iWc82hqJuWPzDQsBTAfIEt7gIAXa7+oakF1iwBb98VUqFSuCsVQq1iqFWqFgorQYdFhXPsP8EBDsCWgvyM8s++sOhOsI62L6rmo/rOGYIgDB7nIQUKh2j2IsB8mAQBzEn7Inw+8ERghACAltoqFQs3Zbz3HzAHlD7McEA9zD0YRADHsxhFkCgWHuQMaYFyl3wAP3HNyyQVI2DiZE/rh9Qw0RzuMfk87mHmcykzGrn8YAKFUqFSuIqFWsVQq1QovuGQo0T7d+z8zv30QDYDkIc9aemm/Ww0KrR2PxAk5kCCPsIIfRc7V23hVEXWcWyBn8AqC9pyAQW0VCiihtzzhIZ28whHGZE/cNS/8AMAhypk4/tnDJ3mPgWngWwB9QnOWbRLN8/N/mC5DbPasgZYk/2KVUqFSuAqFQq1iqFWsRhBmSIKOr9hfDuPeXekHEtz3wN+ORxiHojb0sNC3R7wBkDfKJnei0fyGfYGA/VG63vme0Ag6swMO5XPuY7EJjahZQgjMKC8OAPmEA+Z/3jQkGEJE7k+cfu6Pd0ZkHYK+RhYb5iPqBCopZlhPzHZCw2EPz5pBmsgVloNt6iqVCpXAUWKoVaxVCrXcfMzXCkQew5k9heFerITvFy8CdrLkhlQbcY36AHWhrBoRN5+doZGFegfNrQWKOf8C+oDIG8PvC8AAAAsAEF/rRLOI2tFZ5jtDbOA2AtERDaTQbafqL1mQfBcwrNbj7Gp46cRImzTEp+TL8y5bb/nDsrCKl+m/sVSqVCpXEVCrWKoVPOCAJWzWbnYQdJLRaDvkN++c93ZMjKkFrUtCetDpf+yguQN8oYHiBh/UK8zAB8Yt9wyLOX0mUQCyaAAAeBaEKyIEOxLmQACF4n6KxcIEIjzPywQk5ZkjeDH3BVfL8MJJhMfHkDH4QQqLHMl8mPa0LsrKDjc1AEKwIhJhHMP8AhgqlUqFSuAqFQq1iqFiRBAMk5ARxlBCWb8zDNibIveu7WnQnWHXDpQYRDZpFYmI5oDsN+6gyxvcCexPyTAg6N36kyYV3R2FoVNmWEX4DhI8i3tBcD6njVVD6CbiZOI/N47u73n8rHGA4AksbNzJAf1iqlUqFSuAuAq1iqCO78QGjCQ2TyDnC9xAPuEx+BEBzDgEOc1xjxjoTrDrh0kgGOUsPhBhYgCAOVyJh99hcPpTumlF4ZM2z+Zy/fEA41x4A0eP3hfh0KpVKhUrgLFUqtYrBFx0iI/IXL7nJAosDYOXDI4w8Y6E6w64D0SC4BA5Qc7gSvyYqFUqlQqVwFiqVWsFa5A8yzpQABGKEuLfpIZoYJcSd3xLDxiOMemnrIX6dk4BjwDIdgRBRQoZEDB+4qFUqlQqVwFiqVWQveAqLIvceQEKW4ckB7cz3M9vKPFB6wemnXF6JAIcECgMI3UH3YKhVKpUKlcBYqlUKCD41A7k5RjKJeQvD9mGtW2hLuePk1gh9NOuA6YWs5rhO2AC4Sld3AL3xVCqVSoVK4CxVKw+PmFQKQXL7x2EIwvJfQjvu7n4nydBk4xv1s+ihvWDN8Jgfux7fQmHFTEHMEZ4qhVKpUKlcBYqjsSAe8HiNiPIMJWQW/C/swiWWU8g89Fk9EnXC3TAC4w4wvwvf/sKRj7pkhu8fihcJVKhUrgLFYK6YcyVA07uZchCAtl+vKOfkwhvfR5PRJHpgOMLcMxmHAibDm/NvcwgjlahYqtVLgrgLDk5mj5U9hufEAhPMJdkOQhWoMoST3PPS5PRL9YiPEwjMHlDWEgUzCuT5sfBpWKrVSxVS4Cj7NgLpH+EHDpXxeHIP83Fm9MQx6JPWQ141V4ZYOTb/AOwPftO/I5GlYqtVLFVKu8hbK4NkPdQibsSbk99QSvRJ6yOsgkARYjIjOD/LANwftqWKrVSxVSqIBCAJWIPMQxgMbybl7HUZPRJ1wvqwdC9aC+I1TrEZn/EBbKYbBqWKrVSxVSqvqKRGSZPbOs20OTjG3Ga6afU7JxOVoUXR2QPm3IH8wXyvUsVWqliqlSGIYKyIOYgNg8k5ly/VRaE7LWD0064tWL9OycUWIIsQWEcoEdoAnKFz5EVnUsVWqliqlSlxJGgczJ/L+qj02PTTrhqxbRN8YX4x2XGayHFwR+u0bEYAM3HZuO8Ge3BVaqWKqVAIxAj8lu9ioU8WK5EctMTK4xcY9NOuHTRxi41h45ZHIsuYQ5jtDqgMFH4HMd4AznSqFxViqlj784EKWO9v2oeiOb4x4x0J1h1w6aOMOMCjoCrjbkbHPcEDABACm545jvOVi6VQqlWsVUsSgZYoXJWN+2dB0JK454x0J1h1w1g0I4w4+Y0HMQkMg5kOYhkhwJLj+QfcWXelUKpVrFVLAV0qBsjAegDgciSOD0RIa0l6E6w64awaEcYccmNCxAT2IEfjnNyNQX7QhFG1KoVSrWKqWA1QmBbk/r3GB0Vx4xt0AnrQ1g0IK44vxiWiBIIIJBBdrLv5lqXAMkA77IOglgCPaC+RFCoVSrWKqUujsuw+fvB6JqEs8YugG/pYHoBcfMaIWgLYAmP2OR7i8IXViMAT9nuolnZ5TMrusVQqlwlUImkr/BcCEEEg5jRWB8c8Zrppt1sW0TfGHHGWjcBICSIyXKZJYBeF/jOCwqF4OOxaPzAQQCMjzxVCqVSoVJAA3Cse4iCBDc7rfWiuPbjnjH0aF+mjWgrSOKE3zyyO0Xsyzc+17PYiIyMk1eciPgwDIW0+ZH6meUJDOw3j/KxVSqVCpygWNvcfwNCbQlnjG3HPTS9GgVx3xwXpHihy/wDsGRRzAPzAgAwAFqFs8vaHQBgR4ifBg7JfEPsHFQIHkAB+53sQTEIWf5hCztPCMUW144L5Xii/NKoVAKWIN2DT9joSb8cuOS9CdYegFrB0AcclBfVC3IfESyTHaCQMLTfowCAjsQz+Bg5XR2j7WUbAPYEfVSL9QBzL4MT/APYyMvnczBEQpychzegCZu5gPipULERMCTB2BsfzoCVCWeOeM1oidYegDWA6JvjDQDTPjh6tc+YyqlQsB1eAvcEHQbOObcc6I364NYLaIcd8cFRvTvBcMJoEOzuUPoDBVKhQZ8A2AOXNxyVCWeOXHJfrwFccaAalx4KsvYiCuZJUOKCH4GwWKqVA7wBB9+OA6A8Zrpxt0IX6c3xxfjgqAsPVuOOOOOOGKQwZgAsB96VUsQz8v3OMStA+OdETrC6EWsB0Q44K0BI3y6Fz8gMlpC8iyalUsCu7G+3FNoS9AeOQ9Eb6w9CGsFtECtAL6DYegBENgHlX9gQRxBEAByUVSqUZt19+KW0D47UfTj0IdPb44K0AKMb1yllYd8XAbh7HsG+KqVSjXcdv+8M2hbaE8c+rgdEAtA9ACo3rQOGQBf7Z5QOla4ABAChVKkNyya3JHDshvoHoCXoifQAvrBbRON8caEFRvVgGvzgmQgogQAR7A7DIYKhVKgxgL29kn8cIlRvPQnjtaM31j6IXTxoHoQVAWHqVtfL3lhHmo3u2Z2i/2+K4SxM8Uo/8Z8ElRvPQvQEvp56INaDogVG+ONECj2jenF4dFErKB2/wIS7kkmlYqtYOo91inAEqN56Fw8drRk+nhbRjQPRAqN6U5RkADJPJbyxxKz2d33TIBcq1iq1GQXYWK4/ZNZIEbz0R0BD6ebelQVoBHogVABgvoQGIUYVg5DcnkPMzj0iDLzTfufqXJso/734KxVX6n1uMWD6pNozKG+iegaj6eXRnrQdG3oBBfReIEjfGF8pzUJ8rJAfJ7lCCaqsGTfciWQ5vzw1iqRjyCQPMCX2owK5JoJULaN6Eh6MnWnow1otowVG9ACtICokF+HzUa/IZirNEyb7TKtZQJ/jHuz3gKSt4xXDWKoEIRnzIufR/IxWAl6M2h0DUfTzbpD6gAtC9IoCEBdVk3afXkwdNhA4n4EAFQ2ZjwsPciChWwoYEbZB9wIAAAMgrD2wVC4axWIAh8qET6g2hARtKS9CS9GTrS6QNaDo3G9C9LcZP2ECZ7qC5UdnmE4QkBLYBwwWQEwAvzFr9oK55ADHiz7hqB0WQHcKt2JMyYjaP0I0RsIqFQuGsVEYvE5LYbj5QWnnSvQtdRPSB1EFa8gK06JeIQf1Qh/on/wBJBljSfI9nv3CqnVlX3L8BHsoc5+ZlmkIgAOECAECJIvhwQChsP1H/APIxzdKoVC4x0CwAHkHLqirtcZ+ydM9C1CXoyfUgOkb1x+TNsz0PMzzEIG2H35M25zkjeNZX+qFwFQqFwliFMgpG+b6aZ6Il9RfSn1EFRvRC/DIyLmxEGE3Y4zusQfBY9sFQqVwFQqFwlh4C0ByT8aV6JrSE649KGuB0gK0QYj4bHi95nkF4N/cx54KhUrgKhULhBUB42AzMMwSeE8gKA+NI9E1CX6dF/Qgj4R1iBICuQTyCR7wSFw8yDGKoVK4CoVC4PynAE0R/jKPRvRkvSErXPpha4HSON6N8JYwsiuQ2P8z84qhUrgKhULgP9bADnaDyAH76JR6NrSm+uPTBrwXpAVG9G4uAaAPA5EHb6MBe3m4hcoVC4qoVCqCoDZGyG8dcMmS2+ge+iejahL0hOuNunPXC2lBUb0b4IEsMTIMFH4PaAgASYIYIyI3oVCoXBVCoVIRQDg4lkZg8EZfe/RDaEvqZdOGvB0oK0riqQHvYwXfBUJWfMw/c8BULgqhULFG9soc1IkDNmfAtoHpTfSk689PF/RLrFFucuCD/AK0sRvz+4Nwd4SAUc8VSqFwVQqFgpa6RsULD5XzDwkvAvM8VR9LJWvfUAVrwdK9O6j/LeE5ov77wWZxtgcwciP8A46FSqFwVQqFLMBkjxD2J/HGememN9eeovXgvSvUOkbygdYNmwcj7QLKmL8HY0KlULgqhY8nyhD+FF2FsFd8/JPCWD6aTr31Ia8W0z1LoLilmnMfRAGgscg7Ecj2j2xVKoXBVCwADJ2gI+oP6jPvwnqHH1U9SEF9eDpnHqXgo5gFl3+u78x94sYLaHI/R5ExjfFUqhcFUItQ7x6cjmMe6HAceoaj05OvNuqF0AF9RccMHAXz2xFZACGfcXMfdCpVC4KxJIwjDmVhDMEtjmeZqerJenJ6AWeqDoAtp3HrBplFkLcbeIdtEDCP+bvlBQCZDBG4Iz9oSsFSqFwVEb9s5cgAQmRLP4EWDj1htqCV0B9WfQAdQ4L6sdxbZwvlw5F3PkfqCQpDDb/zk5mbYKlULgrsLgXnZPcl+IRybS5Ilkx68305tDf0uL9AB1AtrTnFZAh8cu0LjDYCzv+4QK1bDh9Tn+4qVQuAdohCMkWB3X5Nurm0JfQH1gugvqvw4OCgs/clj7wPepABLfnm9jg2oMDh/z3iNKoVRLySKc+wQ+k8YFws+Lv57a56kl9BPWBBfoL1Dj1uRYb8xi12AyZjI/ECIUGiBH3f8QaJ0DmBuVxFl3njniqFQvbzAhroKxeXVz6C+tAroQL6vz55LOZdbjiHuIMsXpa+N/lw0li5KXsLkZNpsxD8TPKMPOKhYhGLuKeR9s/aGUEjsyRZOseqfQj1t9BFoC9S49eh7t7RpShiBGRtzih+xZLst4MHMb6RYywzaQGuR8zvpYQfWADnOJQ2BJKAzgD3zVkf/AI/HVn0J9cHQhaAvVvoGWVpt2MysdhnwJbD7RuV2EfuBQN6J+pEDooFwjHzd9RMDB5CfgGFHJJCWafOHPe71T1b6E4euvoQtM+v+GPeH5Gxm3Nal6wldDPXh0MFax9cetcN+hP0A+hgwF6x4Pqz1z6GofQL6GLdAfUnr30R+gh0S8fQX0x9BfRH6EfRX6JfQ30U9B//Z";

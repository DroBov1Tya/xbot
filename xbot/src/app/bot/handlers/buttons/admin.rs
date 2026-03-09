use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup};

pub fn admin_menu() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback("🎫 Создать ваучер", "admin_voucher_create")],
        vec![Btn::callback("📊 Статистика", "admin_stats")],
        vec![
            Btn::callback("🏠 Меню", "back_to_menu"),
            Btn::callback("❌ Удалить", "delete"),
        ],
    ])
}

pub fn admin_voucher_duration() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            Btn::callback("🧖 1 день", "admin_voucher_new 1"),
            Btn::callback("📅 1 неделя", "admin_voucher_new 7"),
        ],
        vec![
            Btn::callback("⏳ 1 месяц", "admin_voucher_new 30"),
            Btn::callback("🕰 6 месяцев", "admin_voucher_new 180"),
        ],
        vec![Btn::callback("🌍 1 год", "admin_voucher_new 365")],
        vec![Btn::callback("🔙 Назад", "admin_menu")],
    ])
}

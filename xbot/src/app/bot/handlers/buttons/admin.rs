use teloxide::types::{InlineKeyboardButton as Btn, InlineKeyboardMarkup};

pub fn admin_menu() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![Btn::callback("🎫 Создать ваучер", "admin_voucher_create")],
        vec![Btn::callback("📊 Статистика", "admin_stats")],
        vec![
            Btn::callback("← В меню", "back_to_menu"),
            Btn::callback("✕ Закрыть", "delete"),
        ],
    ])
}

pub fn admin_voucher_duration() -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![
            Btn::callback("1 день", "admin_voucher_new:1"),
            Btn::callback("7 дней", "admin_voucher_new:7"),
        ],
        vec![
            Btn::callback("30 дней", "admin_voucher_new:30"),
            Btn::callback("180 дней", "admin_voucher_new:180"),
        ],
        vec![Btn::callback("365 дней", "admin_voucher_new:365")],
        vec![Btn::callback("← Назад", "admin_menu")],
    ])
}

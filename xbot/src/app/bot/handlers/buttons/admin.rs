use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};

pub fn admin(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🎫 Создать ваучер", format!("admin_voucher_menu"));
    let btn2 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));
    let btn3 = InlineKeyboardButton::callback("❌ Delete", format!("delete"));
    InlineKeyboardMarkup::new(vec![vec![btn1], vec![btn2], vec![btn3]])
}

pub fn admin_create_voucher(_tgid: i64) -> InlineKeyboardMarkup {
    let btn1 = InlineKeyboardButton::callback("🧖 1 Day", format!("admin_create_voucher oneday"));
    let btn2 = InlineKeyboardButton::callback("📅 1 Week", format!("admin_create_voucher week"));
    let btn3 = InlineKeyboardButton::callback("⏳ 1 Month", format!("admin_create_voucher month"));
    let btn4 = InlineKeyboardButton::callback("🕰️ 6 Months", format!("admin_create_voucher six"));
    let btn5 = InlineKeyboardButton::callback("🌍 1 Year", format!("admin_create_voucher year"));
    let btn6 = InlineKeyboardButton::callback("🏠 Menu", format!("back_to_menu"));
    InlineKeyboardMarkup::new(vec![
        vec![btn1, btn2],
        vec![btn3, btn4],
        vec![btn5],
        vec![btn6],
    ])
}

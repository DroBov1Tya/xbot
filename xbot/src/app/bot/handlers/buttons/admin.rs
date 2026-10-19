use teloxide::types::InlineKeyboardMarkup;

use super::cb;
use crate::app::bot::callback::{Callback, VOUCHER_DAYS};
use crate::app::bot::utils::text;
use crate::app::domain::Lang;

pub fn admin_menu(lang: Lang) -> InlineKeyboardMarkup {
    InlineKeyboardMarkup::new(vec![
        vec![cb(
            lang.pick("🎫 Создать ваучер", "🎫 Create voucher"),
            Callback::AdminVoucherCreate,
        )],
        vec![
            cb(
                lang.pick("← В меню", "← Back to Menu"),
                Callback::BackToMenu,
            ),
            cb(lang.pick("✕ Закрыть", "✕ Close"), Callback::Delete),
        ],
    ])
}

pub fn admin_voucher_duration(lang: Lang) -> InlineKeyboardMarkup {
    let mut rows: Vec<_> = VOUCHER_DAYS
        .chunks(2)
        .map(|pair| {
            pair.iter()
                .map(|days| {
                    cb(
                        text::plan_label(lang, *days),
                        Callback::AdminVoucherNew(*days),
                    )
                })
                .collect()
        })
        .collect();
    rows.push(vec![cb(
        lang.pick("← Назад", "← Back"),
        Callback::AdminMenu,
    )]);
    InlineKeyboardMarkup::new(rows)
}

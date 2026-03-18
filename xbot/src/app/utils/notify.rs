use sqlx::PgPool;
use std::sync::Arc;
use teloxide::Bot;
use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup};
use tokio::sync::mpsc::{self, Receiver, Sender};
use tracing::error;

use crate::app::database::user;

#[derive(Debug)]
pub struct PaymentNotification {
    pub tg_id: i64,
    pub plan_name: i32,
    pub expire_at: String,
    pub subscription_url: String,
    pub referrer_tg_id: Option<i64>,
}

pub fn create_channel() -> (Sender<PaymentNotification>, Receiver<PaymentNotification>) {
    mpsc::channel(100)
}

pub fn spawn_notification_worker(
    bot: Bot,
    pool: Arc<PgPool>,
    mut rx: Receiver<PaymentNotification>,
) {
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            handle_payment_notification(&bot, &pool, event).await;
        }
    });
}

async fn handle_payment_notification(bot: &Bot, pool: &PgPool, event: PaymentNotification) {
    let lang = user::get_user_language(event.tg_id, pool)
        .await
        .unwrap_or_else(|_| "ru".to_string());

    let (text, btn) = if lang == "ru" {
        (
            format!(
                "✅ Оплата прошла успешно!\n\n\
                 📦 План: {}\n\
                 📅 Подписка активна до: {}\n\n\
                 Ваша ссылка для подключения 👇",
                event.plan_name, event.expire_at
            ),
            "🔗 Подключиться",
        )
    } else {
        (
            format!(
                "✅ Payment successful!\n\n\
                 📦 Plan: {}\n\
                 📅 Active until: {}\n\n\
                 Your connection link 👇",
                event.plan_name, event.expire_at
            ),
            "🔗 Connect",
        )
    };

    let keyboard = InlineKeyboardMarkup::new(vec![vec![InlineKeyboardButton::url(
        btn,
        event.subscription_url.parse().unwrap(),
    )]]);

    if let Err(e) = bot
        .send_message(ChatId(event.tg_id), text)
        .reply_markup(keyboard)
        .await
    {
        error!("❌ Уведомление tgid={} err={}", event.tg_id, e);
    }

    if let Some(referrer_id) = event.referrer_tg_id {
        let ref_lang = user::get_user_language(referrer_id, pool)
            .await
            .unwrap_or_else(|_| "ru".to_string());

        let ref_text = if ref_lang == "ru" {
            "🎉 По вашей реферальной ссылке оформили подписку!\nВам начислены бонусные дни."
        } else {
            "🎉 Someone subscribed using your referral link!\nBonus days have been added."
        };

        if let Err(e) = bot.send_message(ChatId(referrer_id), ref_text).await {
            error!("❌ Уведомление рефереру tgid={} err={}", referrer_id, e);
        }
    }
}

use sqlx::PgPool;
use std::sync::Arc;
use teloxide::Bot;
use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup, ParseMode};
use tokio::sync::mpsc::{self, Receiver, Sender};
use tracing::error;

use crate::app::database::{bot as db_bot, user};

#[derive(Debug)]
pub struct PaymentNotification {
    pub tg_id: i64,
    pub bot_uuid: String,
    pub plan_name: i32,
    pub expire_at: String,
    pub subscription_url: String,
    pub referrer_tg_id: Option<i64>,
}

pub fn create_channel() -> (Sender<PaymentNotification>, Receiver<PaymentNotification>) {
    mpsc::channel(100)
}

pub fn spawn_notification_worker(
    _bot: Bot, // больше не используется напрямую
    pool: Arc<PgPool>,
    mut rx: Receiver<PaymentNotification>,
) {
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            handle_payment_notification(&pool, event).await;
        }
    });
}

async fn handle_payment_notification(pool: &PgPool, event: PaymentNotification) {
    let token = match db_bot::get_token_by_uuid(&event.bot_uuid, pool).await {
        Some(t) => t,
        None => {
            error!(
                "❌ bot token not found for bot_uuid={}, skipping notification tg_id={}",
                event.bot_uuid, event.tg_id
            );
            return;
        }
    };

    let bot = Bot::new(token);

    let lang = user::get_user_language(event.tg_id, pool)
        .await
        .unwrap_or_else(|_| "ru".to_string());

    let (text, btn) = if lang == "ru" {
        (
            format!(
                "✅ <b>Оплата прошла успешно!</b>\n\n\
                 📦 План: <b>{}</b>\n\
                 📅 Активна до: <b>{}</b>\n\n\
                 Ваша ссылка для подключения 👇",
                event.plan_name, event.expire_at
            ),
            "🔗 Подключиться",
        )
    } else {
        (
            format!(
                "✅ <b>Payment successful!</b>\n\n\
                 📦 Plan: <b>{}</b>\n\
                 📅 Active until: <b>{}</b>\n\n\
                 Your connection link 👇",
                event.plan_name, event.expire_at
            ),
            "🔗 Connect",
        )
    };

    let keyboard = InlineKeyboardMarkup::new(vec![vec![InlineKeyboardButton::url(
        btn,
        match event.subscription_url.parse() {
            Ok(url) => url,
            Err(e) => {
                error!(
                    "❌ invalid subscription_url tg_id={} err={}",
                    event.tg_id, e
                );
                return;
            }
        },
    )]]);

    if let Err(e) = bot
        .send_message(ChatId(event.tg_id), &text)
        .parse_mode(ParseMode::Html)
        .reply_markup(keyboard)
        .await
    {
        error!("❌ Уведомление tg_id={} bot_uuid={} err={}", event.tg_id, event.bot_uuid, e);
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

        if let Err(e) = bot
            .send_message(ChatId(referrer_id), ref_text)
            .await
        {
            error!("❌ Уведомление рефереру tg_id={} err={}", referrer_id, e);
        }
    }
}

use sqlx::PgPool;
use std::sync::Arc;
use teloxide::Bot;
use teloxide::RequestError;
use teloxide::prelude::*;
use teloxide::types::InputFile;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup, ParseMode};
use tokio::sync::mpsc::{self, Receiver, Sender};
use tokio::time::{Duration, sleep};
use tracing::error;

use crate::app::bot::handlers::buttons::payment::stars_done;
use crate::app::bot::utils::text;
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
    _bot: Bot,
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

    let image_filename = match event.plan_name {
        1 | 2 | 3 | 4 => format!("{}.jpg", event.plan_name),
        _ => "1.jpg".to_string(),
    };

    let photo_path = format!("./images/{}", image_filename);

    let mut attempts = 0;
    loop {
        let photo = InputFile::file(photo_path.clone());

        match bot
            .send_photo(ChatId(event.tg_id), photo)
            .caption(text::cryptobot_done(
                lang.as_str(),
                event.plan_name.clone(),
                event.expire_at.clone(),
            ))
            .parse_mode(ParseMode::Html)
            .reply_markup(stars_done(lang.as_str(), event.subscription_url.as_str()))
            .await
        {
            Ok(_) => {
                break;
            }
            Err(e) => {
                attempts += 1;
                error!(
                    "❌ Ошибка отправки фото tg_id={} (попытка {}): {}",
                    event.tg_id, attempts, e
                );

                if let RequestError::Api(api_err) = &e {
                    error!(
                        "🛑 API Telegram вернул ошибку: {:?}. Прерываем повторы.",
                        api_err
                    );
                    break;
                }

                if attempts >= 15 {
                    error!(
                        "🛑 Достигнут лимит попыток отправки для tg_id={}",
                        event.tg_id
                    );
                    break;
                }

                sleep(Duration::from_secs(5)).await;
            }
        }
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

        let mut ref_attempts = 0;
        loop {
            match bot.send_message(ChatId(referrer_id), ref_text).await {
                Ok(_) => break,
                Err(e) => {
                    ref_attempts += 1;
                    error!(
                        "❌ Ошибка рефереру tg_id={} (попытка {}): {}",
                        referrer_id, ref_attempts, e
                    );

                    if let RequestError::Api(_) = &e {
                        break;
                    }
                    if ref_attempts >= 15 {
                        break;
                    }
                    sleep(Duration::from_secs(5)).await;
                }
            }
        }
    }
}

use chrono::Utc;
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

use crate::app::bot::utils::text;
use crate::app::database::{bot as db_bot, user};
use crate::app::services::bot_service;
use crate::config::cfg;

#[derive(Debug)]
pub struct PaymentNotification {
    pub tg_id: i64,
    pub bot_uuid: String,
    pub plan_id: i32,
    pub duration_days: i32,
    pub expire_at: String,
    pub subscription_url: String,
    pub referrer_tg_id: Option<i64>,
}

pub fn create_channel() -> (Sender<PaymentNotification>, Receiver<PaymentNotification>) {
    mpsc::channel(100)
}

/// One worker for all bots: each notification is sent by the bot the user paid in.
pub fn spawn_notification_worker(pool: Arc<PgPool>, mut rx: Receiver<PaymentNotification>) {
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            handle_payment_notification(&pool, event).await;
        }
    });
}

fn plan_image(plan_id: i32) -> String {
    let file = match plan_id {
        1..=4 => format!("{}.jpg", plan_id),
        _ => "1.jpg".to_string(),
    };
    format!("./images/{}", file)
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

    let caption = text::payment_done(
        &lang,
        event.duration_days,
        &event.expire_at,
        &event.subscription_url,
    );

    let mut attempts = 0;
    loop {
        let mut request = bot
            .send_photo(
                ChatId(event.tg_id),
                InputFile::file(plan_image(event.plan_id)),
            )
            .caption(caption.clone())
            .parse_mode(ParseMode::Html);
        if let Some(keyboard) = payment_done_keyboard(&lang, &event.subscription_url) {
            request = request.reply_markup(keyboard);
        }

        match request.await {
            Ok(_) => break,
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

        let ref_text = text::referral_reward_credited(&ref_lang, cfg().referral_bonus_days);

        let mut ref_attempts = 0;
        loop {
            match bot
                .send_message(ChatId(referrer_id), ref_text.clone())
                .await
            {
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

/// The "Connect VPN" button is skipped when the panel returned a non-URL link.
fn payment_done_keyboard(lang: &str, subscription_url: &str) -> Option<InlineKeyboardMarkup> {
    let url = url::Url::parse(subscription_url).ok()?;
    let label = if lang == "ru" {
        "🔗 Подключить VPN"
    } else {
        "🔗 Connect VPN"
    };
    Some(InlineKeyboardMarkup::new(vec![
        vec![InlineKeyboardButton::url(label, url)],
        vec![InlineKeyboardButton::callback(
            if lang == "ru" {
                "← В меню"
            } else {
                "← Back to Menu"
            },
            "menu",
        )],
    ]))
}

pub async fn notify_subscription(pool: &PgPool, bot_uuid: &str) -> Vec<i64> {
    let users: Vec<i64> = bot_service::get_bot_users(pool, bot_uuid)
        .await
        .unwrap_or_default();

    let bot_token = match db_bot::get_token_by_uuid(bot_uuid, pool).await {
        Some(t) => t,
        None => {
            error!(
                "notify_subscription: token not found for bot_uuid={}",
                bot_uuid
            );
            return users;
        }
    };

    let bot = Bot::new(bot_token);

    for user_id in &users {
        let expires_at = match user::get_user_subscription_info(*user_id, pool).await {
            Ok(Some(dt)) => dt,
            _ => continue,
        };

        let now = Utc::now();
        let days_remaining = (expires_at - now).num_days();

        if days_remaining < 0 {
            continue;
        }

        let lang = user::get_user_language(*user_id, pool)
            .await
            .unwrap_or_else(|_| "ru".to_string());

        let text = if days_remaining <= 1 {
            match lang.as_str() {
                "ru" => "⚠️ <b>Подписка истекает сегодня!</b>\n\n\
                     Продлите её, чтобы не потерять доступ к VPN.\n\
                     Нажмите 💳 Оплатить VPN в меню."
                    .to_string(),
                _ => "⚠️ <b>Your subscription expires today!</b>\n\n\
                     Renew now to keep your VPN access.\n\
                     Tap 💳 Buy VPN in the menu."
                    .to_string(),
            }
        } else if days_remaining < 7 {
            match lang.as_str() {
                "ru" => format!(
                    "⏳ <b>Подписка истекает через {} дн.</b>\n\n\
                     Не забудьте продлить — подписка не отключается сама,\n\
                     но доступ может прерваться.\n\n\
                     Нажмите 💳 Оплатить VPN в меню.",
                    days_remaining
                ),
                _ => format!(
                    "⏳ <b>Your subscription expires in {} days</b>\n\n\
                     Don't forget to renew, or your access may be interrupted.\n\n\
                     Tap 💳 Buy VPN in the menu.",
                    days_remaining
                ),
            }
        } else {
            continue;
        };

        let _ = bot
            .send_message(ChatId(*user_id), text)
            .parse_mode(ParseMode::Html)
            .await;
    }

    users
}

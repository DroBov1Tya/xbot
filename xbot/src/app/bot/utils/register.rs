use anyhow::Result;
use std::sync::Arc;
use teloxide::prelude::*;
use teloxide::types::{CallbackQuery, ChatId, Message, MessageId};
use tracing::error;

use crate::app::bot::runner::AppState;
use crate::app::services::user_service;

#[derive(Debug, Clone)]
pub struct TelegramUser {
    pub tg_id: i64,
    pub chat_id: ChatId,
    pub username: Option<String>,
    pub full_name: String,
    pub language: String,
}

pub struct CallbackContext {
    pub user: TelegramUser,
    pub message_id: MessageId,
}

pub async fn resolve_callback(
    query: &CallbackQuery,
    state: &Arc<AppState>,
) -> Option<CallbackContext> {
    let msg = query.message.as_ref()?;
    let chat_id = msg.chat().id;
    let message_id = msg.id();

    // Identity always comes from the sender, never from the chat the button lives in.
    let from = &query.from;
    let tg_id = from.id.0 as i64;
    let username = from.username.clone();
    let full_name = format!(
        "{} {}",
        from.first_name,
        from.last_name.as_deref().unwrap_or("")
    )
    .trim()
    .to_string();

    let mut user = ensure_and_load(tg_id, username, full_name, state).await?;
    user.chat_id = chat_id;

    Some(CallbackContext { user, message_id })
}

pub async fn resolve_message(msg: &Message, state: &Arc<AppState>) -> Option<TelegramUser> {
    let from = msg.from.as_ref()?;

    let tg_id = from.id.0 as i64;
    let username = from.username.clone();
    let full_name = format!(
        "{} {}",
        from.first_name,
        from.last_name.as_deref().unwrap_or("")
    )
    .trim()
    .to_string();

    ensure_and_load(tg_id, username, full_name, state).await
}

async fn ensure_and_load(
    tg_id: i64,
    username: Option<String>,
    full_name: String,
    state: &Arc<AppState>,
) -> Option<TelegramUser> {
    let mut user = TelegramUser {
        tg_id,
        chat_id: ChatId(tg_id),
        username,
        full_name,
        language: "en".to_string(),
    };

    match user_service::get_user_id(tg_id, &state.pool).await {
        Ok(false) | Err(_) => {
            if let Err(e) =
                user_service::user_create(&user, &state.pool, state.bot_info.bot_uuid.clone()).await
            {
                error!("❌ Создание пользователя, tg_id: {}, Ошибка: {}", tg_id, e);
            }
        }
        Ok(true) => {}
    }

    user.language = match user_service::get_user_language(tg_id, &state.pool).await {
        Ok(lang) => lang,
        Err(e) => {
            error!("❌ Получение языка, tg_id: {}, Ошибка: {}", tg_id, e);
            return None;
        }
    };

    Some(user)
}

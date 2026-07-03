use base64::{Engine, engine::general_purpose};
use std::sync::Arc;
use teloxide::net::Download;
use teloxide::types::Recipient;
use teloxide::{
    prelude::*,
    types::{InputFile, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::MyBot;
use crate::app::bot::runner::{AppState, HandlerResult, MyDialogue, State};
use crate::app::bot::utils::{register::resolve_message, text};
use crate::app::services::bot_service;

pub async fn handle_awaiting_logo(
    bot: MyBot,
    dialogue: MyDialogue,
    msg: Message,
    state: Arc<AppState>,
) -> HandlerResult {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;

    let owner_uuid = &state.bot_info.owner_uid.as_deref().unwrap();

    if !bot_service::check_bot_ownership(pool, bot_uuid, owner_uuid).await? {
        return Ok(());
    }

    let photos = msg.photo();
    let photo = match photos.and_then(|p| p.last()) {
        Some(p) => p,
        None => {
            return Err(anyhow::anyhow!("No photo found in message"));
        }
    };

    let file = bot.get_file(photo.file.id.clone()).await?;
    let mut buf = Vec::new();
    bot.download_file(&file.path, &mut buf).await?;

    let photo_base64 = general_purpose::STANDARD.encode(&buf);

    if let Err(e) = bot_service::save_bot_logo(pool, &bot_uuid, photo_base64.as_str()).await {
        error!("Failed to save logo: {}", e);
        bot.send_message(msg.chat.id, "❌ Произошла ошибка при сохранении герба.")
            .await?;
        dialogue.update(State::Idle).await?;
    } else {
        bot.send_message(msg.chat.id, "✅ Герб филиала успешно обновлён!")
            .await?;
    }

    dialogue.update(State::Idle).await?;
    Ok(())
}

pub async fn handle_awaiting_start_text(
    bot: MyBot,
    dialogue: MyDialogue,
    msg: Message,
    state: Arc<AppState>,
) -> HandlerResult {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let bot_owner = &state.bot_info.owner_uid.as_deref().unwrap();

    if !bot_service::check_bot_ownership(pool, bot_uuid, bot_owner).await? {
        return Ok(());
    }

    let text = match msg.text() {
        Some(t) if !t.trim().is_empty() => t.trim().to_string(),
        _ => {
            bot.send_message(msg.chat.id, text::start_text(lang))
                .await?;
            return Ok(());
        }
    };

    if let Err(e) = bot_service::save_bot_start_text(pool, &bot_uuid, &text).await {
        error!("Failed to save start text: {}", e);
        bot.send_message(msg.chat.id, "❌ Ошибка при сохранении текста.")
            .await?;
    } else {
        bot.send_message(
            msg.chat.id,
            "✅ Текст приветствия (/start) успешно обновлён!",
        )
        .await?;
    }

    dialogue.update(State::Idle).await?;
    Ok(())
}

pub async fn handle_awaiting_broadcast(
    bot: MyBot,
    dialogue: MyDialogue,
    msg: Message,
    state: Arc<AppState>,
) -> HandlerResult {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let lang = user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let bot_owner = state.bot_info.owner_uid.as_deref().unwrap_or("");

    if !bot_service::check_bot_ownership(pool, bot_uuid, bot_owner).await? {
        return Ok(());
    }

    let bot_users = bot_service::get_bot_users(pool, bot_uuid).await?;
    if bot_users.is_empty() {
        bot.send_message(msg.chat.id, text::bot_broadcast(lang))
            .await?;
        dialogue.update(State::Idle).await?;
        return Ok(());
    }

    let total = bot_users.len();

    let start_message = bot
        .send_message(msg.chat.id, text::starting_bot_broadcast(lang, total))
        .await?;

    dialogue.update(State::Idle).await?;

    let bot_clone = bot.clone();
    let bot_uuid_clone = bot_uuid.clone();
    let lang_clone = lang.to_string();

    tokio::spawn(async move {
        let mut success = 0;
        let mut failed = 0;

        for (i, tg_id) in bot_users.into_iter().enumerate() {
            let recipient = Recipient::from(ChatId(tg_id));

            match bot_clone.copy_message(recipient, msg.chat.id, msg.id).await {
                Ok(_) => success += 1,
                Err(e) => {
                    failed += 1;
                    tracing::warn!("Failed to send broadcast to user {}: {}", tg_id, e);
                }
            }

            if i < total - 1 {
                tokio::time::sleep(tokio::time::Duration::from_millis(400)).await;
            }
        }

        tracing::info!(
            "Broadcast completed for bot {}. Total: {}, Success: {}, Failed: {}",
            bot_uuid_clone,
            total,
            success,
            failed
        );

        let _ = bot_clone
            .delete_message(start_message.chat.id, start_message.id)
            .await;

        let _ = bot_clone
            .send_message(
                msg.chat.id,
                text::broadcast_completed(&lang_clone, success, failed, total),
            )
            .await;
    });

    Ok(())
}

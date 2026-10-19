use base64::{Engine, engine::general_purpose};
use std::sync::Arc;
use teloxide::net::Download;
use teloxide::prelude::*;
use teloxide::types::{ParseMode, Recipient};
use tracing::{error, info, warn};

use crate::app::bot::runner::MyBot;
use crate::app::bot::runner::{AppState, HandlerResult, MyDialogue, State};
use crate::app::bot::utils::register::TelegramUser;
use crate::app::bot::utils::{register::resolve_message, text};
use crate::app::services::bot_service;

/// Telegram caption limit; the start text is shown as a photo caption.
const MAX_START_TEXT_CHARS: usize = 1024;

// ─── Guard ────────────────────────────────────────────────────────────────────

/// Resolves the sender and re-checks management rights: the dialogue state alone
/// is not proof of authorization. Denied senders are returned to `Idle`.
async fn manager(
    bot: &MyBot,
    dialogue: &MyDialogue,
    msg: &Message,
    state: &Arc<AppState>,
) -> anyhow::Result<Option<TelegramUser>> {
    let Some(user) = resolve_message(msg, state).await else {
        return Ok(None);
    };

    let allowed = match bot_service::can_manage_bot(
        &state.pool,
        &state.bot_info.bot_uuid,
        user.tg_id,
    )
    .await
    {
        Ok(allowed) => allowed,
        Err(e) => {
            error!("can_manage_bot tg_id={} err={}", user.tg_id, e);
            false
        }
    };

    if !allowed {
        warn!(
            "⛔ Bot management denied, tg_id={} bot_uuid={}",
            user.tg_id, state.bot_info.bot_uuid
        );
        dialogue.update(State::Idle).await?;
        bot.send_message(user.chat_id, text::access_denied(&user.language))
            .await?;
        return Ok(None);
    }

    Ok(Some(user))
}

// ─── Logo ─────────────────────────────────────────────────────────────────────

pub async fn handle_awaiting_logo(
    bot: MyBot,
    dialogue: MyDialogue,
    msg: Message,
    state: Arc<AppState>,
) -> HandlerResult {
    let Some(user) = manager(&bot, &dialogue, &msg, &state).await? else {
        return Ok(());
    };
    let lang = user.language.as_str();

    let Some(photo) = msg.photo().and_then(|p| p.last()) else {
        bot.send_message(user.chat_id, text::change_bot_logo(lang))
            .await?;
        return Ok(());
    };

    let file = bot.get_file(photo.file.id.clone()).await?;
    let mut buf = Vec::new();
    bot.download_file(&file.path, &mut buf).await?;

    let photo_base64 = general_purpose::STANDARD.encode(&buf);

    match bot_service::save_bot_logo(&state.pool, &state.bot_info.bot_uuid, &photo_base64).await {
        Ok(()) => {
            info!("🖼 Логотип обновлён, bot_uuid={}", state.bot_info.bot_uuid);
            bot.send_message(user.chat_id, text::logo_updated(lang))
                .await?;
        }
        Err(e) => {
            error!("Failed to save logo: {}", e);
            bot.send_message(user.chat_id, text::generic_error(lang))
                .await?;
        }
    }

    dialogue.update(State::Idle).await?;
    Ok(())
}

// ─── Start text ───────────────────────────────────────────────────────────────

pub async fn handle_awaiting_start_text(
    bot: MyBot,
    dialogue: MyDialogue,
    msg: Message,
    state: Arc<AppState>,
) -> HandlerResult {
    let Some(user) = manager(&bot, &dialogue, &msg, &state).await? else {
        return Ok(());
    };
    let lang = user.language.as_str();

    let new_text = match msg.text().map(str::trim) {
        Some(t) if !t.is_empty() && t.chars().count() <= MAX_START_TEXT_CHARS => t.to_string(),
        _ => {
            bot.send_message(user.chat_id, text::start_text(lang))
                .await?;
            return Ok(());
        }
    };

    // The text is rendered with HTML parse mode in the main menu. Sending a preview
    // first lets Telegram validate the markup, so a broken text never reaches users.
    if let Err(e) = bot
        .send_message(user.chat_id, new_text.clone())
        .parse_mode(ParseMode::Html)
        .await
    {
        warn!("start text rejected by Telegram: {}", e);
        bot.send_message(user.chat_id, text::start_text_invalid(lang))
            .await?;
        return Ok(());
    }

    match bot_service::save_bot_start_text(&state.pool, &state.bot_info.bot_uuid, &new_text).await {
        Ok(()) => {
            bot.send_message(user.chat_id, text::start_text_updated(lang))
                .await?;
        }
        Err(e) => {
            error!("Failed to save start text: {}", e);
            bot.send_message(user.chat_id, text::generic_error(lang))
                .await?;
        }
    }

    dialogue.update(State::Idle).await?;
    Ok(())
}

// ─── Broadcast ────────────────────────────────────────────────────────────────

pub async fn handle_awaiting_broadcast(
    bot: MyBot,
    dialogue: MyDialogue,
    msg: Message,
    state: Arc<AppState>,
) -> HandlerResult {
    let Some(user) = manager(&bot, &dialogue, &msg, &state).await? else {
        return Ok(());
    };
    let lang = user.language.as_str();
    let bot_uuid = state.bot_info.bot_uuid.clone();

    dialogue.update(State::Idle).await?;

    let bot_users = bot_service::get_bot_users(&state.pool, &bot_uuid).await?;
    if bot_users.is_empty() {
        bot.send_message(user.chat_id, text::bot_broadcast(lang))
            .await?;
        return Ok(());
    }

    let total = bot_users.len();
    let start_message = bot
        .send_message(user.chat_id, text::starting_bot_broadcast(lang, total))
        .await?;

    info!(
        "📢 Рассылка запущена, bot_uuid={} tg_id={} получателей={}",
        bot_uuid, user.tg_id, total
    );

    let lang = lang.to_string();

    tokio::spawn(async move {
        let mut success = 0;
        let mut failed = 0;

        for (i, tg_id) in bot_users.into_iter().enumerate() {
            match bot
                .copy_message(Recipient::from(ChatId(tg_id)), msg.chat.id, msg.id)
                .await
            {
                Ok(_) => success += 1,
                Err(e) => {
                    failed += 1;
                    warn!("Failed to send broadcast to user {}: {}", tg_id, e);
                }
            }

            if i + 1 < total {
                tokio::time::sleep(tokio::time::Duration::from_millis(400)).await;
            }
        }

        info!(
            "Broadcast completed for bot {}. Total: {}, Success: {}, Failed: {}",
            bot_uuid, total, success, failed
        );

        let _ = bot
            .delete_message(start_message.chat.id, start_message.id)
            .await;

        let _ = bot
            .send_message(
                user.chat_id,
                text::broadcast_completed(&lang, success, failed, total),
            )
            .parse_mode(ParseMode::Html)
            .await;
    });

    Ok(())
}

use std::sync::Arc;

use teloxide::prelude::*;
use teloxide::types::{ParseMode, Recipient};
use tracing::{error, info, warn};

use crate::app::bot::runner::{AppState, HandlerResult, MyBot, MyDialogue, State};
use crate::app::bot::utils::register::TelegramUser;
use crate::app::bot::utils::{register::resolve_message, text};
use crate::app::database::bot as db_bot;
use crate::app::services::bot_service;

/// Telegram caption limit; the start text is shown as a photo caption.
const MAX_START_TEXT_CHARS: usize = 1024;

/// Pause between broadcast messages, on top of the per-bot throttle.
const BROADCAST_GAP: std::time::Duration = std::time::Duration::from_millis(400);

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
        dialogue.update(State::Idle).await?;
        return Ok(None);
    };

    let allowed =
        match bot_service::can_manage_bot(&state.ctx, state.bot_info.bot_uuid, user.tg_id).await {
            Ok(allowed) => allowed,
            Err(e) => {
                error!("can_manage_bot tg_id={} err={:#}", user.tg_id, e);
                false
            }
        };

    if !allowed {
        warn!(
            "⛔ Bot management denied, tg_id={} bot_uuid={}",
            user.tg_id, state.bot_info.bot_uuid
        );
        dialogue.update(State::Idle).await?;
        bot.send_message(user.chat_id, text::access_denied(user.lang))
            .await?;
        return Ok(None);
    }

    Ok(Some(user))
}

// ─── Logo ─────────────────────────────────────────────────────────────────────

/// Only the Telegram file id is stored: the image stays on Telegram's servers.
pub async fn handle_awaiting_logo(
    bot: MyBot,
    dialogue: MyDialogue,
    msg: Message,
    state: Arc<AppState>,
) -> HandlerResult {
    let Some(user) = manager(&bot, &dialogue, &msg, &state).await? else {
        return Ok(());
    };
    let lang = user.lang;

    let Some(photo) = msg.photo().and_then(|sizes| sizes.last()) else {
        bot.send_message(user.chat_id, text::change_bot_logo(lang))
            .await?;
        return Ok(());
    };

    db_bot::set_logo_file_id(state.bot_info.bot_uuid, &photo.file.id.0, &state.ctx.pool).await?;
    info!("🖼 Логотип обновлён, bot_uuid={}", state.bot_info.bot_uuid);

    bot.send_message(user.chat_id, text::logo_updated(lang))
        .await?;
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
    let lang = user.lang;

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

    db_bot::set_start_text(state.bot_info.bot_uuid, &new_text, &state.ctx.pool).await?;
    bot.send_message(user.chat_id, text::start_text_updated(lang))
        .await?;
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
    let lang = user.lang;
    let bot_uuid = state.bot_info.bot_uuid;

    dialogue.update(State::Idle).await?;

    let recipients = db_bot::user_tg_ids(bot_uuid, &state.ctx.pool).await?;
    if recipients.is_empty() {
        bot.send_message(user.chat_id, text::bot_broadcast(lang))
            .await?;
        return Ok(());
    }

    let total = recipients.len();
    let start_message = bot
        .send_message(user.chat_id, text::starting_bot_broadcast(lang, total))
        .await?;

    info!(
        "📢 Рассылка запущена, bot_uuid={} tg_id={} получателей={}",
        bot_uuid, user.tg_id, total
    );

    tokio::spawn(async move {
        let mut success = 0;
        let mut failed = 0;

        for (i, tg_id) in recipients.into_iter().enumerate() {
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
                tokio::time::sleep(BROADCAST_GAP).await;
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
                text::broadcast_completed(lang, success, failed, total),
            )
            .parse_mode(ParseMode::Html)
            .await;
    });

    Ok(())
}

//! Screens built around the bot's logo: the photo is sent by Telegram file id once
//! known, so the image is uploaded once per bot instead of on every /menu.

use std::sync::Arc;

use anyhow::Result;
use teloxide::prelude::*;
use teloxide::types::{ChatId, InlineKeyboardMarkup, InputFile, MessageId, ParseMode};
use tracing::{error, warn};

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::{AppState, MyBot};
use crate::app::bot::utils::register::TelegramUser;
use crate::app::bot::utils::text;
use crate::app::database::bot::{self, Branding};

const DEFAULT_LOGO: &[u8] = include_bytes!("../../../../assets/logo.jpg");

fn logo_bytes(branding: &Branding) -> InputFile {
    let bytes = branding
        .logo
        .clone()
        .unwrap_or_else(|| DEFAULT_LOGO.to_vec());
    InputFile::memory(bytes).file_name("logo.jpg")
}

/// Sends a photo screen with the bot's logo and caches the uploaded file id.
pub async fn send_logo_screen(
    bot: &MyBot,
    state: &Arc<AppState>,
    chat_id: ChatId,
    caption: String,
    markup: InlineKeyboardMarkup,
) -> Result<()> {
    let branding = bot::get_branding(state.bot_info.bot_uuid, &state.ctx.pool).await?;
    send_with_branding(bot, state, chat_id, &branding, caption, markup).await
}

async fn send_with_branding(
    bot: &MyBot,
    state: &Arc<AppState>,
    chat_id: ChatId,
    branding: &Branding,
    caption: String,
    markup: InlineKeyboardMarkup,
) -> Result<()> {
    let send = |photo: InputFile| {
        bot.send_photo(chat_id, photo)
            .caption(caption.clone())
            .parse_mode(ParseMode::Html)
            .reply_markup(markup.clone())
    };

    if let Some(file_id) = &branding.logo_file_id {
        match send(InputFile::file_id(file_id.clone().into())).await {
            Ok(_) => return Ok(()),
            // A file id from another token is useless; upload again below.
            Err(e) => warn!(
                "cached logo rejected bot_uuid={}: {}",
                state.bot_info.bot_uuid, e
            ),
        }
    }

    let sent = send(logo_bytes(branding)).await?;
    if let Some(photo) = sent.photo().and_then(|sizes| sizes.last())
        && let Err(e) =
            bot::set_logo_file_id(state.bot_info.bot_uuid, &photo.file.id.0, &state.ctx.pool).await
    {
        error!(
            "❌ set_logo_file_id bot_uuid={} err={:#}",
            state.bot_info.bot_uuid, e
        );
    }
    Ok(())
}

// ─── Main menu ────────────────────────────────────────────────────────────────

fn main_menu_parts(
    state: &Arc<AppState>,
    user: &TelegramUser,
    branding: &Branding,
) -> (String, InlineKeyboardMarkup) {
    let config = &state.ctx.config;
    if !user.tos_accepted {
        return (
            text::tos(user.lang),
            menu::tos_accept(user.lang, config.tos_url.clone()),
        );
    }

    let caption = branding
        .start_text
        .clone()
        .unwrap_or_else(|| text::menu(user.lang, &state.bot_info.bot_name));
    let is_owner = state.bot_info.owner_id == Some(user.user_id);

    (
        caption,
        menu::main_menu(
            user.lang,
            user.trial_used,
            is_owner,
            config.trial_days,
            state.webapp_url(),
        ),
    )
}

/// Sends the main menu as a new message (or the terms of service, if not accepted).
pub async fn send_main_menu(bot: &MyBot, state: &Arc<AppState>, user: &TelegramUser) -> Result<()> {
    let branding = bot::get_branding(state.bot_info.bot_uuid, &state.ctx.pool).await?;
    let (caption, markup) = main_menu_parts(state, user, &branding);
    send_with_branding(bot, state, user.chat_id, &branding, caption, markup).await
}

/// Turns an existing photo message into the main menu.
pub async fn edit_main_menu(
    bot: &MyBot,
    state: &Arc<AppState>,
    user: &TelegramUser,
    message_id: MessageId,
) -> Result<()> {
    let branding = bot::get_branding(state.bot_info.bot_uuid, &state.ctx.pool).await?;
    let (caption, markup) = main_menu_parts(state, user, &branding);
    bot.edit_message_caption(user.chat_id, message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;
    Ok(())
}

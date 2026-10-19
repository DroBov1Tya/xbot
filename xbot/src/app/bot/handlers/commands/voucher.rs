use base64::{Engine, engine::general_purpose};
use std::sync::Arc;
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
use crate::app::services::vouchers_service::{self, Redeem};

async fn decode_logo(state: Arc<AppState>) -> anyhow::Result<Vec<u8>> {
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let bot_settings = bot_service::get_bot_settings(pool, bot_uuid).await?;

    let bytes = if let Some(base64_str) = bot_settings.bot_logo_base64 {
        general_purpose::STANDARD.decode(base64_str)?
    } else {
        general_purpose::STANDARD.decode(text::STONERIDER_LOGO)?
    };

    Ok(bytes)
}

pub async fn receive_voucher(
    bot: MyBot,
    msg: Message,
    state: Arc<AppState>,
    dialogue: MyDialogue,
) -> HandlerResult {
    let Some(user) = resolve_message(&msg, &state).await else {
        dialogue.update(State::Idle).await?;
        return Ok(());
    };

    let lang = user.language.as_str();

    let code = match msg.text().map(str::trim) {
        Some(t) if !t.is_empty() && t.len() <= 64 => t.to_string(),
        _ => {
            bot.send_message(user.chat_id, text::voucher_invalid(lang))
                .await?;
            dialogue.update(State::Idle).await?;
            return Ok(());
        }
    };

    match vouchers_service::redeem(user.tg_id, &code, &state.pool).await {
        Ok(Redeem::Activated(result)) => {
            let expires = result.expire_at.format("%d.%m.%Y").to_string();

            bot.send_message(user.chat_id, text::voucher_activated(lang, &expires))
                .parse_mode(ParseMode::Html)
                .await?;

            bot.send_photo(
                user.chat_id,
                InputFile::memory(decode_logo(state.clone()).await?),
            )
            .caption(text::help(lang))
            .parse_mode(ParseMode::Html)
            .reply_markup(menu::back(lang))
            .await?;
        }
        Ok(Redeem::Unavailable) => {
            bot.send_message(user.chat_id, text::voucher_expired(lang))
                .await?;
        }
        Ok(Redeem::Invalid) => {
            bot.send_message(user.chat_id, text::voucher_invalid(lang))
                .await?;
        }
        Err(e) => {
            error!("redeem voucher tg_id={} err={:#}", user.tg_id, e);
            bot.send_message(user.chat_id, text::generic_error(lang))
                .await?;
        }
    }

    dialogue.update(State::Idle).await?;
    Ok(())
}

use anyhow::{Error, Result};
use base64::{Engine, engine::general_purpose};
use std::sync::Arc;
use teloxide::{
    prelude::*,
    types::{BotCommand, BotCommandScope, InputFile, ParseMode},
};
use tracing::{error, info, warn};

use crate::app::bot::handlers::buttons::{admin, menu};
use crate::app::bot::runner::MyBot;
use crate::app::bot::runner::{AppState, HandlerResult, MyDialogue, State};
use crate::app::bot::utils::{register::resolve_message, text};
use crate::app::database::{referrals, user as db};
use crate::app::services::{bot_service, user_service};

// ─── Helpers ──────────────────────────────────────────────────────────────────

async fn decode_logo(state: Arc<AppState>) -> Result<Vec<u8>> {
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

// ─── Commands ─────────────────────────────────────────────────────────────────

pub async fn set_commands(bot: &MyBot) -> anyhow::Result<()> {
    bot.set_my_commands(vec![
        BotCommand::new("start", "Start interacting with the bot"),
        BotCommand::new("menu", "Display the menu"),
        BotCommand::new("voucher", "Activate a voucher"),
        BotCommand::new("help", "Get help on using the bot"),
    ])
    .scope(BotCommandScope::Default)
    .await?;
    Ok(())
}

pub async fn handle_start(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let args = msg
        .text()
        .and_then(|t| t.strip_prefix("/start "))
        .unwrap_or("");

    if let Some(referrer_tg_id) = args
        .strip_prefix("ref_")
        .and_then(|s| s.parse::<i64>().ok())
    {
        let _ = referrals::create_referral(referrer_tg_id, user.tg_id, &state.pool).await;
    }

    bot.send_photo(
        user.chat_id,
        InputFile::memory(decode_logo(state.clone()).await?),
    )
    .caption(text::language())
    .parse_mode(ParseMode::Html)
    .reply_markup(menu::choose_language())
    .await?;

    Ok(())
}

pub async fn handle_menu(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let bot_settings = bot_service::get_bot_settings(pool, bot_uuid).await?;
    let user_info = match db::get_user_info(user.tg_id, &state.pool).await {
        Ok(Some(info)) => info,
        Ok(None) => return Err(anyhow::anyhow!("User not found in DB")),
        Err(e) => return Err(e.into()),
    };

    if !user_info.tos_accepted {
        bot.send_message(user.chat_id, text::tos(lang))
            .parse_mode(ParseMode::Html)
            .reply_markup(menu::tos_accept(lang))
            .await?;
        return Ok(());
    }

    let trial_used = user_info.trial_used;
    let is_owner = state.is_owner(&user_info.uuid);

    let caption = bot_settings
        .start_text
        .as_deref()
        .map(str::to_owned)
        .unwrap_or_else(|| text::menu(lang, &state.bot_info.bot_name));

    bot.send_photo(
        user.chat_id,
        InputFile::memory(decode_logo(state.clone()).await?),
    )
    .caption(caption)
    .parse_mode(ParseMode::Html)
    .reply_markup(menu::main_menu(lang, trial_used, is_owner))
    .await?;

    Ok(())
}

pub async fn handle_help(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.language.as_str();

    bot.send_message(user.chat_id, text::help(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::back(lang))
        .await?;

    Ok(())
}

pub async fn handle_admin(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    match user_service::is_admin(user.tg_id, &state.pool).await {
        Ok(true) => {}
        Ok(false) => return Ok(()),
        Err(e) => {
            error!("admin check tg_id={} err={}", user.tg_id, e);
            return Ok(());
        }
    }

    bot.send_photo(
        user.chat_id,
        InputFile::memory(decode_logo(state.clone()).await?),
    )
    .caption(text::admin_menu(&user.language))
    .parse_mode(ParseMode::Html)
    .reply_markup(admin::admin_menu())
    .await?;

    Ok(())
}

pub async fn create_bot(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let lang = user.language.as_str();

    // The owner of this bot decides whether users may open their own copies.
    if !bot_service::select_multiple_bot(&state.pool, &state.bot_info.bot_uuid).await? {
        bot.send_message(user.chat_id, text::create_bot_disabled(lang))
            .await?;
        return Ok(());
    }

    // The token is a secret: remove it from the chat history right away.
    let _ = bot.delete_message(msg.chat.id, msg.id).await;

    let token = msg
        .text()
        .unwrap_or("")
        .split_whitespace()
        .find(|part| !part.starts_with('/') && !part.starts_with('@'))
        .unwrap_or("");

    if !looks_like_bot_token(token) {
        bot.send_message(user.chat_id, text::create_bot_usage(lang))
            .parse_mode(ParseMode::Html)
            .await?;
        return Ok(());
    }

    let Some(user_info) = db::get_user_info(user.tg_id, &state.pool).await? else {
        return Ok(());
    };

    match bot_service::register_new_bot(&state.pool, token, &user_info.uuid).await {
        Ok(bot_name) => {
            info!(
                "🤖 Новый бот @{} зарегистрирован, owner tg_id={}",
                bot_name, user.tg_id
            );
            bot.send_message(user.chat_id, text::create_bot_done(lang, &bot_name))
                .await?;
        }
        Err(e) => {
            warn!("register_new_bot tg_id={} err={:#}", user.tg_id, e);
            bot.send_message(user.chat_id, text::create_bot_failed(lang))
                .await?;
        }
    }

    Ok(())
}

/// `<digits>:<35 url-safe chars>`, the shape of BotFather tokens.
fn looks_like_bot_token(token: &str) -> bool {
    let Some((id, secret)) = token.split_once(':') else {
        return false;
    };
    !id.is_empty()
        && id.len() <= 20
        && id.bytes().all(|b| b.is_ascii_digit())
        && (30..=64).contains(&secret.len())
        && secret
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub async fn handle_voucher(
    bot: MyBot,
    msg: Message,
    state: Arc<AppState>,
    dialogue: MyDialogue,
) -> HandlerResult {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.language.as_str();

    bot.send_message(
        user.chat_id,
        match lang {
            "ru" => "<b>Введите код ваучера: 🚀</b>",
            _ => "<b>Enter your voucher code: 🚀</b>",
        },
    )
    .parse_mode(ParseMode::Html)
    .await?;

    dialogue.update(State::WaitingForVoucher).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::looks_like_bot_token;

    #[test]
    fn accepts_botfather_tokens() {
        assert!(looks_like_bot_token(
            "123456789:AAH4fXk1-abcdefghijklmnopqrstuvwxyz_"
        ));
    }

    #[test]
    fn rejects_non_tokens() {
        for token in [
            "",
            "abc",
            "123456789",
            ":AAH4fXk1abcdefghijklmnopqrstuvwxyz",
            "12a:AAH4fXk1abcdefghijklmnopqrstuvwxyz",
            "123:short",
            "123:AAH4fXk1abcdefghijklmnopqrstuvwxyz<script>",
        ] {
            assert!(!looks_like_bot_token(token), "{token}");
        }
    }
}

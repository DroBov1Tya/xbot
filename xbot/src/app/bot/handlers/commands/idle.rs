use std::sync::Arc;

use anyhow::{Error, Result};
use teloxide::{
    prelude::*,
    types::{BotCommand, BotCommandScope, ParseMode},
};
use tracing::{info, warn};

use crate::app::bot::handlers::buttons::{admin, menu};
use crate::app::bot::runner::{AppState, HandlerResult, MyBot, MyDialogue, State};
use crate::app::bot::utils::{media, register::resolve_message, text};
use crate::app::database::{bot as db_bot, referrals};
use crate::app::services::bot_service;

// ─── Commands ─────────────────────────────────────────────────────────────────

pub async fn set_commands(bot: &MyBot) -> Result<()> {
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

/// `/start ref_<tg_id>` links a new user to the referrer.
fn referrer_from_start(text: &str) -> Option<i64> {
    text.split_whitespace()
        .nth(1)?
        .strip_prefix("ref_")?
        .parse()
        .ok()
}

pub async fn handle_start(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    if let Some(referrer_tg_id) = msg.text().and_then(referrer_from_start) {
        let _ = referrals::create(
            referrer_tg_id,
            user.tg_id,
            state.ctx.config.referral_bonus_days,
            &state.ctx.pool,
        )
        .await
        .inspect_err(|e| warn!("create referral err={:#}", e));
    }

    media::send_logo_screen(
        &bot,
        &state,
        user.chat_id,
        text::language(),
        menu::choose_language(),
    )
    .await?;
    Ok(())
}

pub async fn handle_menu(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    media::send_main_menu(&bot, &state, &user).await?;
    Ok(())
}

pub async fn handle_help(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let support_url = url::Url::parse(&state.ctx.config.support_url())?;
    bot.send_message(user.chat_id, text::help(user.lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_platforms(
            user.lang,
            support_url,
            state.ctx.config.tos_url.clone(),
        ))
        .await?;
    Ok(())
}

/// Non-admins get no reaction: the command does not reveal that an admin panel exists.
pub async fn handle_admin(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    if !user.is_admin {
        warn!("⛔ /admin denied, tg_id={}", user.tg_id);
        return Ok(());
    }

    media::send_logo_screen(
        &bot,
        &state,
        user.chat_id,
        text::admin_menu(user.lang),
        admin::admin_menu(user.lang),
    )
    .await?;
    Ok(())
}

pub async fn create_bot(bot: MyBot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.lang;

    // The owner of this bot decides whether users may open their own copies.
    if !db_bot::allows_clones(state.bot_info.bot_uuid, &state.ctx.pool).await? {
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

    match bot_service::register_new_bot(&state.ctx, token, user.tg_id).await {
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

/// `<digits>:<url-safe secret>`, the shape of BotFather tokens.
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

    bot.send_message(user.chat_id, text::voucher_prompt(user.lang))
        .parse_mode(ParseMode::Html)
        .await?;

    dialogue.update(State::WaitingForVoucher).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn parses_referral_start_parameter() {
        assert_eq!(referrer_from_start("/start ref_42"), Some(42));
        assert_eq!(referrer_from_start("/start"), None);
        assert_eq!(referrer_from_start("/start ref_abc"), None);
        assert_eq!(referrer_from_start("/start promo"), None);
    }
}

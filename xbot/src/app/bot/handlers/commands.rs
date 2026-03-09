use std::sync::Arc;

use anyhow::Error;
use base64::{Engine, engine::general_purpose};
use teloxide::{
    prelude::*,
    types::{BotCommand, BotCommandScope, InputFile, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::{admin, menu};
use crate::app::bot::runner::{AppState, HandlerResult, MyDialogue, State};
use crate::app::bot::utils::{register::resolve_message, text};
use crate::app::database::{user as db, referrals};
use crate::app::service::{user, voucher};

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn decode_logo() -> anyhow::Result<Vec<u8>> {
    Ok(general_purpose::STANDARD.decode(text::XENORAT_LOGO)?)
}

// ─── Commands ─────────────────────────────────────────────────────────────────

pub async fn set_commands(bot: &Bot) -> anyhow::Result<()> {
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

pub async fn handle_start(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    
    let args = msg.text()
            .and_then(|t| t.strip_prefix("/start "))
            .unwrap_or("");
    
        if let Some(referrer_tg_id) = args
            .strip_prefix("ref_")
            .and_then(|s| s.parse::<i64>().ok())
        {
            let _ = referrals::create_referral(referrer_tg_id, user.tg_id, &state.pool).await;
        }

    bot.send_photo(user.chat_id, InputFile::memory(decode_logo()?))
        .caption(text::language())
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::choose_language())
        .await?;

    Ok(())
}

pub async fn handle_menu(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.language.as_str();
    let trial_used = db::get_trial_used(user.tg_id, &state.pool).await?;

    bot.send_photo(user.chat_id, InputFile::memory(decode_logo()?))
        .caption(text::menu(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used))
        .await?;

    Ok(())
}

pub async fn handle_help(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.language.as_str();

    bot.send_message(user.chat_id, text::help(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_menu(lang))
        .await?;

    Ok(())
}

pub async fn handle_admin(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    match user::is_admin(user.tg_id, &state.pool).await {
        Ok(true) => {}
        Ok(false) => return Ok(()),
        Err(e) => {
            error!("admin check tg_id={} err={}", user.tg_id, e);
            return Ok(());
        }
    }

    bot.send_photo(user.chat_id, InputFile::memory(decode_logo()?))
        .caption(text::admin_menu())
        .parse_mode(ParseMode::Html)
        .reply_markup(admin::admin_menu())
        .await?;

    Ok(())
}

// ─── Voucher Flow ─────────────────────────────────────────────────────────────

pub async fn handle_voucher(
    bot: Bot,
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

pub async fn receive_voucher(
    bot: Bot,
    msg: Message,
    state: Arc<AppState>,
    dialogue: MyDialogue,
) -> HandlerResult {
    let Some(user) = resolve_message(&msg, &state).await else {
        dialogue.update(State::Idle).await?;
        return Ok(());
    };

    let lang = user.language.as_str();

    let code = match msg.text() {
        Some(t) => t.to_string(),
        None => {
            bot.send_message(user.chat_id, text::voucher_invalid(lang))
                .await?;
            dialogue.update(State::Idle).await?;
            return Ok(());
        }
    };

    match voucher::check_voucher_status(code.clone(), &state.pool).await {
        Ok(Some(false)) => {
            voucher::activate_voucher(user.tg_id, code.clone(), &state.pool).await?;

            let expires = match user::get_user_subscription_info(user.tg_id, &state.pool).await {
                Ok(Some(dt)) => dt.format("%d.%m.%Y").to_string(),
                Ok(None) => "—".to_string(),
                Err(e) => {
                    error!("get_subscription tg_id={} err={}", user.tg_id, e);
                    dialogue.update(State::Idle).await?;
                    return Ok(());
                }
            };

            bot.send_message(user.chat_id, text::voucher_activated(lang, &expires))
                .parse_mode(ParseMode::Html)
                .await?;

            bot.send_photo(user.chat_id, InputFile::memory(decode_logo()?))
                .caption(text::help(lang))
                .parse_mode(ParseMode::Html)
                .reply_markup(menu::help_menu(lang))
                .await?;
        }
        Ok(Some(true)) => {
            bot.send_message(user.chat_id, text::voucher_expired(lang))
                .await?;
        }
        Ok(None) => {
            bot.send_message(user.chat_id, text::voucher_invalid(lang))
                .await?;
        }
        Err(e) => {
            error!("check_voucher code={} err={}", code, e);
        }
    }

    dialogue.update(State::Idle).await?;
    Ok(())
}

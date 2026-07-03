use anyhow::{Error, Result};
use base64::{Engine, engine::general_purpose};
use std::sync::Arc;
use teloxide::{
    prelude::*,
    types::{BotCommand, BotCommandScope, InputFile, ParseMode},
};
use tracing::error;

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
    let mut is_owner = false;

    if &state.bot_info.owner_uid.as_deref().unwrap() == &user_info.uuid {
        is_owner = true
    }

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

    let text = msg.text().unwrap_or("").trim();
    let mut extracted_token = String::new();

    for part in text.split_whitespace() {
        if part.starts_with('@') {
            continue;
        }
        if part == "/createbot" {
            continue;
        }

        extracted_token = part.to_string();
        break;
    }

    let token = extracted_token.trim();
    if token.is_empty() {
        bot.send_message(
                user.chat_id,
                "❌ Вы не указали токен. Пример использования:\n<code>/createbot 12345:ABCDEF...</code>"
            )
            .parse_mode(ParseMode::Html)
            .await?;
        return Ok(());
    }

    let user_info = db::get_user_info(user.tg_id, &state.pool).await?.unwrap();

    match bot_service::register_new_bot(&state.pool, token, &user_info.uuid).await {
        Ok(bot_name) => {
            bot.send_message(
                user.chat_id,
                format!("✅ Бот @{} добавлен и скоро запустится!", bot_name),
            )
            .await?;
        }
        Err(e) => {
            bot.send_message(
                user.chat_id,
                format!("❌ Ошибка: Вероятно данный филиал уже был открыт",),
            )
            .await?;
        }
    }

    Ok(())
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

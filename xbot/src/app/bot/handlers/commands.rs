use std::sync::Arc;

use anyhow::Error;
use base64::{Engine, engine::general_purpose};
use chrono::{DateTime, Utc};
use teloxide::{
    prelude::*,
    types::{BotCommand, BotCommandScope, InputFile, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::{admin, menu};
use crate::app::bot::runner::{AppState, HandlerResult, MyDialogue, State};
use crate::app::bot::utils::register::resolve_message;
use crate::app::bot::utils::text;
use crate::app::service::{user, voucher};

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn decode_logo() -> anyhow::Result<Vec<u8>> {
    Ok(general_purpose::STANDARD.decode(text::XENORAT_LOGO)?)
}

// ─── Commands ─────────────────────────────────────────────────────────────────

pub async fn set_commands(bot: &Bot) -> anyhow::Result<()> {
    let commands = vec![
        BotCommand::new("start", "Start interacting with the bot"),
        BotCommand::new("menu", "Display the menu"),
        BotCommand::new("voucher", "Activate a voucher"),
        BotCommand::new("help", "Get help on using the bot"),
    ];

    bot.set_my_commands(commands)
        .scope(BotCommandScope::Default)
        .await?;

    Ok(())
}

pub async fn handle_start(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let photo = InputFile::memory(decode_logo()?);

    bot.send_photo(user.chat_id, photo)
        .caption(text::LANGUAGE)
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::choose_language(user.tgid))
        .await?;

    Ok(())
}

pub async fn handle_help(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let (caption, markup) = match user.language.as_str() {
        "ru" => (text::HELP_CMD_RU, menu::help_ru(user.tgid)),
        _ => (text::HELP_CMD_EN, menu::help(user.tgid)),
    };

    bot.send_message(user.chat_id, caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    Ok(())
}

pub async fn handle_menu(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let photo = InputFile::memory(decode_logo()?);

    let (caption, markup) = match user.language.as_str() {
        "ru" => (text::MENU_RU, menu::menu_ru(user.tgid)),
        _ => (text::MENU_EN, menu::menu(user.tgid)),
    };

    bot.send_photo(user.chat_id, photo)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    Ok(())
}

pub async fn handle_admin(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<(), Error> {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    match user::is_admin(user.tgid, &state.pool).await {
        Ok(true) => {}
        Ok(false) => return Ok(()),
        Err(e) => {
            error!("❌ Проверка прав, TGID: {}, Ошибка: {}", user.tgid, e);
            return Ok(());
        }
    }

    let photo = InputFile::memory(decode_logo()?);

    bot.send_photo(user.chat_id, photo)
        .caption(text::ADMIN_CREATE_VOUCHER)
        .parse_mode(ParseMode::Html)
        .reply_markup(admin::admin(user.tgid))
        .await?;

    Ok(())
}

pub async fn handle_voucher(
    bot: Bot,
    msg: Message,
    state: Arc<AppState>,
    dialogue: MyDialogue,
) -> HandlerResult {
    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let prompt = match user.language.as_str() {
        "ru" => "<b>Введите ваучер для продолжения: 🚀</b>",
        _ => "<b>Enter voucher code to continue: 🚀</b>",
    };

    bot.send_message(user.chat_id, prompt)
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

    let voucher_code = match msg.text() {
        Some(t) => t.to_string(),
        None => {
            let text = match user.language.as_str() {
                "ru" => text::INVALID_VOUCHER_RU,
                _ => text::INVALID_VOUCHER,
            };
            bot.send_message(user.chat_id, text).await?;
            dialogue.update(State::Idle).await?;
            return Ok(());
        }
    };

    match voucher::check_voucher_status(voucher_code.clone(), &state.pool).await {
        Ok(Some(false)) => {
            voucher::activate_voucher(user.tgid, voucher_code.clone(), &state.pool).await?;
        
            let formatted_date = match user::get_user_subscription_info(user.tgid, &state.pool).await {
                Ok(Some(dt)) => dt.format("%d.%m.%Y").to_string(),
                Ok(None)     => "—".to_string(),
                Err(e) => {
                    error!("❌ Получение времени подписки, TGID: {}, Ошибка: {}", user.tgid, e);
                    dialogue.update(State::Idle).await?;
                    return Ok(());
                }
            };
        
            let photo = InputFile::memory(decode_logo()?);
        
            let (success_text, help_caption, help_markup) = match user.language.as_str() {
                "ru" => (
                    text::activate_voucher_ru(formatted_date),
                    text::HELP_CMD_RU,
                    menu::help_ru(user.tgid),
                ),
                _ => (
                    text::activate_voucher_en(formatted_date),
                    text::HELP_CMD_EN,
                    menu::help(user.tgid),
                ),
            };
        
            bot.send_message(user.chat_id, success_text).await?;
            bot.send_photo(user.chat_id, photo)
                .caption(help_caption)
                .parse_mode(ParseMode::Html)
                .reply_markup(help_markup)
                .await?;
        }
        Ok(Some(true)) => {
            let text = match user.language.as_str() {
                "ru" => text::EXPIRED_VOUCHER_RU,
                _ => text::EXPIRED_VOUCHER,
            };
            bot.send_message(user.chat_id, text).await?;
        }
        Ok(None) => {
            let text = match user.language.as_str() {
                "ru" => text::INVALID_VOUCHER_RU,
                _ => text::INVALID_VOUCHER,
            };
            bot.send_message(user.chat_id, text).await?;
        }
        Err(e) => {
            error!("❌ Проверка ваучера, Код: {}, Ошибка: {}", voucher_code, e);
        }
    }

    dialogue.update(State::Idle).await?;
    Ok(())
}

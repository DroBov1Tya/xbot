use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Error, Result};
use base64::{Engine, engine::general_purpose};
use chrono::{DateTime, Utc};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InputFile, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::AppState;
use crate::app::bot::utils::register::resolve_callback;
use crate::app::bot::utils::text;
use crate::app::service::user;

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn decode_logo() -> Result<Vec<u8>> {
    Ok(general_purpose::STANDARD.decode(text::XENORAT_LOGO)?)
}

fn format_seconds_to_hms(seconds: i64) -> String {
    let h = seconds / 3600;
    let m = (seconds % 3600) / 60;
    let s = seconds % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

pub async fn open(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let photo = InputFile::memory(decode_logo()?);

    let (caption, markup) = match ctx.user.language.as_str() {
        "ru" => (text::MENU_RU, menu::menu_ru(ctx.user.tgid)),
        _ => (text::MENU_EN, menu::menu(ctx.user.tgid)),
    };

    bot.send_photo(ctx.user.chat_id, photo)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn learn_more(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let (caption, markup) = match ctx.user.language.as_str() {
        "ru" => (text::LEARN_MORE_RU, menu::back_ru(ctx.user.tgid)),
        _ => (text::LEARN_MORE_EN, menu::back(ctx.user.tgid)),
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let (caption, markup) = match ctx.user.language.as_str() {
        "ru" => (text::HELP_CMD_RU, menu::help_ru(ctx.user.tgid)),
        _ => (text::HELP_CMD_EN, menu::help(ctx.user.tgid)),
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn account(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else { return Ok(()); };

    let expires_at = user::get_user_subscription_info(ctx.user.tgid, &state.pool).await?;

    let (caption, markup) = match ctx.user.language.as_str() {
        "ru" => {
            let text = match expires_at {
                Some(dt) => text::account_menu_ru(dt.format("%d.%m.%Y").to_string()),
                None     => text::account_menu_ru("Подписка не активна".to_string()),
            };
            (text, menu::account_menu_ru(ctx.user.tgid))
        }
        _ => {
            let text = match expires_at {
                Some(dt) => text::account_menu(dt.format("%d.%m.%Y").to_string()),
                None     => text::account_menu("No active subscription".to_string()),
            };
            (text, menu::account_menu(ctx.user.tgid))
        }
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn set_language(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
    lang: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    user::set_language(ctx.user.tgid, lang.to_string(), &state.pool).await?;

    let (caption, markup) = match lang {
        "ru" => (text::MENU_RU, menu::menu_ru(ctx.user.tgid)),
        _ => (text::MENU_EN, menu::menu(ctx.user.tgid)),
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn back(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let (caption, markup) = match ctx.user.language.as_str() {
        "ru" => (text::MENU_RU, menu::menu_ru(ctx.user.tgid)),
        _ => (text::MENU_EN, menu::menu(ctx.user.tgid)),
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(markup)
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn delete(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    bot.delete_message(ctx.user.chat_id, ctx.message_id).await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

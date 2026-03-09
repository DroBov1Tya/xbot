use std::sync::Arc;

use anyhow::{Error, Result};
use base64::{Engine, engine::general_purpose};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InputFile, ParseMode},
};

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::AppState;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::user as db;
use crate::app::service::user;

// ─── Helpers ──────────────────────────────────────────────────────────────────

async fn edit_main_menu(
    bot: &Bot,
    ctx: &crate::app::bot::utils::register::CallbackContext,
    state: &Arc<AppState>,
) -> Result<()> {
    let lang = ctx.user.language.as_str();
    let trial_used = db::get_trial_used(ctx.user.tgid, &state.pool).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::menu(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used))
        .await?;

    Ok(())
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

pub async fn open(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let trial_used = db::get_trial_used(ctx.user.tgid, &state.pool).await?;

    let photo = InputFile::memory(general_purpose::STANDARD.decode(text::XENORAT_LOGO)?);

    bot.send_photo(ctx.user.chat_id, photo)
        .caption(text::menu(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn back(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    edit_main_menu(&bot, &ctx, &state).await?;
    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn account(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let expires_at = user::get_user_subscription_info(ctx.user.tgid, &state.pool).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::account(lang, expires_at))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::account_menu(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::help(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_menu(lang))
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

    let trial_used = db::get_trial_used(ctx.user.tgid, &state.pool).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::menu(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used))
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

// pub async fn referals(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
//     let Some(ctx) = resolve_callback(&query, &state).await else {
//         return Ok(());
//     };
//     let lang = ctx.user.language.as_str();

//     bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
//         .caption(text::re(lang, expires_at))
//         .parse_mode(ParseMode::Html)
//         .reply_markup(menu::account_menu(lang))
//         .await?;

//     bot.answer_callback_query(query.id).await?;
//     Ok(())
// }

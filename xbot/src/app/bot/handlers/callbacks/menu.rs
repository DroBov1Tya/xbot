use std::sync::Arc;
use anyhow::{Error, Result};
use base64::{Engine, engine::general_purpose};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InputFile, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::AppState;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{user as db, referrals};
use crate::app::service::user;

// ─── Helpers ──────────────────────────────────────────────────────────────────

async fn edit_main_menu(
    bot: &Bot,
    ctx: &crate::app::bot::utils::register::CallbackContext,
    state: &Arc<AppState>,
) -> Result<()> {
    let lang = ctx.user.language.as_str();
    let trial_used = db::get_trial_used(ctx.user.tg_id, &state.pool).await?;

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
    let trial_used = db::get_trial_used(ctx.user.tg_id, &state.pool).await?;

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

    let expires_at = user::get_user_subscription_info(ctx.user.tg_id, &state.pool).await?;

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

    user::set_language(ctx.user.tg_id, lang.to_string(), &state.pool).await?;

    let trial_used = db::get_trial_used(ctx.user.tg_id, &state.pool).await?;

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

pub async fn referrals(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let bot_me = bot.get_me().await?;
    let bot_username = bot_me.username.as_deref().unwrap_or_default();
    
    let ref_link = format!(
        "https://t.me/{}?start=ref_{}",
        bot_username,
        ctx.user.tg_id
    );

    let stats = match referrals::get_referral_stats(ctx.user.tg_id, &state.pool).await {
        Ok(s) => s,
        Err(e) => {
            error!("referrals get_stats tg_id={} err={}", ctx.user.tg_id, e);
            bot.answer_callback_query(query.id)
                .text("❌ Ошибка. Попробуйте позже.")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::referral_menu(
            lang,
            stats.ref_count,
            stats.bonus_days,
            &ref_link,
        ))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::referral_menu(lang, ctx.user.tg_id, bot_username))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}


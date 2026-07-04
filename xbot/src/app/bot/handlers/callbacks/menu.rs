use anyhow::{Error, Result};
use base64::{Engine, engine::general_purpose};
use rust_decimal::prelude::ToPrimitive;
use std::sync::Arc;
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InputFile, ParseMode},
};
use tracing::error;

use crate::app::bot::runner::AppState;
use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{referrals, user as db};
use crate::app::services::{bot_service, user_service};
use crate::app::{bot::handlers::buttons::menu, services};

// Helpers
async fn edit_main_menu(
    bot: &MyBot,
    ctx: &crate::app::bot::utils::register::CallbackContext,
    state: &Arc<AppState>,
) -> Result<()> {
    let lang = ctx.user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let bot_settings = services::bot_service::get_bot_settings(pool, bot_uuid).await?;
    let user_info = match db::get_user_info(ctx.user.tg_id, pool).await {
        Ok(Some(info)) => info,
        Ok(None) => return Err(anyhow::anyhow!("User not found in DB")),
        Err(e) => return Err(e.into()),
    };

    if !user_info.tos_accepted {
        bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
            .caption(text::tos(lang))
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

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used, is_owner))
        .await?;

    Ok(())
}

// Handlers

pub async fn open(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let user_info = match db::get_user_info(ctx.user.tg_id, &state.pool).await {
        Ok(Some(info)) => info,
        Ok(None) => return Err(anyhow::anyhow!("User not found in DB")),
        Err(e) => return Err(e.into()),
    };

    let trial_used = user_info.trial_used;
    let mut is_owner = false;

    if &state.bot_info.owner_uid.as_deref().unwrap() == &user_info.uuid {
        is_owner = true
    }

    let bot_settings = state.bot_info.get_settings();

    let photo = if let Some(base64_str) = bot_settings.bot_logo_base64 {
        use base64::{Engine as _, engine::general_purpose};
        let decoded_bytes = general_purpose::STANDARD.decode(base64_str).unwrap();
        InputFile::memory(decoded_bytes)
    } else {
        InputFile::memory(general_purpose::STANDARD.decode(text::STONERIDER_LOGO)?)
    };

    let caption = bot_settings
        .start_text
        .as_deref()
        .map(str::to_owned)
        .unwrap_or_else(|| text::menu(lang, &state.bot_info.bot_name));

    bot.send_photo(ctx.user.chat_id, photo)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used, is_owner))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn back(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    edit_main_menu(&bot, &ctx, &state).await?;
    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn account(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let expires_at = user_service::get_user_subscription_info(ctx.user.tg_id, &state.pool).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::account(lang, expires_at))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::account_menu(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_bot_info(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::create_bot_info(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::create_bot_menu(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::help(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_platforms(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help_windows(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::help_windows(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_platform_footer(
            lang,
            "https://github.com/Happ-proxy",
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help_mac(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::help_mac(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_platform_footer(
            lang,
            "https://github.com/Happ-proxy",
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help_ios(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::help_ios(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_platform_footer(
            lang,
            "https://apps.apple.com/us/app/happ-proxy-utility/id6504287215",
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn help_android(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::help_android(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::help_platform_footer(
            lang,
            "https://play.google.com/store/apps/details?id=com.happproxy&hl=en-US",
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn accept_tos(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    db::set_tos_accepted(ctx.user.tg_id, &state.pool).await?;

    let user_info = match db::get_user_info(ctx.user.tg_id, &state.pool).await {
        Ok(Some(info)) => info,
        _ => return Err(anyhow::anyhow!("User not found")),
    };

    let trial_used = user_info.trial_used;
    let mut is_owner = false;
    if &state.bot_info.owner_uid.as_deref().unwrap() == &user_info.uuid {
        is_owner = true
    }

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::welcome(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used, is_owner))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn set_language(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    lang: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    user_service::set_language(ctx.user.tg_id, lang.to_string(), &state.pool).await?;

    let user_info = match db::get_user_info(ctx.user.tg_id, &state.pool).await {
        Ok(Some(info)) => info,
        Ok(None) => return Err(anyhow::anyhow!("User not found in DB")),
        Err(e) => return Err(e.into()),
    };

    if !user_info.tos_accepted {
        bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
            .caption(text::tos(lang))
            .parse_mode(ParseMode::Html)
            .reply_markup(menu::tos_accept(lang))
            .await?;

        bot.answer_callback_query(query.id).await?;
        return Ok(());
    }

    let bot_settings = state.bot_info.get_settings();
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

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(caption)
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used, is_owner))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn delete(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    bot.delete_message(ctx.user.chat_id, ctx.message_id).await?;
    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn referrals(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let bot_me = bot.get_me().await?;
    let bot_username = bot_me.username.as_deref().unwrap_or_default();

    let ref_link = format!("https://t.me/{}?start=ref_{}", bot_username, ctx.user.tg_id);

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

    let user_info = match user_service::get_user_info(ctx.user.tg_id, &state.pool).await {
        Ok(info) => info,
        Err(e) => {
            error!("Не удалось получить пользователя {}: {}", ctx.user.tg_id, e);
            bot.answer_callback_query(query.id)
                .text("❌ Ошибка. Попробуйте позже.")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    };

    let allow_multiple_bot =
        bot_service::select_multiple_bot(&state.pool, &state.bot_info.bot_uuid)
            .await
            .unwrap_or(true);

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::referral_menu(
            lang,
            stats.ref_count,
            stats.bonus_days,
            &ref_link,
            user_info.balance.to_f64().unwrap_or(0.0),
        ))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::referral_menu(
            lang,
            ctx.user.tg_id,
            bot_username,
            allow_multiple_bot,
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

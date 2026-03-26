use anyhow::{Error, Result};
use base64::{Engine, engine::general_purpose};
use std::sync::Arc;
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InputFile, ParseMode},
};
use tracing::error;
use rust_decimal::prelude::ToPrimitive;

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::AppState;
use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{referrals, user as db};
use crate::app::services::{bot_service, user_service};

// ─── Helpers ──────────────────────────────────────────────────────────────────

async fn edit_main_menu(
    bot: &MyBot,
    ctx: &crate::app::bot::utils::register::CallbackContext,
    state: &Arc<AppState>,
) -> Result<()> {
    let lang = ctx.user.language.as_str();

    let user_info = match db::get_user_info(ctx.user.tg_id, &state.pool).await {
        Ok(Some(info)) => info,
        Ok(None) => return Err(anyhow::anyhow!("User not found in DB")),
        Err(e) => return Err(e.into()),
    };

    let trial_used = user_info.trial_used;
    let mut is_owner = false;

    if &state.bot_info.owner_uid == &user_info.uuid {
        is_owner = true
    }

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::menu(lang, &state.bot_info.bot_name))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::main_menu(lang, trial_used, is_owner))
        .await?;

    Ok(())
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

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

    if &state.bot_info.owner_uid == &user_info.uuid {
        is_owner = true
    }

    let bot_settings = state.bot_info.get_settings();

    let photo = if let Some(base64_str) = bot_settings.logo_base64 {
        use base64::{Engine as _, engine::general_purpose};
        let decoded_bytes = general_purpose::STANDARD.decode(base64_str).unwrap();
        InputFile::memory(decoded_bytes)
    } else {
        InputFile::memory(general_purpose::STANDARD.decode(text::STONERIDER_LOGO)?)
    };

    bot.send_photo(ctx.user.chat_id, photo)
        .caption(text::menu(lang, &state.bot_info.bot_name))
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

    let allow_multiple_bot =
        bot_service::select_multiple_bot(&state.pool, &state.bot_info.bot_uuid)
            .await
            .unwrap_or(true);

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::account(lang, expires_at))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::account_menu(lang, allow_multiple_bot))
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
        .reply_markup(menu::back(lang))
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

    let trial_used = user_info.trial_used;
    let mut is_owner = false;

    if &state.bot_info.owner_uid == &user_info.uuid {
        is_owner = true
    }

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::menu(lang, &state.bot_info.bot_name))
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

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::referral_menu(
            lang,
            stats.ref_count,
            stats.bonus_days,
            &ref_link,
            user_info.balance.to_f64().unwrap_or(0.0),
        ))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::referral_menu(lang, ctx.user.tg_id, bot_username))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn manage_my_bot(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::manage_my_bot(lang, state.bot_info.allow_multiple_bot))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::bot_management_menu(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn toggle_multi_bot(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let value = match bot_service::toggle_multi_bot(&state.pool, &state.bot_info.bot_uuid).await {
        Ok(v) => v,
        Err(e) => {
            tracing::error!("Ошибка переключения multi_bot: {}", e);
            bot.answer_callback_query(query.id)
                .text("Не удалось переключить режим филиальной сети.")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    };

    let edit_result = bot
        .edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::manage_my_bot(lang, value))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::bot_management_menu(lang))
        .await;

    if let Err(e) = edit_result {
        let msg = e.to_string();
        if !msg.contains("message is not modified") {
            tracing::error!("Failed to edit message caption: {}", e);
        }
    }

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn manage_bot_prices(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let pool = &state.pool;

    if !bot_service::check_bot_ownership(pool, &state.bot_info.bot_uuid, &state.bot_info.owner_uid)
        .await?
    {
        bot.answer_callback_query(query.id)
            .text("У вас нет прав на управление этим ботом.")
            .show_alert(true)
            .await?;
        return Ok(());
    }

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::manage_bot_plans_text(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::bot_plans_keyboard(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn edit_bot_tariffs(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    plan_id_str: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let pool = &state.pool;

    if !bot_service::check_bot_ownership(pool, &state.bot_info.bot_uuid, &state.bot_info.owner_uid)
        .await?
    {
        bot.answer_callback_query(query.id)
            .text("У вас нет прав на управление этим ботом.")
            .show_alert(true)
            .await?;
        return Ok(());
    }

    let plan_id: i32 = plan_id_str.parse().unwrap_or(1);

    match bot_service::get_bot_plan_info(pool, &state.bot_info.bot_uuid, plan_id).await {
        Ok(plan) => {
            bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
                .caption(text::edit_plan_price_text(
                    lang,
                    &plan.plan_name,
                    plan.base_price.to_f64().unwrap_or(0.0), 
                    plan.current_price.to_f64().unwrap_or(0.0),
                ))
                .parse_mode(ParseMode::Html)
                .reply_markup(menu::edit_price_keyboard(lang, plan_id))
                .await?;
        }
        Err(e) => {
            tracing::error!("Ошибка при получении цены: {}", e);
        }
    }

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn adjust_bot_price(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    plan_id_str: &str,
    delta_str: &str,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let pool = &state.pool;

    let plan_id: i32 = plan_id_str.parse().unwrap_or(0);
    let delta: f64 = delta_str.parse().unwrap_or(0.0);

    match bot_service::adjust_bot_plan_price(pool, &state.bot_info.bot_uuid, plan_id, delta).await {
        Ok(adj_result) => {
            let edit_result = bot
                .edit_message_caption(ctx.user.chat_id, ctx.message_id)
                .caption(text::edit_plan_price_text(
                    lang,
                    &adj_result.plan_name,
                    adj_result.base_price.to_f64().unwrap_or(0.0),
                    adj_result.new_price.to_f64().unwrap_or(0.0),
                ))
                .parse_mode(ParseMode::Html)
                .reply_markup(menu::edit_price_keyboard(lang, plan_id))
                .await;

            if let Err(e) = edit_result {
                if !e.to_string().contains("message is not modified") {
                    tracing::error!("Failed to edit message caption: {}", e);
                }
            }
        }
        Err(e) => {
            tracing::error!("Ошибка при обновлении цены: {}", e);
            bot.answer_callback_query(query.id)
                .text("Ошибка: цена не может быть ниже базовой стоимости.")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    };

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

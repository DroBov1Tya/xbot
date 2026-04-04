use anyhow::{Error, Result};
use base64::{Engine, engine::general_purpose};
use rust_decimal::prelude::ToPrimitive;
use std::sync::Arc;
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InputFile, ParseMode},
};
use tracing::error;

use crate::app::{bot::handlers::buttons::menu, services};
use crate::app::bot::runner::{AppState, State, MyBot, MyDialogue};
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{referrals, user as db};
use crate::app::services::{bot_service, user_service};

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

    if !bot_service::check_bot_ownership(
        pool,
        &state.bot_info.bot_uuid,
        &state.bot_info.owner_uid.as_deref().unwrap(),
    )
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

pub async fn manage_bot_stats(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let owner_uuid = &state.bot_info.owner_uid.as_deref().unwrap();

    if !bot_service::check_bot_ownership(
        pool,
        bot_uuid,
        owner_uuid,
    )
    .await?
    {
        bot.answer_callback_query(query.id)
            .text("У вас нет прав на управление этим ботом.")
            .show_alert(true)
            .await?;
        return Ok(());
    }
    
    let bot_stats = services::bot_service::get_bot_owner_stats(pool, owner_uuid, Some(bot_uuid.as_str())).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::manage_bot_stats_text(lang, &bot_stats))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::bot_management_menu(lang))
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

    if !bot_service::check_bot_ownership(
        pool,
        &state.bot_info.bot_uuid,
        &state.bot_info.owner_uid.as_deref().unwrap(),
    )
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
    
    let owner_uuid = &state.bot_info.owner_uid.as_deref().unwrap();

    if !bot_service::check_bot_ownership(
        pool,
        state.bot_info.bot_uuid.as_str(),
        owner_uuid,
    )
    .await?
    {
        bot.answer_callback_query(query.id)
            .text("У вас нет прав на управление этим ботом.")
            .show_alert(true)
            .await?;
        return Ok(());
    }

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

pub async fn request_bot_logo(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let owner_uuid = &state.bot_info.owner_uid.as_deref().unwrap();

    if !bot_service::check_bot_ownership(
        pool,
        bot_uuid,
        owner_uuid,
    )
    .await?
    {
        bot.answer_callback_query(query.id)
            .text("У вас нет прав на управление этим ботом.")
            .show_alert(true)
            .await?;
        return Ok(());
    }

    bot.send_message(query.from.id, text::change_bot_logo(lang)).await?;

    dialogue
            .update(State::AwaitingBotLogo {
                bot_uuid: bot_uuid.clone(),
            })
            .await?;
    
    if let Some(msg) = query.message {
        let _ = bot.delete_message(ctx.user.chat_id, ctx.message_id).await;
    }

    Ok(())
}

pub async fn request_bot_start_text(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let owner_uuid = &state.bot_info.owner_uid.as_deref().unwrap();

    if !bot_service::check_bot_ownership(
        pool,
        bot_uuid,
        owner_uuid,
    )
    .await?
    {
        bot.answer_callback_query(query.id)
            .text("У вас нет прав на управление этим ботом.")
            .show_alert(true)
            .await?;
        return Ok(());
    }

    bot.send_message(query.from.id, text::request_start_text(lang))
        .parse_mode(ParseMode::Html)
        .await?;
    
    dialogue
        .update(State::AwaitingBotStartText { 
            bot_uuid: bot_uuid.clone(),
        })
        .await?;

    if let Some(msg) = query.message {
        let _ = bot.delete_message(ctx.user.chat_id, ctx.message_id).await;
    }

    Ok(())
}

pub async fn request_bot_broadcast(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();
    let pool = &state.pool;
    let bot_uuid = &state.bot_info.bot_uuid;
    let owner_uuid = &state.bot_info.owner_uid.as_deref().unwrap();

    if !bot_service::check_bot_ownership(
        pool,
        bot_uuid,
        owner_uuid,
    )
    .await?
    {
        bot.answer_callback_query(query.id)
            .text("У вас нет прав на управление этим ботом.")
            .show_alert(true)
            .await?;
        return Ok(());
    }

    bot.send_message(query.from.id, text::request_bot_broadcast(lang)).await?;

    dialogue
            .update(State::AwaitingBotBroadcast {
                bot_uuid: bot_uuid.clone(),
            })
            .await?;

    if let Some(msg) = query.message {
        let _ = bot.delete_message(ctx.user.chat_id, ctx.message_id).await;
    }
    
    Ok(())
}
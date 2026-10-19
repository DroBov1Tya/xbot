use anyhow::{Error, Result};
use rust_decimal::prelude::ToPrimitive;
use std::sync::Arc;
use teloxide::{
    prelude::*,
    types::{CallbackQuery, ParseMode},
};
use tracing::{error, warn};

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::{AppState, MyBot, MyDialogue, State};
use crate::app::bot::utils::register::CallbackContext;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::services::bot_service;

// ─── Guard ────────────────────────────────────────────────────────────────────

/// Resolves the caller and checks that they may manage this bot.
/// Denied callers get an alert; the handler should stop when this returns `None`.
async fn manager_ctx(
    bot: &MyBot,
    query: &CallbackQuery,
    state: &Arc<AppState>,
) -> Result<Option<CallbackContext>> {
    let Some(ctx) = resolve_callback(query, state).await else {
        return Ok(None);
    };

    let allowed =
        match bot_service::can_manage_bot(&state.pool, &state.bot_info.bot_uuid, ctx.user.tg_id)
            .await
        {
            Ok(allowed) => allowed,
            Err(e) => {
                error!("can_manage_bot tg_id={} err={}", ctx.user.tg_id, e);
                false
            }
        };

    if !allowed {
        warn!(
            "⛔ Bot management denied, tg_id={} bot_uuid={}",
            ctx.user.tg_id, state.bot_info.bot_uuid
        );
        bot.answer_callback_query(query.id.clone())
            .text(text::access_denied(&ctx.user.language))
            .show_alert(true)
            .await?;
        return Ok(None);
    }

    Ok(Some(ctx))
}

fn is_not_modified(e: &teloxide::RequestError) -> bool {
    e.to_string().contains("message is not modified")
}

// ─── Menu ─────────────────────────────────────────────────────────────────────

pub async fn manage_my_bot(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let multibot = bot_service::select_multiple_bot(&state.pool, &state.bot_info.bot_uuid).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::manage_my_bot(lang, multibot))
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
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let value = match bot_service::toggle_multi_bot(&state.pool, &state.bot_info.bot_uuid).await {
        Ok(v) => v,
        Err(e) => {
            error!("Ошибка переключения multi_bot: {}", e);
            bot.answer_callback_query(query.id)
                .text(text::generic_error(lang))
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

    if let Err(e) = edit_result
        && !is_not_modified(&e)
    {
        error!("Failed to edit message caption: {}", e);
    }

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// ─── Prices ───────────────────────────────────────────────────────────────────

pub async fn manage_bot_prices(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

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
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let Ok(plan_id) = plan_id_str.parse::<i32>() else {
        warn!("edit_bot_tariffs invalid plan_id={}", plan_id_str);
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    };

    match bot_service::get_bot_plan_info(&state.pool, &state.bot_info.bot_uuid, plan_id).await {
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
        Err(e) => error!("Ошибка при получении цены: {}", e),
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
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    // Only the steps offered by the keyboard are accepted.
    let (Ok(plan_id), Some(delta)) = (
        plan_id_str.parse::<i32>(),
        menu::PRICE_STEPS.iter().find(|s| s.0 == delta_str),
    ) else {
        warn!(
            "adjust_bot_price rejected plan_id={} delta={}",
            plan_id_str, delta_str
        );
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    };

    match bot_service::adjust_bot_plan_price(
        &state.pool,
        &state.bot_info.bot_uuid,
        plan_id,
        delta.1,
    )
    .await
    {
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

            if let Err(e) = edit_result
                && !is_not_modified(&e)
            {
                error!("Failed to edit message caption: {}", e);
            }
        }
        Err(e) => {
            error!("Ошибка при обновлении цены: {}", e);
            bot.answer_callback_query(query.id)
                .text(text::generic_error(lang))
                .show_alert(true)
                .await?;
            return Ok(());
        }
    };

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// ─── Stats ────────────────────────────────────────────────────────────────────

pub async fn manage_bot_stats(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    // Stats belong to the bot owner, even when an admin opens them.
    let Some(owner_uuid) = state.bot_info.owner_uid.as_deref() else {
        bot.answer_callback_query(query.id)
            .text(text::generic_error(lang))
            .show_alert(true)
            .await?;
        return Ok(());
    };

    let bot_stats = bot_service::get_bot_owner_stats(
        &state.pool,
        owner_uuid,
        Some(state.bot_info.bot_uuid.as_str()),
    )
    .await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::manage_bot_stats_text(lang, &bot_stats))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::bot_management_menu(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// ─── Dialogue entry points ────────────────────────────────────────────────────

async fn start_dialogue(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
    prompt: fn(&str) -> String,
    next: State,
) -> Result<(), Error> {
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };

    bot.send_message(ctx.user.chat_id, prompt(&ctx.user.language))
        .parse_mode(ParseMode::Html)
        .await?;

    dialogue.update(next).await?;

    let _ = bot.delete_message(ctx.user.chat_id, ctx.message_id).await;
    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn request_bot_logo(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let next = State::AwaitingBotLogo {
        bot_uuid: state.bot_info.bot_uuid.clone(),
    };
    start_dialogue(bot, query, dialogue, state, text::change_bot_logo, next).await
}

pub async fn request_bot_start_text(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let next = State::AwaitingBotStartText {
        bot_uuid: state.bot_info.bot_uuid.clone(),
    };
    start_dialogue(bot, query, dialogue, state, text::request_start_text, next).await
}

pub async fn request_bot_broadcast(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let next = State::AwaitingBotBroadcast {
        bot_uuid: state.bot_info.bot_uuid.clone(),
    };
    start_dialogue(
        bot,
        query,
        dialogue,
        state,
        text::request_bot_broadcast,
        next,
    )
    .await
}

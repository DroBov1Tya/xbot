use std::sync::Arc;

use anyhow::{Error, Result};
use rust_decimal::Decimal;
use teloxide::{
    prelude::*,
    types::{CallbackQuery, ParseMode},
};
use tracing::{error, warn};

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::{AppState, MyBot, MyDialogue, State};
use crate::app::bot::utils::register::CallbackContext;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{bot as db_bot, plans};
use crate::app::domain::Lang;
use crate::app::services::bot_service;

// ─── Guard ────────────────────────────────────────────────────────────────────

/// Resolves the caller and checks that they may manage this bot.
/// Denied callers get an alert; the handler stops when this returns `None`.
async fn manager_ctx(
    bot: &MyBot,
    query: &CallbackQuery,
    state: &Arc<AppState>,
) -> Result<Option<CallbackContext>> {
    let Some(ctx) = resolve_callback(query, state).await else {
        return Ok(None);
    };

    let allowed = match bot_service::can_manage_bot(
        &state.ctx,
        state.bot_info.bot_uuid,
        ctx.user.tg_id,
    )
    .await
    {
        Ok(allowed) => allowed,
        Err(e) => {
            error!("can_manage_bot tg_id={} err={:#}", ctx.user.tg_id, e);
            false
        }
    };

    if !allowed {
        warn!(
            "⛔ Bot management denied, tg_id={} bot_uuid={}",
            ctx.user.tg_id, state.bot_info.bot_uuid
        );
        bot.answer_callback_query(query.id.clone())
            .text(text::access_denied(ctx.user.lang))
            .show_alert(true)
            .await?;
        return Ok(None);
    }

    Ok(Some(ctx))
}

/// Re-rendering the same screen is not an error.
fn ignore_not_modified(result: Result<Message, teloxide::RequestError>) -> Result<()> {
    match result {
        Err(e) if !e.to_string().contains("message is not modified") => Err(e.into()),
        _ => Ok(()),
    }
}

async fn show_management(bot: &MyBot, ctx: &CallbackContext, multibot: bool) -> Result<()> {
    let lang = ctx.user.lang;
    ignore_not_modified(
        bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
            .caption(text::manage_my_bot(lang, multibot))
            .parse_mode(ParseMode::Html)
            .reply_markup(menu::bot_management_menu(lang))
            .await,
    )?;
    Ok(())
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

    let multibot = db_bot::allows_clones(state.bot_info.bot_uuid, &state.ctx.pool).await?;
    show_management(&bot, &ctx, multibot).await?;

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

    let multibot = db_bot::toggle_clones(state.bot_info.bot_uuid, &state.ctx.pool).await?;
    show_management(&bot, &ctx, multibot).await?;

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
    let lang = ctx.user.lang;

    let bot_plans = plans::with_bot_prices(state.bot_info.bot_uuid, &state.ctx.pool).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::manage_bot_plans_text(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(menu::bot_plans_keyboard(lang, &bot_plans))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

fn price_screen(lang: Lang, name: &str, base: Decimal, current: Decimal) -> String {
    text::edit_plan_price_text(lang, name, base, current)
}

pub async fn edit_bot_tariffs(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    plan_id: i32,
) -> Result<(), Error> {
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    if let Some(plan) = db_bot::plan_info(state.bot_info.bot_uuid, plan_id, &state.ctx.pool).await?
    {
        bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
            .caption(price_screen(
                lang,
                &plan.plan_name,
                plan.base_price,
                plan.current_price,
            ))
            .parse_mode(ParseMode::Html)
            .reply_markup(menu::edit_price_keyboard(lang, plan_id))
            .await?;
    }

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn adjust_bot_price(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    plan_id: i32,
    cents: i64,
) -> Result<(), Error> {
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    let delta = Decimal::new(cents, 2);
    let adjusted =
        db_bot::adjust_plan_price(state.bot_info.bot_uuid, plan_id, delta, &state.ctx.pool).await?;

    if let Some(adj) = adjusted {
        ignore_not_modified(
            bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
                .caption(price_screen(
                    lang,
                    &adj.plan_name,
                    adj.base_price,
                    adj.new_price,
                ))
                .parse_mode(ParseMode::Html)
                .reply_markup(menu::edit_price_keyboard(lang, plan_id))
                .await,
        )?;
    }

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
    let lang = ctx.user.lang;

    let stats = db_bot::owner_stats(state.bot_info.bot_uuid, &state.ctx.pool).await?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::manage_bot_stats_text(lang, &stats))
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
    prompt: fn(Lang) -> String,
    next: State,
) -> Result<(), Error> {
    let Some(ctx) = manager_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };

    bot.send_message(ctx.user.chat_id, prompt(ctx.user.lang))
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
    start_dialogue(
        bot,
        query,
        dialogue,
        state,
        text::change_bot_logo,
        State::AwaitingBotLogo,
    )
    .await
}

pub async fn request_bot_start_text(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> Result<(), Error> {
    start_dialogue(
        bot,
        query,
        dialogue,
        state,
        text::request_start_text,
        State::AwaitingBotStartText,
    )
    .await
}

pub async fn request_bot_broadcast(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> Result<(), Error> {
    start_dialogue(
        bot,
        query,
        dialogue,
        state,
        text::request_bot_broadcast,
        State::AwaitingBotBroadcast,
    )
    .await
}

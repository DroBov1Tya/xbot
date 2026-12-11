use std::sync::Arc;

use anyhow::{Error, Result};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, ParseMode},
};
use tracing::{info, warn};

use crate::app::bot::handlers::buttons::admin;
use crate::app::bot::runner::{AppState, MyBot};
use crate::app::bot::utils::register::CallbackContext;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::services::vouchers_service;

// ─── Admin Guard ──────────────────────────────────────────────────────────────

/// Admin rights come from `ADMIN_IDS` (synced to `users.is_admin` on startup).
/// Everyone else gets no reaction: the admin panel does not reveal itself.
async fn admin_ctx(
    bot: &MyBot,
    query: &CallbackQuery,
    state: &Arc<AppState>,
) -> Result<Option<CallbackContext>> {
    let Some(ctx) = resolve_callback(query, state).await else {
        return Ok(None);
    };
    if !ctx.user.is_admin {
        warn!("⛔ Admin callback denied, tg_id={}", ctx.user.tg_id);
        bot.answer_callback_query(query.id.clone()).await?;
        return Ok(None);
    }
    Ok(Some(ctx))
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

pub async fn menu(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let Some(ctx) = admin_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::admin_menu(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(admin::admin_menu(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn voucher_duration(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = admin_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::admin_create_voucher(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(admin::admin_voucher_duration(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_voucher(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    days: i32,
) -> Result<(), Error> {
    let Some(ctx) = admin_ctx(&bot, &query, &state).await? else {
        return Ok(());
    };

    let code = vouchers_service::create_voucher(&state.ctx, days).await?;
    info!(
        "🎫 Админ tg_id={} создал ваучер на {} дн.",
        ctx.user.tg_id, days
    );

    bot.send_message(
        ctx.user.chat_id,
        text::voucher_created(ctx.user.lang, &code, days),
    )
    .parse_mode(ParseMode::Html)
    .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

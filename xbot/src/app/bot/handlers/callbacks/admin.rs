use std::sync::Arc;

use anyhow::{Error, Result};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::admin;
use crate::app::bot::runner::AppState;
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::services::{user_service, vouchers_service};

use crate::app::bot::runner::MyBot;

// ─── Admin Guard ──────────────────────────────────────────────────────────────

macro_rules! admin_ctx {
    ($query:expr, $state:expr) => {{
        let Some(ctx) = resolve_callback($query, $state).await else {
            return Ok(());
        };
        match user_service::is_admin(ctx.user.tg_id, &$state.pool).await {
            Ok(true) => ctx,
            Ok(false) => return Ok(()),
            Err(e) => {
                error!("admin_guard tg_id={} err={}", ctx.user.tg_id, e);
                return Ok(());
            }
        }
    }};
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

pub async fn menu(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<(), Error> {
    let ctx = admin_ctx!(&query, &state);

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::admin_menu(&ctx.user.language))
        .parse_mode(ParseMode::Html)
        .reply_markup(admin::admin_menu())
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn voucher_duration(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let ctx = admin_ctx!(&query, &state);

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::admin_create_voucher(&ctx.user.language))
        .parse_mode(ParseMode::Html)
        .reply_markup(admin::admin_voucher_duration())
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_voucher(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    days: &str,
) -> Result<(), Error> {
    let ctx = admin_ctx!(&query, &state);

    let duration_days: i32 = match days.parse() {
        Ok(d) => d,
        Err(_) => {
            error!("create_voucher invalid days={}", days);
            return Ok(());
        }
    };

    let code = vouchers_service::create_voucher(duration_days, &state.pool)
        .await
        .map_err(|e| {
            error!("create_voucher tg_id={} err={}", ctx.user.tg_id, e);
            e
        })?;

    bot.send_message(
        ctx.user.chat_id,
        text::voucher_created(&code, duration_days),
    )
    .parse_mode(ParseMode::Html)
    .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

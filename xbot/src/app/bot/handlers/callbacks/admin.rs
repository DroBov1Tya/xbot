use std::sync::Arc;

use anyhow::{Error, Result};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, ParseMode},
};
use tracing::error;

use crate::app::bot::handlers::buttons::admin;
use crate::app::bot::runner::AppState;
use crate::app::bot::utils::register::resolve_callback;
use crate::app::bot::utils::text;
use crate::app::service::{user, voucher};

// ─── Admin Guard ──────────────────────────────────────────────────────────────

macro_rules! admin_ctx {
    ($query:expr, $state:expr) => {{
        let Some(ctx) = resolve_callback($query, $state).await else { return Ok(()); };

        match user::is_admin(ctx.user.tgid, &$state.pool).await {
            Ok(true)  => ctx,
            Ok(false) => return Ok(()),
            Err(e) => {
                error!("❌ Проверка прав, TGID: {}, Ошибка: {}", ctx.user.tgid, e);
                return Ok(());
            }
        }
    }};
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

pub async fn voucher_menu(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let ctx = admin_ctx!(&query, &state);

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::ADMIN_CREATE_VOUCHER)
        .parse_mode(ParseMode::Html)
        .reply_markup(admin::admin_create_voucher(ctx.user.tgid))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn create_voucher(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
    duration: String,
) -> Result<(), Error> {
    let ctx = admin_ctx!(&query, &state);

    let label = match duration.as_str() {
        "oneday" => "1 Day",
        "week" => "1 Week",
        "month" => "1 Month",
        "six" => "6 Months",
        "year" => "1 Year",
        other => return Err(anyhow::anyhow!("❌ Неизвестная длительность: {}", other)),
    };

    let voucher_code = voucher::create_voucher(duration, &state.pool)
        .await
        .map_err(|e| {
            error!(
                "❌ Создание ваучера, TGID: {}, Ошибка: {}",
                ctx.user.tgid, e
            );
            e
        })?;

    bot.send_message(
        ctx.user.chat_id,
        text::voucher_text(label.to_string(), voucher_code),
    )
    .parse_mode(ParseMode::Html)
    .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

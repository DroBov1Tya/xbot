use std::sync::Arc;

use teloxide::{prelude::*, types::ParseMode};
use tracing::error;

use crate::app::bot::handlers::buttons::menu;
use crate::app::bot::runner::{AppState, HandlerResult, MyBot, MyDialogue, State};
use crate::app::bot::utils::{media, register::resolve_message, text};
use crate::app::services::vouchers_service::{self, Redeem};

const MAX_CODE_LEN: usize = 64;

pub async fn receive_voucher(
    bot: MyBot,
    msg: Message,
    state: Arc<AppState>,
    dialogue: MyDialogue,
) -> HandlerResult {
    dialogue.update(State::Idle).await?;

    let Some(user) = resolve_message(&msg, &state).await else {
        return Ok(());
    };
    let lang = user.lang;

    let code = match msg.text().map(str::trim) {
        Some(t) if !t.is_empty() && t.len() <= MAX_CODE_LEN => t,
        _ => {
            bot.send_message(user.chat_id, text::voucher_invalid(lang))
                .await?;
            return Ok(());
        }
    };

    let reply = match vouchers_service::redeem(&state.ctx, user.tg_id, code).await {
        Ok(Redeem::Activated(expires_at)) => {
            bot.send_message(
                user.chat_id,
                text::voucher_activated(lang, &expires_at.format("%d.%m.%Y").to_string()),
            )
            .parse_mode(ParseMode::Html)
            .await?;
            // Next step for the user: how to connect.
            media::send_logo_screen(
                &bot,
                &state,
                user.chat_id,
                text::help(lang),
                menu::back(lang),
            )
            .await?;
            return Ok(());
        }
        Ok(Redeem::Unavailable) => text::voucher_expired(lang),
        Ok(Redeem::Invalid) => text::voucher_invalid(lang),
        Err(e) => {
            error!("redeem voucher tg_id={} err={:#}", user.tg_id, e);
            text::generic_error(lang)
        }
    };

    bot.send_message(user.chat_id, reply)
        .parse_mode(ParseMode::Html)
        .await?;
    Ok(())
}

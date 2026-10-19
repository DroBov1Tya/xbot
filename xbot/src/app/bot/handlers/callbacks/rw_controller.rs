use std::sync::Arc;

use anyhow::Result;
use teloxide::{
    prelude::*,
    types::{Message, ParseMode, PreCheckoutQuery},
};
use tracing::{error, info, warn};

use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::register::resolve_callback;
use crate::app::bot::utils::text;
use crate::app::bot::{runner::AppState, utils::register::resolve_message};
use crate::app::database::{invoices, user as db};
use crate::app::services::payments_service;
use crate::app::services::subscription_service::activate_trial;
use crate::config;

// Helpers

/// Payload of a Stars invoice: `stars:<bot_uuid>:<plan_id>:<tg_id>`.
#[derive(Debug, PartialEq)]
struct StarsPayload<'a> {
    bot_uuid: &'a str,
    plan_id: i32,
}

fn parse_stars_payload(payload: &str) -> Option<StarsPayload<'_>> {
    let mut parts = payload.split(':');
    let (Some("stars"), Some(bot_uuid), Some(plan_id), Some(tg_id), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return None;
    };

    if bot_uuid.is_empty() || tg_id.parse::<i64>().is_err() {
        return None;
    }

    Some(StarsPayload {
        bot_uuid,
        plan_id: plan_id.parse().ok()?,
    })
}

// Trial

pub async fn handle_trial(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<()> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    match activate_trial(ctx.user.tg_id, &state.pool).await {
        Ok(r) => {
            bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
                .caption(text::trial_activated(
                    lang,
                    &r.subscription_url,
                    config::cfg().trial_days,
                    config::cfg().remnawave_trial_traffic_limit,
                ))
                .parse_mode(ParseMode::Html)
                .await?;
        }
        Err(ref e) if e.to_string() == "trial_already_used" => {
            bot.answer_callback_query(query.id)
                .text(text::trial_already_used(lang))
                .show_alert(true)
                .await?;
            return Ok(());
        }
        Err(e) => {
            error!("handle_trial tg_id={} err={:#}", ctx.user.tg_id, e);
            bot.answer_callback_query(query.id)
                .text(text::generic_error(lang))
                .show_alert(true)
                .await?;
            return Ok(());
        }
    }

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// ─── Pre-checkout ─────────────────────────────────────────────────────────────

/// Telegram waits for this answer before charging, so only well-formed invoices
/// for a known bot and plan are accepted.
pub async fn handle_pre_checkout(
    bot: MyBot,
    query: PreCheckoutQuery,
    state: Arc<AppState>,
) -> Result<()> {
    let valid = match parse_stars_payload(&query.invoice_payload) {
        Some(p) if query.currency == "XTR" && query.total_amount > 0 => {
            payments_service::find_bot_plan(p.bot_uuid, p.plan_id, &state.pool)
                .await
                .is_ok()
        }
        _ => false,
    };

    if valid {
        bot.answer_pre_checkout_query(query.id, true).await?;
    } else {
        warn!(
            "⛔ pre_checkout rejected tg_id={} payload={}",
            query.from.id, query.invoice_payload
        );
        bot.answer_pre_checkout_query(query.id, false)
            .error_message("Invoice is no longer valid. Please create a new one.")
            .await?;
    }
    Ok(())
}

// ─── Stars payment ────────────────────────────────────────────────────────────

/// Records the charge (deduplicated by `telegram_payment_charge_id`) and activates it.
/// If activation fails here, the invoice worker retries it.
pub async fn handle_successful_payment_stars(
    bot: MyBot,
    msg: Message,
    state: Arc<AppState>,
) -> Result<()> {
    let Some(payment) = msg.successful_payment() else {
        return Ok(());
    };

    let Some(user) = resolve_message(&msg, &state).await else {
        error!(
            "stars payment from unknown sender, charge_id={}",
            payment.telegram_payment_charge_id.0
        );
        return Ok(());
    };
    let lang = user.language.as_str();

    let Some(payload) = parse_stars_payload(&payment.invoice_payload) else {
        error!(
            "unknown stars payload tg_id={} payload={}",
            user.tg_id, payment.invoice_payload
        );
        return Ok(());
    };

    let plan = match payments_service::find_bot_plan(payload.bot_uuid, payload.plan_id, &state.pool)
        .await
    {
        Ok(plan) => plan,
        Err(e) => {
            error!(
                "❌ stars plan lookup tg_id={} charge_id={} err={:#}",
                user.tg_id, payment.telegram_payment_charge_id.0, e
            );
            return Ok(());
        }
    };

    let invoice_id = invoices::insert_stars_payment(
        user.tg_id,
        payload.bot_uuid,
        plan.id,
        &payment.telegram_payment_charge_id.0,
        plan.bot_price,
        &state.pool,
    )
    .await?;

    let Some(invoice_id) = invoice_id else {
        warn!(
            "⚠️ duplicate stars payment ignored, charge_id={}",
            payment.telegram_payment_charge_id.0
        );
        return Ok(());
    };

    info!(
        "⭐ Stars payment received | tg_id={} bot_uuid={} plan={} stars={} invoice={}",
        user.tg_id, payload.bot_uuid, plan.id, payment.total_amount, invoice_id
    );

    if let Err(e) =
        payments_service::activate_invoice(invoice_id, &state.notify_tx, &state.pool).await
    {
        error!(
            "❌ stars activation tg_id={} invoice={} err={:#}, queued for retry",
            user.tg_id, invoice_id, e
        );
        let _ = bot
            .send_message(msg.chat.id, text::payment_received_activation_pending(lang))
            .await;
    }

    Ok(())
}

// ─── Sub link ─────────────────────────────────────────────────────────────────

pub async fn handle_get_sub_link(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<()> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let lang = ctx.user.language.as_str();

    match db::get_subscription_sub_url(ctx.user.tg_id, &state.pool).await {
        Ok(Some(url)) => {
            bot.answer_callback_query(query.id).await?;
            bot.send_message(ctx.user.chat_id, text::sub_link(lang, &url))
                .parse_mode(ParseMode::Html)
                .await?;
        }
        Ok(None) => {
            bot.answer_callback_query(query.id)
                .text(text::no_subscription(lang))
                .show_alert(true)
                .await?;
        }
        Err(e) => {
            error!("get_sub_link tg_id={} err={}", ctx.user.tg_id, e);
            bot.answer_callback_query(query.id)
                .text(text::generic_error(lang))
                .show_alert(true)
                .await?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_payload() {
        assert_eq!(
            parse_stars_payload("stars:abc-123:5:42"),
            Some(StarsPayload {
                bot_uuid: "abc-123",
                plan_id: 5
            })
        );
    }

    #[test]
    fn rejects_malformed_payloads() {
        for payload in [
            "",
            "stars",
            "stars:abc:5",
            "stars:abc:5:42:extra",
            "crypto:abc:5:42",
            "stars::5:42",
            "stars:abc:x:42",
            "stars:abc:5:notanid",
        ] {
            assert_eq!(parse_stars_payload(payload), None, "{payload}");
        }
    }
}

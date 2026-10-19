use std::sync::Arc;

use anyhow::Result;
use teloxide::{
    prelude::*,
    types::{Message, ParseMode, PreCheckoutQuery},
};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::app::bot::runner::{AppState, MyBot};
use crate::app::bot::utils::register::{resolve_callback, resolve_payer};
use crate::app::bot::utils::text;
use crate::app::database::{plans, subscriptions};
use crate::app::services::payments_service;
use crate::app::services::subscription_service::{self, TrialOutcome};

// ─── Stars payload ────────────────────────────────────────────────────────────

/// Payload of a Stars invoice: `stars:<bot_uuid>:<plan_id>:<tg_id>`.
#[derive(Debug, PartialEq)]
struct StarsPayload {
    bot_uuid: Uuid,
    plan_id: i32,
}

pub fn stars_payload(bot_uuid: Uuid, plan_id: i32, tg_id: i64) -> String {
    format!("stars:{}:{}:{}", bot_uuid, plan_id, tg_id)
}

fn parse_stars_payload(payload: &str) -> Option<StarsPayload> {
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

    tg_id.parse::<i64>().ok()?;
    Some(StarsPayload {
        bot_uuid: Uuid::parse_str(bot_uuid).ok()?,
        plan_id: plan_id.parse().ok()?,
    })
}

// Trial

pub async fn handle_trial(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<()> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;
    let config = &state.ctx.config;

    match subscription_service::activate_trial(&state.ctx, ctx.user.tg_id).await {
        Ok(TrialOutcome::Activated(r)) => {
            bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
                .caption(text::trial_activated(
                    lang,
                    &r.subscription_url,
                    config.trial_days,
                    config.trial_traffic_limit_bytes,
                ))
                .parse_mode(ParseMode::Html)
                .await?;
            bot.answer_callback_query(query.id).await?;
        }
        Ok(TrialOutcome::AlreadyUsed) => {
            bot.answer_callback_query(query.id)
                .text(text::trial_already_used(lang))
                .show_alert(true)
                .await?;
        }
        Err(e) => {
            error!("handle_trial tg_id={} err={:#}", ctx.user.tg_id, e);
            bot.answer_callback_query(query.id)
                .text(text::generic_error(lang))
                .show_alert(true)
                .await?;
        }
    }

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
            plans::find_by_id(p.bot_uuid, p.plan_id, &state.ctx.pool)
                .await?
                .is_some()
        }
        _ => false,
    };

    if valid {
        bot.answer_pre_checkout_query(query.id, true).await?;
    } else {
        warn!(
            "⛔ pre_checkout rejected tg_id={} payload={:?}",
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
    let charge_id = &payment.telegram_payment_charge_id.0;

    let Some(user) = resolve_payer(&msg, &state).await else {
        error!("stars payment from unknown sender, charge_id={}", charge_id);
        return Ok(());
    };

    let Some(payload) = parse_stars_payload(&payment.invoice_payload) else {
        error!(
            "unknown stars payload tg_id={} charge_id={} payload={:?}",
            user.tg_id, charge_id, payment.invoice_payload
        );
        return Ok(());
    };

    let Some(plan) = plans::find_by_id(payload.bot_uuid, payload.plan_id, &state.ctx.pool).await?
    else {
        error!(
            "❌ stars plan missing tg_id={} charge_id={} plan_id={}",
            user.tg_id, charge_id, payload.plan_id
        );
        return Ok(());
    };

    let recorded = payments_service::record_stars_payment(
        &state.ctx,
        user.tg_id,
        payload.bot_uuid,
        &plan,
        charge_id,
        payment.total_amount,
    )
    .await?;

    let Some(invoice_id) = recorded else {
        warn!(
            "⚠️ duplicate stars payment ignored, charge_id={}",
            charge_id
        );
        return Ok(());
    };

    info!(
        "⭐ Stars payment received | tg_id={} bot_uuid={} plan={} stars={} invoice={}",
        user.tg_id, payload.bot_uuid, plan.id, payment.total_amount, invoice_id
    );

    if let Err(e) = payments_service::activate_invoice(&state.ctx, invoice_id).await {
        error!(
            "❌ stars activation tg_id={} invoice={} err={:#}, queued for retry",
            user.tg_id, invoice_id, e
        );
        let _ = bot
            .send_message(
                msg.chat.id,
                text::payment_received_activation_pending(user.lang),
            )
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
    let lang = ctx.user.lang;

    match subscriptions::get_sub_url(ctx.user.tg_id, &state.ctx.pool).await {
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
            error!("get_sub_link tg_id={} err={:#}", ctx.user.tg_id, e);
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

    const BOT: &str = "6f1c1d4e-2b1a-4c3d-9e8f-0a1b2c3d4e5f";

    #[test]
    fn payload_round_trips() {
        let uuid = Uuid::parse_str(BOT).unwrap();
        assert_eq!(
            parse_stars_payload(&stars_payload(uuid, 5, 42)),
            Some(StarsPayload {
                bot_uuid: uuid,
                plan_id: 5
            })
        );
    }

    #[test]
    fn rejects_malformed_payloads() {
        for payload in [
            "".to_string(),
            "stars".to_string(),
            format!("stars:{BOT}:5"),
            format!("stars:{BOT}:5:42:extra"),
            format!("crypto:{BOT}:5:42"),
            "stars:not-a-uuid:5:42".to_string(),
            format!("stars:{BOT}:x:42"),
            format!("stars:{BOT}:5:notanid"),
        ] {
            assert_eq!(parse_stars_payload(&payload), None, "{payload}");
        }
    }
}

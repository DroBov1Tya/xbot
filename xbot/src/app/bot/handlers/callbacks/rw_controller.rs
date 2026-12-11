use std::sync::Arc;

use anyhow::Result;
use teloxide::{
    prelude::*,
    types::{Message, ParseMode, PreCheckoutQuery},
};
use tracing::{error, info, warn};

use crate::app::bot::runner::{AppState, MyBot};
use crate::app::bot::utils::register::{resolve_callback, resolve_payer};
use crate::app::bot::utils::text;
use crate::app::database::{plans, subscriptions};
use crate::app::services::payments_service::{self, StarsPayload};
use crate::app::services::subscription_service::{self, TrialOutcome};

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

/// Why a Stars payment is refused. Only the main bot sells for Stars: a clone
/// owner holds their own token and could otherwise issue cheap invoices with our
/// payload format and get full plans (and revenue shares) for them.
fn check_stars_payment(
    is_main: bool,
    payload: Option<&StarsPayload>,
    payer: i64,
    currency: &str,
    total: u32,
) -> Result<(), &'static str> {
    if !is_main {
        return Err("not the main bot");
    }
    if currency != "XTR" {
        return Err("currency");
    }
    let payload = payload.ok_or("payload")?;
    if payload.tg_id != payer {
        return Err("payer differs from invoice owner");
    }
    match payload.amount {
        Some((stars, _)) if stars != total => Err("amount"),
        _ if total == 0 => Err("amount"),
        _ => Ok(()),
    }
}

/// Telegram waits for this answer before charging.
pub async fn handle_pre_checkout(
    bot: MyBot,
    query: PreCheckoutQuery,
    state: Arc<AppState>,
) -> Result<()> {
    let payload = StarsPayload::parse(&query.invoice_payload);
    let mut verdict = check_stars_payment(
        state.bot_info.is_main,
        payload.as_ref(),
        query.from.id.0 as i64,
        &query.currency,
        query.total_amount,
    );
    if verdict.is_ok()
        && let Some(p) = &payload
        && plans::find_by_id(p.bot_uuid, p.plan_id, &state.ctx.pool)
            .await?
            .is_none()
    {
        verdict = Err("plan");
    }

    match verdict {
        Ok(()) => {
            bot.answer_pre_checkout_query(query.id, true).await?;
        }
        Err(reason) => {
            warn!(
                "⛔ pre_checkout rejected tg_id={} bot={} reason={}",
                query.from.id, state.bot_info.bot_name, reason
            );
            bot.answer_pre_checkout_query(query.id, false)
                .error_message("Invoice is no longer valid. Please create a new one.")
                .await?;
        }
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

    let payload = StarsPayload::parse(&payment.invoice_payload);
    if let Err(reason) = check_stars_payment(
        state.bot_info.is_main,
        payload.as_ref(),
        user.tg_id,
        &payment.currency,
        payment.total_amount,
    ) {
        // Pre-checkout refuses these, so this means a forged or foreign invoice.
        error!(
            "⛔ stars payment ignored tg_id={} bot={} charge_id={} reason={}",
            user.tg_id, state.bot_info.bot_name, charge_id, reason
        );
        return Ok(());
    }
    let Some(payload) = payload else {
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
        payload.amount_usd(plan.bot_price),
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
    use uuid::Uuid;

    fn payload(tg_id: i64, amount: Option<(u32, i64)>) -> StarsPayload {
        StarsPayload {
            bot_uuid: Uuid::nil(),
            plan_id: 1,
            tg_id,
            amount,
        }
    }

    #[test]
    fn main_bot_accepts_matching_payment() {
        let p = payload(42, Some((231, 300)));
        assert_eq!(check_stars_payment(true, Some(&p), 42, "XTR", 231), Ok(()));
        // Links issued before amounts were embedded still work.
        assert_eq!(
            check_stars_payment(true, Some(&payload(42, None)), 42, "XTR", 231),
            Ok(())
        );
    }

    #[test]
    fn rejects_payments_that_could_be_forged_or_altered() {
        let p = payload(42, Some((231, 300)));
        // A clone owner issuing invoices with their own token.
        assert!(check_stars_payment(false, Some(&p), 42, "XTR", 231).is_err());
        // Cheaper than the price in the link.
        assert!(check_stars_payment(true, Some(&p), 42, "XTR", 1).is_err());
        // Someone else's invoice.
        assert!(check_stars_payment(true, Some(&p), 7, "XTR", 231).is_err());
        assert!(check_stars_payment(true, Some(&p), 42, "USD", 231).is_err());
        assert!(check_stars_payment(true, None, 42, "XTR", 231).is_err());
        assert!(check_stars_payment(true, Some(&payload(42, None)), 42, "XTR", 0).is_err());
    }
}

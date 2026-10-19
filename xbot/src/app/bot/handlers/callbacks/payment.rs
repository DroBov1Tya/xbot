use std::sync::Arc;

use anyhow::{Error, Result, anyhow};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, LabeledPrice, ParseMode},
};
use tracing::error;
use url::Url;

use crate::app::bot::callback::Callback;
use crate::app::bot::handlers::buttons;
use crate::app::bot::runner::{AppState, MyBot};
use crate::app::bot::utils::{register::resolve_callback, text};
use crate::app::database::{plans, rates};
use crate::app::domain::{Asset, Lang, PlanCode};
use crate::app::services::payments_service;

// Helpers

fn invoice_description(plan: PlanCode, lang: Lang) -> &'static str {
    match plan {
        PlanCode::Day3 => lang.pick("📱 Подписка на 3 дня", "📱 3-Day Subscription"),
        PlanCode::Week => lang.pick("📱 Подписка на неделю", "📱 1-Week Subscription"),
        PlanCode::Month => lang.pick("⏳ Подписка на 1 месяц", "⏳ 1 Month Subscription"),
        PlanCode::Three => lang.pick("🗓️ Подписка на 3 месяца", "🗓️ 3 Months Subscription"),
        PlanCode::Six => lang.pick("🕰 Подписка на 6 месяцев", "🕰 6 Months Subscription"),
        PlanCode::Year => lang.pick("🌍 Подписка на 1 год", "🌍 1 Year Subscription"),
    }
}

async fn alert(bot: &MyBot, query: &CallbackQuery, message: String) -> Result<()> {
    bot.answer_callback_query(query.id.clone())
        .text(message)
        .show_alert(true)
        .await?;
    Ok(())
}

// Payment Methods

pub async fn select_method(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::payment_methods(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::payment_methods(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// Stars

pub async fn select_stars(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    let quotes = payments_service::stars_quotes(&state.ctx, state.bot_info.bot_uuid).await?;
    if quotes.is_empty() {
        return alert(&bot, &query, text::generic_error(lang)).await;
    }

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::stars_plans(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::stars_plans(lang, &quotes))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

/// The invoice is issued by the main bot, which receives the Stars; the payload
/// carries the bot the user bought in. See `rw_controller::handle_successful_payment_stars`.
pub async fn create_stars_invoice(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    plan_code: PlanCode,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;
    let bot_uuid = state.bot_info.bot_uuid;

    let Some(plan) = plans::find(bot_uuid, plan_code, &state.ctx.pool).await? else {
        return alert(&bot, &query, text::generic_error(lang)).await;
    };

    let stars = payments_service::stars_amount(
        plan.bot_price,
        rates::get(rates::XTR, &state.ctx.pool).await?,
        state.ctx.config.xtr_fallback_rate,
    );

    let label = text::plan_label(lang, plan.duration_days);
    let title = lang.pick(format!("VPN на {}", label), format!("VPN for {}", label));
    let description = invoice_description(plan_code, lang);
    let payload = super::rw_controller::stars_payload(bot_uuid, plan.id, ctx.user.tg_id);

    let invoice_link = state
        .ctx
        .main_bot()
        .create_invoice_link(
            title,
            description,
            payload,
            "XTR",
            vec![LabeledPrice {
                label: "VPN".to_string(),
                amount: stars,
            }],
        )
        .await
        .map_err(|e| anyhow!("create_invoice_link failed: {}", e))?;
    let invoice_link = Url::parse(&invoice_link)?;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::stars_invoice(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::invoice(
            lang,
            invoice_link,
            Callback::PayWithStars,
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// Crypto

pub async fn select_crypto(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::crypto_currencies(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::crypto_currencies(lang))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

pub async fn select_crypto_plan(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    asset: Asset,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    let quotes =
        match payments_service::crypto_quotes(&state.ctx, asset, state.bot_info.bot_uuid).await {
            Ok(q) if !q.is_empty() => q,
            Ok(_) => return alert(&bot, &query, text::generic_error(lang)).await,
            Err(e) => {
                error!("crypto_quotes asset={} err={:#}", asset, e);
                return alert(&bot, &query, text::prices_unavailable(lang)).await;
            }
        };

    let lines: Vec<(i32, String)> = quotes
        .iter()
        .map(|q| (q.duration_days, q.amount.to_string()))
        .collect();

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::crypto_plan(lang, asset, &lines))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::crypto_plans(lang, asset, &quotes))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

/// The amount is computed here; the client only chooses the plan and the asset.
pub async fn create_crypto_invoice(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    plan: PlanCode,
    asset: Asset,
) -> Result<(), Error> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.lang;

    let pay_url = match payments_service::create_cryptobot_invoice(
        &state.ctx,
        ctx.user.tg_id,
        state.bot_info.bot_uuid,
        asset,
        plan,
        invoice_description(plan, lang),
    )
    .await
    {
        Ok(url) => url,
        Err(e) => {
            error!(
                "create_crypto_invoice tg_id={} asset={} err={:#}",
                ctx.user.tg_id, asset, e
            );
            return alert(&bot, &query, text::invoice_failed(lang)).await;
        }
    };

    bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
        .caption(text::invoice(lang))
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::payment::invoice(
            lang,
            pay_url,
            Callback::PayWithCrypto,
        ))
        .await?;

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

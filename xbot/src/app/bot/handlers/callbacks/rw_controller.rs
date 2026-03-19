use std::sync::Arc;

use anyhow::Result;
use teloxide::{
    prelude::*,
    types::{Message, ParseMode, PreCheckoutQuery},
};
use tracing::{error, info};
use rust_decimal::Decimal;

use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::register::resolve_callback;
use crate::app::bot::{runner::AppState, utils::register::resolve_message};
use crate::app::database::plans;
use crate::app::database::user as db;
use crate::app::services::payments_service;
use crate::app::services::subscription_service::{self, activate_trial};
use crate::config;

// ─── Helpers ──────────────────────────────────────────────────────────────────

async fn notify_referrer(bot: &MyBot, referrer_tg_id: i64, pool: &sqlx::PgPool) {
    let lang = db::get_user_language(referrer_tg_id, pool)
        .await
        .unwrap_or_default();

    let text = match lang.as_str() {
        "ru" => format!(
            "🤝 Ваш друг оформил подписку - вам начислено <b>+{} дней</b>.",
            config::cfg().referral_bonus_days
        ),
        _ => format!(
            "🤝 Your friend just subscribed - <b>+{} days</b> added to yours.",
            config::cfg().referral_bonus_days
        ),
    };

    let _ = bot
        .send_message(ChatId(referrer_tg_id), text)
        .parse_mode(ParseMode::Html)
        .await
        .map_err(|e| error!("❌ Уведомление рефереру tg_id={} err={}", referrer_tg_id, e));
}

// ─── Trial ────────────────────────────────────────────────────────────────────

pub async fn handle_trial(bot: MyBot, query: CallbackQuery, state: Arc<AppState>) -> Result<()> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    match activate_trial(ctx.user.tg_id, &state.pool).await {
        Ok(r) => {
            bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
                .caption(format!(
                    "✅ <b>Пробный период активирован!</b>\n\n\
                     ⏳ Срок: <b>1 день</b>\n\
                     📦 Трафик: <b>1 ГБ</b>\n\n\
                     🔗 Ваша ссылка:\n<code>{}</code>",
                    r.subscription_url
                ))
                .parse_mode(ParseMode::Html)
                .await?;
        }
        Err(ref e) if e.to_string() == "trial_already_used" => {
            bot.answer_callback_query(query.id)
                .text("❌ Пробный период уже был использован")
                .show_alert(true)
                .await?;
            return Ok(());
        }
        Err(e) => {
            error!("handle_trial tg_id={} err={}", ctx.user.tg_id, e);
            bot.answer_callback_query(query.id)
                .text("❌ Что-то пошло не так. Попробуйте позже.")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    }

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

// ─── Pre-checkout ─────────────────────────────────────────────────────────────

pub async fn handle_pre_checkout(bot: MyBot, query: PreCheckoutQuery) -> Result<()> {
    bot.answer_pre_checkout_query(query.id, true).await?;
    Ok(())
}

// ─── Stars payment ────────────────────────────────────────────────────────────

pub async fn handle_successful_payment_stars(
    bot: MyBot,
    msg: Message,
    state: Arc<AppState>,
) -> Result<()> {
    let Some(payment) = msg.successful_payment() else {
        return Ok(());
    };

    let Some(ctx) = resolve_message(&msg, &state).await else {
        return Ok(());
    };

    let lang = db::get_user_language(ctx.tg_id, &state.pool)
        .await
        .unwrap_or_default();
    let lang = lang.as_str();

    let payload = &payment.invoice_payload;
    let parts: Vec<&str> = payload.split(':').collect();

    if parts.len() != 4 || parts[0] != "stars" {
        error!(
            "unknown stars payload tg_id={} payload={}",
            ctx.tg_id, payload
        );
        return Ok(());
    }

    let bot_uuid = parts[1];
    let plan_id: i32 = match parts[2].parse() {
        Ok(id) => id,
        Err(e) => {
            error!(
                "invalid plan_id tg_id={} payload={} err={}",
                ctx.tg_id, payload, e
            );
            return Ok(());
        }
    };
    let payment_key = parts[3];

    let bot_plans = match plans::get_plans_with_bot_prices(bot_uuid, &state.pool).await {
        Ok(plans) => plans,
        Err(e) => {
            error!("get_plans_with_bot_prices bot_uuid={} err={}", bot_uuid, e);
            return Ok(());
        }
    };

    let plan = match bot_plans.into_iter().find(|p| p.id == plan_id) {
        Some(p) => p,
        None => {
            error!(
                "plan id={} not found for bot_uuid={} tg_id={}",
                plan_id, bot_uuid, ctx.tg_id
            );
            return Ok(());
        }
    };

    match subscription_service::activate_paid(
        ctx.tg_id,
        plan.duration_days as i64,
        plan.traffic_bytes,
        Some(plan_id),
        bot_uuid.to_string(),
        plan.bot_price,
        &state.pool,
    )
    .await
    {
        Ok(r) => {
            let amount = Decimal::from(payment.total_amount);
            if let Err(e) = payments_service::save_transaction_info(
                &state.pool,
                ctx.tg_id,
                bot_uuid.to_string(),
                amount,
                "TelegramStars",
                payment_key,
            )
            .await
            {
                error!(
                    "❌ save_stars_payment tg_id={} key={} err={}",
                    ctx.tg_id, payment_key, e
                );
            }

            if let Some(referrer_id) = r.referrer_tg_id {
                notify_referrer(&bot, referrer_id, &state.pool).await;
            }

            info!(
                "✅ Stars подписка активирована tg_id={} bot_uuid={} plan={}",
                ctx.tg_id, bot_uuid, plan_id
            );
        }
        Err(e) => {
            error!("❌ activate_paid stars tg_id={} err={}", ctx.tg_id, e);
            bot.send_message(
                msg.chat.id,
                match lang {
                    "ru" => "❌ Ошибка активации. Обратитесь в поддержку.",
                    _ => "❌ Activation error. Please contact support.",
                },
            )
            .await?;
        }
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
            bot.send_message(
                ctx.user.chat_id,
                match lang {
                    "ru" => format!("🔗 <b>Ваша ссылка на подписку:</b>\n<code>{}</code>", url),
                    _ => format!("🔗 <b>Your subscription link:</b>\n<code>{}</code>", url),
                },
            )
            .parse_mode(ParseMode::Html)
            .await?;
        }
        Ok(None) => {
            bot.answer_callback_query(query.id)
                .text(match lang {
                    "ru" => "❌ Подписка не найдена",
                    _ => "❌ No active subscription found",
                })
                .show_alert(true)
                .await?;
        }
        Err(e) => {
            error!("get_sub_link tg_id={} err={}", ctx.user.tg_id, e);
            bot.answer_callback_query(query.id)
                .text("❌ Ошибка. Попробуйте позже.")
                .show_alert(true)
                .await?;
        }
    }

    Ok(())
}

// ─── Test Stars ───────────────────────────────────────────────────────────────

pub async fn handle_test_stars(
    bot: MyBot,
    query: CallbackQuery,
    state: Arc<AppState>,
    duration: &str,
) -> Result<()> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };
    let lang = ctx.user.language.as_str();

    let plan_id: i32 = match duration {
        "month" => 1,
        "three" => 2,
        "six" => 3,
        "year" => 4,
        other => {
            error!("test_activate_stars unknown duration={}", other);
            return Ok(());
        }
    };

    let bot_plans =
        match plans::get_plans_with_bot_prices(&state.bot_info.bot_uuid, &state.pool).await {
            Ok(plans) => plans,
            Err(e) => {
                error!(
                    "get_plans_with_bot_prices bot_uuid={} err={}",
                    state.bot_info.bot_uuid, e
                );
                return Ok(());
            }
        };

    let plan = match bot_plans.iter().find(|p| p.id == plan_id) {
        Some(p) => p,
        None => {
            error!(
                "plan id={} not found for bot_uuid={}",
                plan_id, state.bot_info.bot_uuid
            );
            return Ok(());
        }
    };

    match subscription_service::activate_paid(
        ctx.user.tg_id,
        plan.duration_days as i64,
        plan.traffic_bytes,
        Some(plan_id),
        state.bot_info.bot_uuid.clone(),
        plan.bot_price,
        &state.pool,
    )
    .await
    {
        Ok(r) => {
            bot.edit_message_caption(ctx.user.chat_id, ctx.message_id)
                .caption(match lang {
                    "ru" => format!(
                        "🧪 <b>[TEST] Подписка активирована!</b>\n\n📅 До: <b>{}</b>\n\n🔗 Ваша ссылка:\n<code>{}</code>",
                        r.expire_at.format("%d.%m.%Y"), r.subscription_url
                    ),
                    _ => format!(
                        "🧪 <b>[TEST] Subscription activated!</b>\n\n📅 Until: <b>{}</b>\n\n🔗 Your link:\n<code>{}</code>",
                        r.expire_at.format("%d.%m.%Y"), r.subscription_url
                    ),
                })
                .parse_mode(ParseMode::Html)
                .await?;

            if let Some(referrer_id) = r.referrer_tg_id {
                notify_referrer(&bot, referrer_id, &state.pool).await;
            }

            info!(
                "🧪 TEST Stars активация tg_id={} plan={}",
                ctx.user.tg_id, plan_id
            );
        }
        Err(e) => {
            error!("🧪 TEST activate_paid err={}", e);
            bot.answer_callback_query(query.id)
                .text("❌ Ошибка активации")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    }

    bot.answer_callback_query(query.id).await?;
    Ok(())
}

use std::sync::Arc;

use anyhow::Result;
use teloxide::{
    prelude::*,
    types::{Message, ParseMode, PreCheckoutQuery},
};
use tracing::{error, info};

use crate::app::bot::runner::AppState;
use crate::app::bot::runner::MyBot;
use crate::app::bot::utils::register::resolve_callback;
use crate::app::database::plans;
use crate::app::database::user as db;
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

    let tg_id = msg.chat.id.0;
    let lang = db::get_user_language(tg_id, &state.pool)
        .await
        .unwrap_or_default();
    let lang = lang.as_str();

    let plan_id: i32 = match payment.invoice_payload.as_str() {
        "stars_month" => 1,
        "stars_six" => 3,
        "stars_year" => 4,
        other => {
            error!("unknown stars payload tg_id={} payload={}", tg_id, other);
            return Ok(());
        }
    };

    let plan = match plans::get_by_id(plan_id, &state.pool).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            error!("plan id={} not found tg_id={}", plan_id, tg_id);
            return Ok(());
        }
        Err(e) => {
            error!("get_by_id plan={} err={}", plan_id, e);
            return Ok(());
        }
    };

    match subscription_service::activate_paid(
        tg_id,
        plan.duration_days as i64,
        plan.traffic_bytes,
        Some(plan_id),
        &state.pool,
    )
    .await
    {
        Ok(r) => {
            bot.send_message(
                msg.chat.id,
                match lang {
                    "ru" => format!(
                        "🎉 <b>Подписка активирована!</b>\n\n📅 До: <b>{}</b>\n\n🔗 Ваша ссылка:\n<code>{}</code>",
                        r.expire_at.format("%d.%m.%Y"), r.subscription_url
                    ),
                    _ => format!(
                        "🎉 <b>Subscription activated!</b>\n\n📅 Until: <b>{}</b>\n\n🔗 Your link:\n<code>{}</code>",
                        r.expire_at.format("%d.%m.%Y"), r.subscription_url
                    ),
                },
            )
            .parse_mode(ParseMode::Html)
            .await?;

            if let Some(referrer_id) = r.referrer_tg_id {
                notify_referrer(&bot, referrer_id, &state.pool).await;
            }

            info!(
                "✅ Stars подписка активирована tg_id={} plan={}",
                tg_id, plan_id
            );
        }
        Err(e) => {
            error!("❌ activate_paid stars tg_id={} err={}", tg_id, e);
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

    let plan = match plans::get_by_id(plan_id, &state.pool).await {
        Ok(Some(p)) => p,
        Ok(None) => {
            error!("plan id={} not found", plan_id);
            return Ok(());
        }
        Err(e) => {
            error!("get_by_id err={}", e);
            return Ok(());
        }
    };

    match subscription_service::activate_paid(
        ctx.user.tg_id,
        plan.duration_days as i64,
        plan.traffic_bytes,
        Some(plan_id),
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

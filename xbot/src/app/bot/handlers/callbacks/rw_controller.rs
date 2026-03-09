use std::sync::Arc;

use anyhow::Result;
use teloxide::{
    prelude::*,
    types::{Message, ParseMode, PreCheckoutQuery},
};
use tracing::error;

use crate::app::bot::runner::AppState;
use crate::app::bot::utils::register::resolve_callback;
use crate::app::database::user as db;
use crate::app::service::subscription::{activate_paid, activate_trial};

pub async fn handle_trial(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> Result<()> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    match activate_trial(ctx.user.tgid, &state.pool).await {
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
            bot.answer_callback_query(&query.id)
                .text("❌ Пробный период уже был использован")
                .show_alert(true)
                .await?;
            return Ok(());
        }
        Err(e) => {
            error!("handle_trial tg_id={} err={}", ctx.user.tgid, e);
            bot.answer_callback_query(&query.id)
                .text("❌ Что-то пошло не так. Попробуйте позже.")
                .show_alert(true)
                .await?;
            return Ok(());
        }
    }

    bot.answer_callback_query(&query.id).await?;
    Ok(())
}

pub async fn handle_pre_checkout(bot: Bot, query: PreCheckoutQuery) -> Result<()> {
    bot.answer_pre_checkout_query(&query.id, true).await?;
    Ok(())
}

pub async fn handle_successful_payment(bot: Bot, msg: Message, state: Arc<AppState>) -> Result<()> {
    let Some(payment) = msg.successful_payment() else {
        return Ok(());
    };

    let tg_id = msg.chat.id.0;

    let (duration_days, traffic_bytes) = match payment.invoice_payload.as_str() {
        "stars_month" => (30, 0),
        "stars_six" => (180, 0),
        "stars_year" => (365, 0),
        other => {
            error!("unknown payment payload tg_id={} payload={}", tg_id, other);
            return Ok(());
        }
    };

    match activate_paid(tg_id, duration_days, None, &state.pool).await {
        Ok(r) => {
            bot.send_message(
                msg.chat.id,
                format!(
                    "🎉 <b>Подписка активирована!</b>\n\n\
                 📅 До: <b>{}</b>\n\n\
                 🔗 Ваша ссылка:\n<code>{}</code>",
                    r.expire_at.format("%d.%m.%Y"),
                    r.subscription_url
                ),
            )
            .parse_mode(ParseMode::Html)
            .await?;
        }
        Err(e) => {
            error!("handle_successful_payment tg_id={} err={}", tg_id, e);
            bot.send_message(msg.chat.id, "❌ Ошибка активации. Обратитесь в поддержку.")
                .await?;
        }
    }

    Ok(())
}

pub async fn handle_get_sub_link(
    bot: Bot,
    query: CallbackQuery,
    state: Arc<AppState>,
) -> Result<()> {
    let Some(ctx) = resolve_callback(&query, &state).await else {
        return Ok(());
    };

    let lang = ctx.user.language.as_str();

    match db::get_subscription_sub_url(ctx.user.tgid, &state.pool).await {
        Ok(Some(url)) => {
            bot.answer_callback_query(&query.id).await?;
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
            bot.answer_callback_query(&query.id)
                .text(match lang {
                    "ru" => "❌ Подписка не найдена",
                    _ => "❌ No active subscription found",
                })
                .show_alert(true)
                .await?;
        }
        Err(e) => {
            error!("get_sub_link tg_id={} err={}", ctx.user.tgid, e);
            bot.answer_callback_query(&query.id)
                .text("❌ Ошибка. Попробуйте позже.")
                .show_alert(true)
                .await?;
        }
    }

    Ok(())
}

// pub async fn handle_refunded_stars_payment(
//     bot: Bot,
//     msg: Message,
//     state: Arc<AppState>,
// ) -> Result<()> {
//     let Some(payment) = msg.refunded_payment() else { return Ok(()) };

//     let tg_id = msg.chat.id.0;

//     tracing::warn!(
//         "⚠️ Возврат Stars, TGID: {}, payload: {}, charge_id: {}",
//         tg_id,
//         payment.invoice_payload,
//         payment.telegram_payment_charge_id
//     );

//     let remna = RemnaClient::new(constants::REMNAWAVE_URL, constants::REMNAWAVE_TOKEN);
//     let rw_username = format!("tg_{}", tg_id);

//     match remna.get_by_username(&rw_username).await {
//         Ok(Some(user)) => {
//             if let Err(e) = remna.delete_user(&user.uuid).await {
//                 error!("❌ Удаление юзера Remnawave при возврате, TGID: {}, Ошибка: {}", tg_id, e);
//             } else {
//                 tracing::warn!("🗑 Remnawave юзер удалён при возврате Stars, TGID: {}", tg_id);
//             }
//         }
//         Ok(None) => {
//             tracing::warn!("⚠️ Remnawave юзер не найден при возврате, TGID: {}", tg_id);
//         }
//         Err(e) => {
//             error!("❌ Поиск юзера Remnawave при возврате, TGID: {}, Ошибка: {}", tg_id, e);
//         }
//     }
    
//     if let Err(e) = db::set_subscription_status(tg_id, "refunded", &state.pool).await {
//         error!("❌ Обновление статуса подписки при возврате, TGID: {}, Ошибка: {}", tg_id, e);
//     }

//     bot.send_message(
//         msg.chat.id,
//         match db::get_lang(tg_id, &state.pool).await.as_deref() {
//             Ok("ru") => "⚠️ Возврат Stars подтверждён. Ваша подписка деактивирована.",
//             _        => "⚠️ Stars refund confirmed. Your subscription has been deactivated.",
//         },
//     )
//     .await?;

//     Ok(())
// }

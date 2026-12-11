use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use teloxide::RequestError;
use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup, InputFile, ParseMode};
use tokio::sync::mpsc::{self, Receiver, Sender};
use tokio::time::{Duration, sleep};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::app::bot::callback::Callback;
use crate::app::bot::utils::text;
use crate::app::context::AppContext;
use crate::app::database::{bot as db_bot, subscriptions, user};
use crate::app::domain::Lang;

const SEND_ATTEMPTS: u32 = 15;
const RETRY_DELAY: Duration = Duration::from_secs(5);

#[derive(Debug)]
pub struct PaymentNotification {
    pub tg_id: i64,
    pub bot_uuid: Uuid,
    pub plan_id: i32,
    pub duration_days: i32,
    pub expire_at: DateTime<Utc>,
    pub subscription_url: String,
    /// Set when the referrer just received bonus days for this payment.
    pub referrer_tg_id: Option<i64>,
}

pub fn create_channel() -> (Sender<PaymentNotification>, Receiver<PaymentNotification>) {
    mpsc::channel(100)
}

/// One worker for all bots: each notification is sent by the bot the user paid in.
pub fn spawn_notification_worker(ctx: Arc<AppContext>, mut rx: Receiver<PaymentNotification>) {
    tokio::spawn(async move {
        while let Some(event) = rx.recv().await {
            handle_payment_notification(&ctx, event).await;
        }
    });
}

// ─── Payments ─────────────────────────────────────────────────────────────────

fn plan_image(ctx: &AppContext, plan_id: i32) -> InputFile {
    let name = match plan_id {
        1..=4 => format!("{}.jpg", plan_id),
        _ => "1.jpg".to_string(),
    };
    InputFile::file(ctx.config.images_dir.join(name))
}

async fn bot_for(ctx: &AppContext, bot_uuid: Uuid) -> Option<Bot> {
    match db_bot::get_token(bot_uuid, &ctx.pool).await {
        Ok(Some(token)) => Some(ctx.telegram_bot(&token)),
        Ok(None) => {
            error!("❌ bot_uuid={} not found or banned", bot_uuid);
            None
        }
        Err(e) => {
            error!("❌ get_token bot_uuid={} err={:#}", bot_uuid, e);
            None
        }
    }
}

async fn language(ctx: &AppContext, tg_id: i64) -> Lang {
    user::get_language(tg_id, &ctx.pool)
        .await
        .unwrap_or_default()
}

async fn handle_payment_notification(ctx: &AppContext, event: PaymentNotification) {
    let Some(bot) = bot_for(ctx, event.bot_uuid).await else {
        return;
    };

    let lang = language(ctx, event.tg_id).await;
    let caption = text::payment_done(
        lang,
        event.duration_days,
        &event.expire_at.format("%d.%m.%Y").to_string(),
        &event.subscription_url,
    );
    let keyboard = payment_done_keyboard(lang, &event.subscription_url);

    send_with_retries(event.tg_id, || {
        let request = bot
            .send_photo(ChatId(event.tg_id), plan_image(ctx, event.plan_id))
            .caption(caption.clone())
            .parse_mode(ParseMode::Html)
            .reply_markup(keyboard.clone());
        async move { request.await.map(|_| ()) }
    })
    .await;

    if let Some(referrer_id) = event.referrer_tg_id {
        let lang = language(ctx, referrer_id).await;
        let text = text::referral_reward_credited(lang, ctx.config.referral_bonus_days);
        send_with_retries(referrer_id, || {
            let request = bot.send_message(ChatId(referrer_id), text.clone());
            async move { request.await.map(|_| ()) }
        })
        .await;
    }
}

/// Retries network failures; an API error (blocked bot, bad chat) is final.
async fn send_with_retries<F, Fut>(tg_id: i64, send: F)
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<(), RequestError>>,
{
    for attempt in 1..=SEND_ATTEMPTS {
        match send().await {
            Ok(()) => return,
            Err(RequestError::Api(e)) => {
                warn!("⚠️ Telegram отклонил сообщение tg_id={}: {:?}", tg_id, e);
                return;
            }
            Err(e) => {
                error!(
                    "❌ Ошибка отправки tg_id={} (попытка {}): {}",
                    tg_id, attempt, e
                );
                sleep(RETRY_DELAY).await;
            }
        }
    }
    error!("🛑 Достигнут лимит попыток отправки для tg_id={}", tg_id);
}

/// The "Connect VPN" button is skipped when the panel returned a non-URL link.
fn payment_done_keyboard(lang: Lang, subscription_url: &str) -> InlineKeyboardMarkup {
    let mut rows = Vec::new();
    if let Ok(url) = url::Url::parse(subscription_url) {
        rows.push(vec![InlineKeyboardButton::url(
            lang.pick("🔗 Подключить VPN", "🔗 Connect VPN"),
            url,
        )]);
    }
    rows.push(vec![InlineKeyboardButton::callback(
        lang.pick("← В меню", "← Back to Menu"),
        Callback::Menu.to_string(),
    )]);
    InlineKeyboardMarkup::new(rows)
}

// ─── Admins ───────────────────────────────────────────────────────────────────

/// Plain-text message from the main bot to every admin; failures are only logged.
pub async fn notify_admins(ctx: &AppContext, text: &str) {
    let bot = ctx.main_bot();
    for admin in &ctx.config.admin_ids {
        if let Err(e) = bot.send_message(ChatId(*admin), text).await {
            warn!("⚠️ Сообщение админу tg_id={} не доставлено: {}", admin, e);
        }
    }
}

// ─── Expiry reminders ─────────────────────────────────────────────────────────

/// Sends each due reminder once, from the bot the user was last active in.
pub async fn send_expiry_reminders(ctx: &AppContext) -> anyhow::Result<()> {
    let due = subscriptions::due_reminders(&ctx.pool).await?;
    if due.is_empty() {
        return Ok(());
    }

    let mut bots: HashMap<Uuid, Option<Bot>> = HashMap::new();
    let mut sent = 0;

    for reminder in &due {
        if let Entry::Vacant(slot) = bots.entry(reminder.bot_uuid) {
            slot.insert(bot_for(ctx, reminder.bot_uuid).await);
        }
        let Some(Some(bot)) = bots.get(&reminder.bot_uuid) else {
            continue;
        };

        let days_left = (reminder.expires_at - Utc::now()).num_days();
        let text = text::expiry_reminder(reminder.lang(), days_left);

        match bot
            .send_message(ChatId(reminder.tg_id), text)
            .parse_mode(ParseMode::Html)
            .await
        {
            Ok(_) => sent += 1,
            Err(RequestError::Api(e)) => {
                warn!(
                    "⚠️ Напоминание не доставлено tg_id={}: {:?}",
                    reminder.tg_id, e
                )
            }
            // A network failure is retried on the next run.
            Err(e) => {
                error!("❌ Напоминание tg_id={} err={}", reminder.tg_id, e);
                continue;
            }
        }

        subscriptions::set_reminder_stage(reminder.subscription_id, reminder.stage, &ctx.pool)
            .await?;
    }

    info!("⏰ Напоминания отправлены: {}/{}", sent, due.len());
    Ok(())
}

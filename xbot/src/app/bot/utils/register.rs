use std::sync::Arc;

use teloxide::types::{CallbackQuery, ChatId, Message, MessageId, User as TgUser};
use tracing::{error, warn};

use crate::app::bot::runner::AppState;
use crate::app::database::user;
use crate::app::domain::Lang;

/// The sender of an update, registered and loaded in one query.
#[derive(Debug, Clone)]
pub struct TelegramUser {
    /// Database id.
    pub user_id: i64,
    pub tg_id: i64,
    pub chat_id: ChatId,
    pub lang: Lang,
    pub is_admin: bool,
    pub trial_used: bool,
    pub tos_accepted: bool,
}

pub struct CallbackContext {
    pub user: TelegramUser,
    pub message_id: MessageId,
}

fn full_name(from: &TgUser) -> String {
    format!(
        "{} {}",
        from.first_name,
        from.last_name.as_deref().unwrap_or("")
    )
    .trim()
    .to_string()
}

/// Registers the sender and records activity in this bot. Banned users are only
/// loaded when `allow_banned` is set (payments must never be dropped).
async fn load(from: &TgUser, state: &Arc<AppState>, allow_banned: bool) -> Option<TelegramUser> {
    let tg_id = from.id.0 as i64;

    let db_user = match user::upsert_seen(
        tg_id,
        from.username.as_deref(),
        &full_name(from),
        state.bot_info.bot_uuid,
        &state.ctx.pool,
    )
    .await
    {
        Ok(u) => u,
        Err(e) => {
            error!("❌ Регистрация пользователя tg_id={} err={:#}", tg_id, e);
            return None;
        }
    };

    if db_user.is_banned && !allow_banned {
        warn!("⛔ Заблокированный пользователь tg_id={}", tg_id);
        return None;
    }

    Some(TelegramUser {
        user_id: db_user.id,
        tg_id,
        // Private chats share the user's id; replies always go to the user.
        chat_id: ChatId(tg_id),
        lang: db_user.lang(),
        is_admin: db_user.is_admin,
        trial_used: db_user.trial_used,
        tos_accepted: db_user.tos_accepted,
    })
}

/// Identity always comes from the sender, never from the chat the button lives in.
pub async fn resolve_callback(
    query: &CallbackQuery,
    state: &Arc<AppState>,
) -> Option<CallbackContext> {
    let msg = query.message.as_ref()?;
    let mut user = load(&query.from, state, false).await?;
    user.chat_id = msg.chat().id;

    Some(CallbackContext {
        user,
        message_id: msg.id(),
    })
}

pub async fn resolve_message(msg: &Message, state: &Arc<AppState>) -> Option<TelegramUser> {
    load(msg.from.as_ref()?, state, false).await
}

/// The payer of a successful payment, banned or not.
pub async fn resolve_payer(msg: &Message, state: &Arc<AppState>) -> Option<TelegramUser> {
    load(msg.from.as_ref()?, state, true).await
}

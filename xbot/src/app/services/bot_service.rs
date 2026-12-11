use anyhow::{Result, anyhow};
use teloxide::prelude::Requester;
use uuid::Uuid;

use crate::app::context::AppContext;
use crate::app::database::{bot, user};

/// Bot settings are managed by the bot owner or a platform admin; everyone else is denied.
pub async fn can_manage_bot(ctx: &AppContext, bot_uuid: Uuid, tg_id: i64) -> Result<bool> {
    if bot::is_bot_owner(bot_uuid, tg_id, &ctx.pool).await? {
        return Ok(true);
    }
    user::is_admin(tg_id, &ctx.pool).await
}

/// Checks the token with Telegram and registers the bot; the manager starts it shortly.
pub async fn register_new_bot(ctx: &AppContext, token: &str, owner_tg_id: i64) -> Result<String> {
    let me = ctx
        .telegram_bot(token)
        .get_me()
        .await
        .map_err(|_| anyhow!("invalid token: bot not found in Telegram"))?;

    let bot_name = me.user.username.unwrap_or(me.user.first_name);
    bot::insert_new_bot(&bot_name, token, owner_tg_id, &ctx.pool).await?;

    Ok(bot_name)
}

/// Registers the bot from `BOT_TOKEN` as the main bot, owned by the first admin.
pub async fn register_main_bot(ctx: &AppContext) -> Result<Uuid> {
    let me = ctx
        .main_bot()
        .get_me()
        .await
        .map_err(|e| anyhow!("BOT_TOKEN is not accepted by Telegram: {e}"))?;

    let bot_name = me.user.username.unwrap_or(me.user.first_name);
    let owner = *ctx
        .config
        .admin_ids
        .first()
        .ok_or_else(|| anyhow!("ADMIN_IDS is empty"))?;

    bot::upsert_main_bot(&bot_name, ctx.config.bot_token.expose(), owner, &ctx.pool).await
}

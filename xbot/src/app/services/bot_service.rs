use anyhow::{Result, anyhow};
use sqlx::{PgPool, database};
use std::collections::HashMap;
use teloxide::prelude::*;
use uuid::Uuid;

use crate::app::database::bot::{
    self, BotOwnerStats, BotSettings, PlanInfo, PriceAdjustmentResult, TgBot,
};

pub async fn get_all_bots(pool: &PgPool) -> Result<HashMap<String, TgBot>> {
    let bots = bot::get_bots(pool).await?;

    Ok(bots)
}

pub async fn register_new_bot(pool: &PgPool, token: &str, owner_uid: &str) -> Result<String> {
    let new_bot = Bot::new(token);

    let me = new_bot
        .get_me()
        .await
        .map_err(|_| anyhow!("Invalid token: Bot not found in Telegram"))?;

    let bot_name = me.user.username.unwrap_or(me.user.first_name);

    let bot_uuid = Uuid::new_v4().to_string();

    bot::insert_new_bot(pool, &bot_uuid, &bot_name, token, owner_uid).await?;

    bot::insert_default_bot_prices(pool, &bot_uuid).await?;

    Ok(bot_name)
}

/// Bot settings are managed by the bot owner or a platform admin; everyone else is denied.
pub async fn can_manage_bot(pool: &PgPool, bot_uuid: &str, tg_id: i64) -> Result<bool> {
    if bot::is_bot_owner(pool, bot_uuid, tg_id).await? {
        return Ok(true);
    }
    crate::app::database::user::is_admin(tg_id, pool).await
}

pub async fn adjust_bot_plan_price(
    pool: &sqlx::PgPool,
    bot_uuid: &str,
    plan_id: i32,
    delta: f64,
) -> Result<PriceAdjustmentResult> {
    bot::adjust_bot_plan_price(pool, bot_uuid, plan_id, delta).await
}

pub async fn get_bot_plan_info(
    pool: &sqlx::PgPool,
    bot_uuid: &str,
    plan_id: i32,
) -> Result<PlanInfo> {
    bot::get_bot_plan_info(pool, bot_uuid, plan_id).await
}

pub async fn toggle_multi_bot(pool: &sqlx::PgPool, bot_uuid: &str) -> Result<bool> {
    bot::toggle_multi_bot(pool, bot_uuid).await
}

pub async fn select_multiple_bot(pool: &sqlx::PgPool, bot_uuid: &str) -> Result<bool> {
    bot::select_multiple_bot(pool, bot_uuid).await
}

pub async fn get_bot_owner_stats(
    pool: &PgPool,
    owner_uid: &str,
    bot_uuid: Option<&str>, // None = статистика по всем ботам владельца
) -> Result<BotOwnerStats> {
    bot::get_bot_owner_stats(pool, owner_uid, bot_uuid).await
}

pub async fn bot_service(pool: &sqlx::PgPool, bot_uuid: &str) -> Result<bool> {
    bot::select_multiple_bot(pool, bot_uuid).await
}

pub async fn save_bot_logo(pool: &PgPool, bot_uuid: &str, photo_base64: &str) -> Result<()> {
    bot::save_bot_setting(pool, bot_uuid, "bot_logo_base64", photo_base64).await?;
    Ok(())
}

pub async fn get_bot_logo(pool: &PgPool, bot_uuid: &str) -> Result<Option<String>> {
    bot::get_bot_logo_base64(pool, bot_uuid).await
}

pub async fn save_bot_start_text(pool: &PgPool, bot_uuid: &str, text: &str) -> Result<()> {
    bot::save_bot_setting(pool, bot_uuid, "start_text", text).await
}

pub async fn get_bot_start_text(pool: &PgPool, bot_uuid: &str) -> Result<Option<String>> {
    bot::get_bot_start_text(pool, bot_uuid).await
}

pub async fn get_bot_users(pool: &PgPool, bot_uuid: &str) -> Result<Vec<i64>> {
    bot::get_bot_users(pool, bot_uuid).await
}

pub async fn get_bot_settings(pool: &PgPool, bot_uuid: &str) -> Result<BotSettings> {
    bot::get_bot_settings(pool, bot_uuid).await
}

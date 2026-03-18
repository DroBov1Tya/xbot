use anyhow::{Result, anyhow};
use sqlx::PgPool;
use std::collections::HashMap;
use teloxide::prelude::*;
use uuid::Uuid;

use crate::app::database::bot::{self, PlanInfo, PriceAdjustmentResult, TgBot};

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

pub async fn check_bot_ownership(
    pool: &sqlx::PgPool,
    bot_uuid: &str,
    owner_uid: &str,
) -> Result<bool> {
    let res = bot::check_bot_ownership(pool, bot_uuid, owner_uid)
        .await
        .unwrap();
    Ok(res)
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

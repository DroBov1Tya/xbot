use anyhow::{Result, anyhow};
use sqlx::PgPool;
use teloxide::prelude::*;
use uuid::Uuid;
use std::collections::HashMap;

use crate::app::database::bot::{self, TgBot};

pub async fn get_all_bots(pool: &PgPool) -> Result<HashMap<String, TgBot>> {
    let bots = bot::get_bots(pool).await?;
    
    Ok(bots)
}

pub async fn register_new_bot(
    pool: &PgPool, 
    token: &str, 
    owner_uid: &str
) -> Result<String> {
    let new_bot = Bot::new(token);
    
    let me = new_bot.get_me().await.map_err(|_| {
        anyhow!("Invalid token: Bot not found in Telegram")
    })?;
    
    let bot_name = me.user.username.unwrap_or(me.user.first_name);

    let bot_uuid = Uuid::new_v4().to_string();

    bot::insert_new_bot(pool, &bot_uuid, &bot_name, token, owner_uid).await?;

    Ok(bot_name)
}

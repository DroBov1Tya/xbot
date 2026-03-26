use anyhow::{Error, Result};
use rust_decimal::{Decimal, prelude::FromPrimitive};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::HashMap;
use tracing::{error, info, warn};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TgBot {
    pub id: i32,
    pub bot_uuid: String,
    pub bot_name: String,
    pub bot_token: String,
    pub owner_uid: String,
    pub owner_pct: i32,
    pub allow_multiple_bot: bool,
    pub settings: String,
    pub is_banned: bool,
}

impl TgBot {
    pub fn get_settings(&self) -> BotSettings {
        if let Ok(settings) = serde_json::from_str(&self.settings) {
            settings
        } else {
            BotSettings::default()
        }
    }
}

#[derive(Debug, sqlx::FromRow)]
pub struct PriceAdjustmentResult {
    pub new_price: Decimal,
    pub base_price: Decimal,
    pub plan_name: String,
}

#[derive(Debug, sqlx::FromRow)]
pub struct PlanInfo {
    pub plan_name: String,
    pub base_price: Decimal,
    pub current_price: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BotSettings {
    pub start_text: Option<String>,
    pub logo_base64: Option<String>,
    pub support_username: Option<String>,
}

pub struct BotOwnerInfo {
    pub owner_uuid: String,
    pub owner_pct: i32,
}

pub async fn get_bots(pool: &PgPool) -> Result<HashMap<String, TgBot>> {
    let sql = r#"
        SELECT 
            id, bot_uuid, bot_name, bot_token, 
            owner_uid, owner_pct, allow_multiple_bot, settings, is_banned
        FROM tg_bots;
    "#;

    match sqlx::query_as::<_, TgBot>(sql).fetch_all(pool).await {
        Ok(rows) => {
            let mut bots_map = HashMap::new();

            for bot in rows {
                bots_map.insert(bot.bot_token.clone(), bot);
            }

            if bots_map.is_empty() {
                warn!(
                    "⚠️ Действие: Получение списка ботов, Результат: Боты не найдены (таблица пуста)"
                );
            } else {
                info!(
                    "✅ Действие: Получение списка ботов, Результат: Успешно, Найдено ботов: {}",
                    bots_map.len()
                );
            }
            Ok(bots_map)
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение списка ботов, Результат: Провал, Ошибка: {}",
                e
            );
            Err(Error::new(e))
        }
    }
}

pub async fn insert_new_bot(
    pool: &PgPool,
    bot_uuid: &String,
    bot_name: &str,
    bot_token: &str,
    owner_uid: &str,
) -> Result<()> {
    let sql = r#"
        INSERT INTO tg_bots (bot_uuid, bot_name, bot_token, owner_uid, owner_pct, settings, is_banned)
        VALUES ($1, $2, $3, $4, 50, '{}', false)
    "#;

    sqlx::query(sql)
        .bind(bot_uuid)
        .bind(bot_name)
        .bind(bot_token)
        .bind(owner_uid)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn get_bot_users(pool: &PgPool, bot_uuid: &str) -> Result<Vec<i64>> {
    let sql = r#"
        SELECT bu.tg_id 
        FROM bot_users bu
        JOIN users u ON bu.tg_id = u.tg_id
        WHERE bu.bot_unique_id = $1 AND u.is_banned = false
    "#;

    let users_tg_ids: Vec<i64> = sqlx::query_scalar(sql)
        .bind(bot_uuid)
        .fetch_all(pool)
        .await?;

    Ok(users_tg_ids)
}

pub async fn insert_default_bot_prices(pool: &PgPool, bot_uuid: &str) -> Result<()> {
    let sql = r#"
        INSERT INTO bot_plan_prices (bot_uuid, plan_id, price)
        SELECT $1, id, price 
        FROM plans;
    "#;

    match sqlx::query(sql).bind(bot_uuid).execute(pool).await {
        Ok(result) => {
            info!(
                "✅ Действие: Установка базовых цен для бота, Бот: {}, Добавлено тарифов: {}",
                bot_uuid,
                result.rows_affected()
            );
            Ok(())
        }
        Err(e) => {
            error!("❌ Действие: Установка базовых цен для бота, Ошибка: {}", e);
            Err(Error::new(e))
        }
    }
}

pub async fn check_bot_ownership(pool: &PgPool, bot_uuid: &str, owner_uid: &str) -> Result<bool> {
    let sql = "SELECT EXISTS(SELECT 1 FROM tg_bots WHERE bot_uuid = $1 AND owner_uid = $2)";
    let exists: bool = sqlx::query_scalar(sql)
        .bind(bot_uuid)
        .bind(owner_uid)
        .fetch_one(pool)
        .await?;
    Ok(exists)
}

pub async fn adjust_bot_plan_price(
    pool: &PgPool,
    bot_unique_id: &str,
    plan_id: i32,
    delta: f64,
) -> Result<PriceAdjustmentResult> {
    let fixed_number = Decimal::from_f64(delta)
        .ok_or_else(|| anyhow::anyhow!("invalid delta f64 value: {}", delta))?;
        
    let sql = r#"
                UPDATE bot_plan_prices bpp
                SET price = GREATEST(bpp.price + $1, p.price)
                FROM plans p
                WHERE bpp.plan_id = p.id 
                  AND bpp.bot_uuid = $2 
                  AND bpp.plan_id = $3
                RETURNING 
                    bpp.price AS new_price, 
                    p.price AS base_price, 
                    p.name AS plan_name;
            "#;

    let result = sqlx::query_as::<_, PriceAdjustmentResult>(sql)
        .bind(fixed_number)
        .bind(bot_unique_id)
        .bind(plan_id)
        .fetch_one(pool)
        .await?;

    Ok(result)
}

pub async fn get_bot_plan_info(pool: &PgPool, bot_uuid: &str, plan_id: i32) -> Result<PlanInfo> {
    let sql = r#"
        SELECT 
            p.name as plan_name, 
            p.price as base_price, 
            bpp.price as current_price
        FROM plans p
        JOIN bot_plan_prices bpp ON p.id = bpp.plan_id
        WHERE bpp.bot_uuid = $1 AND p.id = $2
    "#;

    let result = sqlx::query_as::<_, PlanInfo>(sql)
        .bind(bot_uuid)
        .bind(plan_id)
        .fetch_one(pool)
        .await?;

    Ok(result)
}

pub async fn toggle_multi_bot(pool: &PgPool, bot_uuid: &str) -> Result<bool> {
    let sql = r#"
    SELECT id, bot_uuid, bot_name, bot_token,
           owner_uid, owner_pct, allow_multiple_bot, settings, is_banned
    FROM tg_bots
    WHERE bot_uuid = $1
    "#;

    let bot = sqlx::query_as::<_, TgBot>(sql)
        .bind(bot_uuid)
        .fetch_one(pool)
        .await?;

    let current = bot.allow_multiple_bot;
    let new_value = !current;

    let second_sql = r#"
    UPDATE tg_bots
    SET allow_multiple_bot = $1
    WHERE bot_uuid = $2
    "#;

    let res = sqlx::query(second_sql)
        .bind(new_value)
        .bind(bot_uuid)
        .execute(pool)
        .await?;

    info!(
        "✅ Действие: Переключение allow_multiple_bot, bot_uuid: {}, новое значение: {}, затронуто строк: {}",
        bot_uuid,
        new_value,
        res.rows_affected()
    );

    Ok(new_value)
}

pub async fn select_multiple_bot(pool: &PgPool, bot_uuid: &str) -> Result<bool> {
    let sql = r#"
        SELECT allow_multiple_bot
        FROM tg_bots
        WHERE bot_uuid = $1
    "#;

    let value: bool = sqlx::query_scalar(sql)
        .bind(bot_uuid)
        .fetch_one(pool)
        .await?;

    Ok(value)
}

pub async fn get_token_by_uuid(bot_uuid: &str, pool: &PgPool) -> Option<String> {
    let sql = r#"
        SELECT bot_token 
        FROM tg_bots 
        WHERE bot_uuid = $1 
        AND is_banned = false 
        LIMIT 1
        "#;
    
    sqlx::query_scalar::<_, String>(sql)
    .bind(bot_uuid)
    .fetch_optional(pool)
    .await
    .map_err(|e| tracing::error!("❌ get_token_by_uuid uuid={} err={}", bot_uuid, e))
    .ok()
    .flatten()
}

pub async fn get_owner_info(bot_uuid: &str, pool: &PgPool) -> Option<BotOwnerInfo> {
    sqlx::query_as::<_, (String, i32)>(
        r#"
        SELECT u.uuid, b.owner_pct
        FROM tg_bots b
        JOIN users u ON u.uuid = b.owner_uid
        WHERE b.bot_uuid = $1
          AND b.is_banned = false
          AND b.owner_uid IS NOT NULL
        LIMIT 1
        "#,
    )
    .bind(bot_uuid)
    .fetch_optional(pool)
    .await
    .map_err(|e| tracing::error!("❌ get_owner_info bot_uuid={} err={}", bot_uuid, e))
    .ok()
    .flatten()
    .map(|(uuid, pct)| BotOwnerInfo { owner_uuid: uuid, owner_pct: pct })
}
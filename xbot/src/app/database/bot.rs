use anyhow::{Error, Result};
use chrono::{DateTime, Utc};
use rust_decimal::{Decimal, prelude::FromPrimitive};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{FromRow, PgPool, Row};
use std::collections::HashMap;
use tracing::{error, info, warn};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TgBot {
    pub id: i32,
    pub bot_uuid: String,
    pub bot_name: String,
    pub bot_token: String,
    pub owner_uid: Option<String>,
    pub owner_pct: i32,
    pub allow_multiple_bot: bool,
    pub settings: Option<Json<BotSettings>>,
    pub is_banned: bool,
}

impl TgBot {
    pub fn get_settings(&self) -> BotSettings {
        self.settings
            .as_ref()
            .map(|j| j.0.clone())
            .unwrap_or_default()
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
    pub bot_logo_base64: Option<String>,
    pub support_username: Option<String>,
}

pub struct BotOwnerInfo {
    pub owner_uuid: String,
    pub owner_pct: i32,
}

#[derive(Debug, FromRow, Serialize)]
pub struct BotOwnerStats {
    pub total_users: i64,
    pub active_users_30d: i64,
    pub users_with_subscription: i64,
    pub active_subscriptions: i64,
    pub total_revenue_usd: Decimal,
    pub your_share_percent: i32,
    pub your_earned_usd: Decimal,
    pub your_balance_usd: Decimal,
    pub total_referrals: i64,
    pub paid_referrals: i64,
    pub avg_order_value: Option<Decimal>,
    pub last_sale_at: Option<DateTime<Utc>>,
}

#[derive(Debug, FromRow)]
pub struct OwnerBotSummary {
    pub bot_uuid: String,
    pub bot_name: Option<String>,
    pub total_users: i64,
    pub total_revenue: Decimal,
    pub your_earned: Decimal,
    pub owner_pct: i32,
}

pub async fn get_bots(pool: &PgPool) -> Result<HashMap<String, TgBot>> {
    let sql = r#"
        SELECT 
            id, bot_uuid, bot_name, bot_token,
            owner_uid, owner_pct, allow_multiple_bot, settings, is_banned
        FROM tg_bots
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
    bot_uuid: &str,
    bot_name: &str,
    bot_token: &str,
    owner_uid: &str,
) -> Result<()> {
    let sql = r#"
        INSERT INTO tg_bots (bot_uuid, bot_name, bot_token, owner_uid, owner_pct, settings, is_banned)
        VALUES ($1, $2, $3, $4, 50, '{}'::jsonb, false)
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
        WHERE bu.bot_uuid = $1 AND u.is_banned = false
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
        FROM plans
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

pub async fn is_bot_owner(pool: &PgPool, bot_uuid: &str, tg_id: i64) -> Result<bool> {
    let sql = r#"
        SELECT EXISTS(
            SELECT 1
            FROM tg_bots b
            JOIN users u ON u.uuid = b.owner_uid
            WHERE b.bot_uuid = $1 AND u.tg_id = $2
        )
    "#;
    let exists: bool = sqlx::query_scalar(sql)
        .bind(bot_uuid)
        .bind(tg_id)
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
            p.price   AS base_price,
            p.name    AS plan_name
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
            p.name      AS plan_name,
            p.price     AS base_price,
            bpp.price   AS current_price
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
        UPDATE tg_bots
        SET allow_multiple_bot = NOT allow_multiple_bot
        WHERE bot_uuid = $1
        RETURNING allow_multiple_bot
    "#;

    let new_value: bool = sqlx::query_scalar(sql)
        .bind(bot_uuid)
        .fetch_one(pool)
        .await?;

    info!(
        "✅ Действие: Переключение allow_multiple_bot, bot_uuid: {}, новое значение: {}",
        bot_uuid, new_value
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
    .map(|(uuid, pct)| BotOwnerInfo {
        owner_uuid: uuid,
        owner_pct: pct,
    })
}

pub async fn get_bot_owner_stats(
    pool: &PgPool,
    owner_uid: &str,
    bot_uuid: Option<&str>, // None = статистика по всем ботам владельца
) -> Result<BotOwnerStats> {
    let sql = r#"
        WITH bot_filter AS (
            SELECT bot_uuid 
            FROM tg_bots 
            WHERE owner_uid = $1 
              AND (bot_uuid = $2 OR $2 IS NULL)
              AND is_banned = false
        ),
        bot_users_stats AS (
            SELECT 
                COUNT(DISTINCT bu.tg_id) AS total_users,
                COUNT(DISTINCT CASE WHEN bu.last_active >= NOW() - INTERVAL '30 days' THEN bu.tg_id END) AS active_users_30d,
                COUNT(DISTINCT r.referrer_id) AS total_referrals,           -- рефералы через этот бот
                COUNT(DISTINCT CASE WHEN r.activated = true THEN r.referrer_id END) AS paid_referrals
            FROM bot_filter bf
            LEFT JOIN bot_users bu ON bu.bot_uuid = bf.bot_uuid
            LEFT JOIN referrals r ON r.referrer_id = bu.tg_id   -- рефералы от пользователей этого бота
        ),
        sales_stats AS (
            SELECT 
                COUNT(DISTINCT i.user_id) AS users_with_subscription,
                COUNT(DISTINCT s.user_id) AS active_subscriptions,
                COALESCE(SUM(i.amount), 0) AS total_revenue_usd,
                MAX(i.created_at) AS last_sale_at,
                AVG(i.amount) AS avg_order_value
            FROM bot_filter bf
            LEFT JOIN invoices i ON i.bot_uuid = bf.bot_uuid 
                                AND i.status = 'paid'
            LEFT JOIN subscriptions s ON s.user_id = i.user_id 
                                     AND s.status = 'active'
                                     AND (s.expires_at IS NULL OR s.expires_at > NOW())
        ),
        owner_info AS (
            SELECT 
                COALESCE(t.owner_pct, 50) AS owner_pct,
                COALESCE(u.balance, 0) AS your_balance_usd
            FROM tg_bots t
            LEFT JOIN users u ON u.uuid = t.owner_uid
            WHERE t.owner_uid = $1 
              AND (t.bot_uuid = $2 OR $2 IS NULL)
            LIMIT 1
        )

        SELECT 
            COALESCE(bus.total_users, 0) AS total_users,
            COALESCE(bus.active_users_30d, 0) AS active_users_30d,
            COALESCE(ss.users_with_subscription, 0) AS users_with_subscription,
            COALESCE(ss.active_subscriptions, 0) AS active_subscriptions,
            COALESCE(ss.total_revenue_usd, 0) AS total_revenue_usd,
            COALESCE(oi.owner_pct, 50) AS your_share_percent,
            ROUND(COALESCE(ss.total_revenue_usd, 0) * COALESCE(oi.owner_pct, 50)::numeric / 100, 2) AS your_earned_usd,
            COALESCE(oi.your_balance_usd, 0) AS your_balance_usd,
            COALESCE(bus.total_referrals, 0) AS total_referrals,
            COALESCE(bus.paid_referrals, 0) AS paid_referrals,
            ss.avg_order_value AS avg_order_value,
            ss.last_sale_at AS last_sale_at
        FROM bot_users_stats bus
        CROSS JOIN sales_stats ss
        CROSS JOIN owner_info oi;
    "#;

    let stats: BotOwnerStats = sqlx::query_as(sql)
        .bind(owner_uid)
        .bind(bot_uuid)
        .fetch_one(pool)
        .await?;

    Ok(stats)
}

pub async fn get_owner_bots_summary(
    pool: &PgPool,
    owner_uid: &str,
) -> Result<Vec<OwnerBotSummary>> {
    let sql = r#"
        SELECT 
            b.bot_uuid,
            b.bot_name,
            COUNT(DISTINCT bu.tg_id) AS total_users,
            COALESCE(SUM(i.amount), 0) AS total_revenue,
            ROUND(COALESCE(SUM(i.amount), 0) * b.owner_pct::numeric / 100, 2) AS your_earned,
            b.owner_pct
        FROM tg_bots b
        LEFT JOIN bot_users bu ON bu.bot_uuid = b.bot_uuid
        LEFT JOIN invoices i ON i.bot_uuid = b.bot_uuid AND i.status = 'paid'
        WHERE b.owner_uid = $1 
          AND b.is_banned = false
        GROUP BY b.bot_uuid, b.bot_name, b.owner_pct
        ORDER BY total_revenue DESC;
    "#;

    let summaries: Vec<OwnerBotSummary> =
        sqlx::query_as(sql).bind(owner_uid).fetch_all(pool).await?;

    Ok(summaries)
}

pub async fn get_owner_balance(pool: &PgPool, owner_uid: &str) -> Result<Decimal> {
    let balance: Option<Decimal> = sqlx::query_scalar("SELECT balance FROM users WHERE uuid = $1")
        .bind(owner_uid)
        .fetch_optional(pool)
        .await?;

    Ok(balance.unwrap_or_default())
}

pub async fn save_bot_setting(
    pool: &PgPool,
    bot_uuid: &str,
    key: &str,
    value: impl Into<serde_json::Value>,
) -> Result<()> {
    let value = value.into();
    let sql = r#"
    UPDATE tg_bots
    SET settings = COALESCE(settings, '{}'::jsonb) || 
                   jsonb_build_object($2, $3)
    WHERE bot_uuid = $1
    "#;

    sqlx::query(sql)
        .bind(bot_uuid)
        .bind(key)
        .bind(value)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn get_bot_logo_base64(pool: &PgPool, bot_uuid: &str) -> Result<Option<String>> {
    let sql = r#"
    SELECT settings->>'logo_base64' AS logo_base64
    FROM tg_bots 
    WHERE bot_uuid = $1
    "#;

    let row = sqlx::query(sql).bind(bot_uuid).fetch_optional(pool).await?;

    Ok(row.and_then(|r| r.get("logo_base64")))
}

pub async fn get_bot_start_text(pool: &PgPool, bot_uuid: &str) -> Result<Option<String>> {
    let sql = r#"
    SELECT settings->>'start_text' AS start_text
    FROM tg_bots 
    WHERE bot_uuid = $1
    "#;

    let row = sqlx::query(sql).bind(bot_uuid).fetch_optional(pool).await?;

    Ok(row.and_then(|r| r.get("start_text")))
}

pub async fn get_bot_settings(pool: &PgPool, bot_uuid: &str) -> Result<BotSettings> {
    let sql = r#"
        SELECT settings
        FROM tg_bots
        WHERE bot_uuid = $1
        LIMIT 1
    "#;

    let settings: Option<Json<BotSettings>> = sqlx::query_scalar(sql)
        .bind(bot_uuid)
        .fetch_optional(pool)
        .await?
        .flatten();

    Ok(settings.map(|j| j.0).unwrap_or_default())
}

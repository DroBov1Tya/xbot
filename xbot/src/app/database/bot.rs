use std::fmt;

use anyhow::Result;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Clone, FromRow)]
pub struct TgBot {
    pub bot_uuid: Uuid,
    pub bot_name: String,
    pub bot_token: String,
    pub owner_id: Option<i64>,
    pub is_main: bool,
    /// The main bot or a bot owned by an admin. Only these may sign Mini App
    /// sessions: a bot's owner holds its token and could sign for any user.
    pub trusted: bool,
}

/// The token is a credential; it never goes to logs.
impl fmt::Debug for TgBot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TgBot")
            .field("bot_uuid", &self.bot_uuid)
            .field("bot_name", &self.bot_name)
            .field("owner_id", &self.owner_id)
            .field("is_main", &self.is_main)
            .field("trusted", &self.trusted)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, FromRow)]
pub struct PriceAdjustmentResult {
    pub new_price: Decimal,
    pub base_price: Decimal,
    pub plan_name: String,
}

#[derive(Debug, FromRow)]
pub struct PlanInfo {
    pub plan_name: String,
    pub base_price: Decimal,
    pub current_price: Decimal,
}

/// What the bot shows on its main screen.
#[derive(Debug, Default, FromRow)]
pub struct Branding {
    pub start_text: Option<String>,
    pub logo: Option<Vec<u8>>,
    pub logo_file_id: Option<String>,
}

#[derive(Debug, FromRow)]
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

pub struct OwnerShare {
    pub owner_id: i64,
    pub owner_pct: i32,
}

// ─── Bots ─────────────────────────────────────────────────────────────────────

/// Bots that should be running.
pub async fn list_active(pool: &PgPool) -> Result<Vec<TgBot>> {
    let bots = sqlx::query_as::<_, TgBot>(
        r#"
        SELECT bot_uuid, bot_name, bot_token, owner_id, is_main,
               (is_main OR owner_id IN (SELECT id FROM users WHERE is_admin)) AS trusted
        FROM tg_bots
        WHERE NOT is_banned
        ORDER BY id
        "#,
    )
    .fetch_all(pool)
    .await?;
    Ok(bots)
}

/// Switches a bot off (its token no longer works). Returns its name if it was running.
pub async fn disable(bot_uuid: Uuid, pool: &PgPool) -> Result<Option<String>> {
    let name = sqlx::query_scalar(
        "UPDATE tg_bots SET is_banned = true WHERE bot_uuid = $1 AND NOT is_banned RETURNING bot_name",
    )
    .bind(bot_uuid)
    .fetch_optional(pool)
    .await?;
    Ok(name)
}

/// Token and username of an active, trusted bot, for verifying Mini App requests.
pub async fn get_token_and_name(bot_uuid: Uuid, pool: &PgPool) -> Result<Option<(String, String)>> {
    let row = sqlx::query_as(
        r#"
        SELECT bot_token, bot_name FROM tg_bots
        WHERE bot_uuid = $1
          AND NOT is_banned
          AND (is_main OR owner_id IN (SELECT id FROM users WHERE is_admin))
        "#,
    )
    .bind(bot_uuid)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn rename(bot_uuid: Uuid, bot_name: &str, pool: &PgPool) -> Result<()> {
    sqlx::query("UPDATE tg_bots SET bot_name = $2 WHERE bot_uuid = $1")
        .bind(bot_uuid)
        .bind(bot_name)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_token(bot_uuid: Uuid, pool: &PgPool) -> Result<Option<String>> {
    let token =
        sqlx::query_scalar("SELECT bot_token FROM tg_bots WHERE bot_uuid = $1 AND NOT is_banned")
            .bind(bot_uuid)
            .fetch_optional(pool)
            .await?;
    Ok(token)
}

/// Registers a user's bot with the default prices, atomically.
pub async fn insert_new_bot(
    bot_name: &str,
    bot_token: &str,
    owner_tg_id: i64,
    pool: &PgPool,
) -> Result<Uuid> {
    let mut tx = pool.begin().await?;

    let bot_uuid: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO tg_bots (bot_name, bot_token, owner_id)
        SELECT $1, $2, id FROM users WHERE tg_id = $3
        RETURNING bot_uuid
        "#,
    )
    .bind(bot_name)
    .bind(bot_token)
    .bind(owner_tg_id)
    .fetch_one(&mut *tx)
    .await?;

    insert_default_prices(bot_uuid, &mut *tx).await?;

    tx.commit().await?;
    Ok(bot_uuid)
}

/// Registers the bot from `BOT_TOKEN` as the main bot, owned by the first admin.
pub async fn upsert_main_bot(
    bot_name: &str,
    bot_token: &str,
    owner_tg_id: i64,
    pool: &PgPool,
) -> Result<Uuid> {
    let mut tx = pool.begin().await?;

    sqlx::query("UPDATE tg_bots SET is_main = false WHERE is_main AND bot_token <> $1")
        .bind(bot_token)
        .execute(&mut *tx)
        .await?;

    let bot_uuid: Uuid = sqlx::query_scalar(
        r#"
        INSERT INTO tg_bots (bot_name, bot_token, owner_id, owner_pct, is_main)
        SELECT $1, $2, id, 100, true FROM users WHERE tg_id = $3
        ON CONFLICT (bot_token) DO UPDATE
            SET bot_name  = EXCLUDED.bot_name,
                is_main   = true,
                is_banned = false,
                owner_pct = 100,
                owner_id  = COALESCE(tg_bots.owner_id, EXCLUDED.owner_id)
        RETURNING bot_uuid
        "#,
    )
    .bind(bot_name)
    .bind(bot_token)
    .bind(owner_tg_id)
    .fetch_one(&mut *tx)
    .await?;

    insert_default_prices(bot_uuid, &mut *tx).await?;

    tx.commit().await?;
    Ok(bot_uuid)
}

async fn insert_default_prices<'e>(bot_uuid: Uuid, db: impl sqlx::PgExecutor<'e>) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO bot_plan_prices (bot_uuid, plan_id, price_usd)
        SELECT $1, id, price_usd FROM plans
        ON CONFLICT (bot_uuid, plan_id) DO NOTHING
        "#,
    )
    .bind(bot_uuid)
    .execute(db)
    .await?;
    Ok(())
}

pub async fn is_bot_owner(bot_uuid: Uuid, tg_id: i64, pool: &PgPool) -> Result<bool> {
    let owner: bool = sqlx::query_scalar(
        r#"
        SELECT EXISTS(
            SELECT 1
            FROM tg_bots b
            JOIN users u ON u.id = b.owner_id
            WHERE b.bot_uuid = $1 AND u.tg_id = $2
        )
        "#,
    )
    .bind(bot_uuid)
    .bind(tg_id)
    .fetch_one(pool)
    .await?;
    Ok(owner)
}

pub async fn owner_share(bot_uuid: Uuid, pool: &PgPool) -> Result<Option<OwnerShare>> {
    let row: Option<(i64, i32)> = sqlx::query_as(
        r#"
        SELECT owner_id, owner_pct
        FROM tg_bots
        WHERE bot_uuid = $1 AND owner_id IS NOT NULL
        "#,
    )
    .bind(bot_uuid)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(owner_id, owner_pct)| OwnerShare {
        owner_id,
        owner_pct,
    }))
}

// ─── Settings ─────────────────────────────────────────────────────────────────

pub async fn allows_clones(bot_uuid: Uuid, pool: &PgPool) -> Result<bool> {
    let allowed: Option<bool> =
        sqlx::query_scalar("SELECT allow_multiple_bot FROM tg_bots WHERE bot_uuid = $1")
            .bind(bot_uuid)
            .fetch_optional(pool)
            .await?;
    Ok(allowed.unwrap_or(false))
}

pub async fn toggle_clones(bot_uuid: Uuid, pool: &PgPool) -> Result<bool> {
    let value = sqlx::query_scalar(
        r#"
        UPDATE tg_bots
        SET allow_multiple_bot = NOT allow_multiple_bot
        WHERE bot_uuid = $1
        RETURNING allow_multiple_bot
        "#,
    )
    .bind(bot_uuid)
    .fetch_one(pool)
    .await?;
    Ok(value)
}

pub async fn get_branding(bot_uuid: Uuid, pool: &PgPool) -> Result<Branding> {
    let branding = sqlx::query_as::<_, Branding>(
        "SELECT start_text, logo, logo_file_id FROM tg_bots WHERE bot_uuid = $1",
    )
    .bind(bot_uuid)
    .fetch_optional(pool)
    .await?;
    Ok(branding.unwrap_or_default())
}

pub async fn set_start_text(bot_uuid: Uuid, text: &str, pool: &PgPool) -> Result<()> {
    sqlx::query("UPDATE tg_bots SET start_text = $2 WHERE bot_uuid = $1")
        .bind(bot_uuid)
        .bind(text)
        .execute(pool)
        .await?;
    Ok(())
}

/// Telegram keeps the image; once we have its file id the stored bytes are not needed.
pub async fn set_logo_file_id(bot_uuid: Uuid, file_id: &str, pool: &PgPool) -> Result<()> {
    sqlx::query("UPDATE tg_bots SET logo_file_id = $2, logo = NULL WHERE bot_uuid = $1")
        .bind(bot_uuid)
        .bind(file_id)
        .execute(pool)
        .await?;
    Ok(())
}

// ─── Prices ───────────────────────────────────────────────────────────────────

/// Moves the bot's price by `delta`, never below the base plan price.
pub async fn adjust_plan_price(
    bot_uuid: Uuid,
    plan_id: i32,
    delta: Decimal,
    pool: &PgPool,
) -> Result<Option<PriceAdjustmentResult>> {
    let result = sqlx::query_as::<_, PriceAdjustmentResult>(
        r#"
        UPDATE bot_plan_prices bpp
        SET price_usd = LEAST(GREATEST(bpp.price_usd + $1, p.price_usd), 9999.99)
        FROM plans p
        WHERE bpp.plan_id = p.id
          AND bpp.bot_uuid = $2
          AND bpp.plan_id = $3
        RETURNING
            bpp.price_usd AS new_price,
            p.price_usd   AS base_price,
            p.name        AS plan_name
        "#,
    )
    .bind(delta)
    .bind(bot_uuid)
    .bind(plan_id)
    .fetch_optional(pool)
    .await?;
    Ok(result)
}

pub async fn plan_info(bot_uuid: Uuid, plan_id: i32, pool: &PgPool) -> Result<Option<PlanInfo>> {
    let info = sqlx::query_as::<_, PlanInfo>(
        r#"
        SELECT
            p.name        AS plan_name,
            p.price_usd   AS base_price,
            bpp.price_usd AS current_price
        FROM plans p
        JOIN bot_plan_prices bpp ON p.id = bpp.plan_id
        WHERE bpp.bot_uuid = $1 AND p.id = $2
        "#,
    )
    .bind(bot_uuid)
    .bind(plan_id)
    .fetch_optional(pool)
    .await?;
    Ok(info)
}

// ─── Users & stats ────────────────────────────────────────────────────────────

/// Telegram ids of everyone who used the bot, for broadcasts.
pub async fn user_tg_ids(bot_uuid: Uuid, pool: &PgPool) -> Result<Vec<i64>> {
    let ids = sqlx::query_scalar(
        r#"
        SELECT u.tg_id
        FROM bot_users bu
        JOIN users u ON u.id = bu.user_id
        WHERE bu.bot_uuid = $1 AND NOT u.is_banned
        "#,
    )
    .bind(bot_uuid)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub async fn owner_stats(bot_uuid: Uuid, pool: &PgPool) -> Result<BotOwnerStats> {
    let stats = sqlx::query_as::<_, BotOwnerStats>(
        r#"
        WITH b AS (
            SELECT bot_uuid, owner_id, owner_pct FROM tg_bots WHERE bot_uuid = $1
        ),
        paid AS (
            SELECT user_id, amount_usd, paid_at
            FROM invoices
            WHERE bot_uuid = $1 AND status = 'paid'
        )
        SELECT
            (SELECT count(*) FROM bot_users WHERE bot_uuid = $1)                          AS total_users,
            (SELECT count(*) FROM bot_users
              WHERE bot_uuid = $1 AND last_active >= now() - INTERVAL '30 days')          AS active_users_30d,
            (SELECT count(DISTINCT user_id) FROM paid)                                    AS users_with_subscription,
            (SELECT count(*) FROM subscriptions s
              JOIN bot_users bu ON bu.user_id = s.user_id AND bu.bot_uuid = $1
              WHERE s.expires_at > now())                                                 AS active_subscriptions,
            COALESCE((SELECT sum(amount_usd) FROM paid), 0)                               AS total_revenue_usd,
            b.owner_pct                                                                   AS your_share_percent,
            ROUND(COALESCE((SELECT sum(amount_usd) FROM paid), 0) * b.owner_pct / 100, 2) AS your_earned_usd,
            COALESCE((SELECT balance_usd FROM users WHERE id = b.owner_id), 0)            AS your_balance_usd,
            (SELECT count(*) FROM referrals r
              JOIN bot_users bu ON bu.user_id = r.referee_id AND bu.bot_uuid = $1)        AS total_referrals,
            (SELECT count(*) FROM referrals r
              JOIN bot_users bu ON bu.user_id = r.referee_id AND bu.bot_uuid = $1
              WHERE r.activated)                                                          AS paid_referrals,
            (SELECT avg(amount_usd) FROM paid)                                            AS avg_order_value,
            (SELECT max(paid_at) FROM paid)                                               AS last_sale_at
        FROM b
        "#,
    )
    .bind(bot_uuid)
    .fetch_one(pool)
    .await?;
    Ok(stats)
}

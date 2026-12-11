use anyhow::Result;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool};
use tracing::info;
use uuid::Uuid;

use crate::app::domain::Lang;

#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub id: i64,
    pub tg_id: i64,
    pub username: Option<String>,
    pub full_name: Option<String>,
    lang: String,
    pub balance_usd: Decimal,
    pub is_admin: bool,
    pub is_banned: bool,
    pub trial_used: bool,
    pub tos_accepted: bool,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn lang(&self) -> Lang {
        Lang::from_code(&self.lang)
    }
}

// ─── User ─────────────────────────────────────────────────────────────────────

/// Creates or refreshes the user and records activity in `bot_uuid`, in one round trip.
pub async fn upsert_seen(
    tg_id: i64,
    username: Option<&str>,
    full_name: &str,
    bot_uuid: Uuid,
    pool: &PgPool,
) -> Result<User> {
    let sql = r#"
        WITH u AS (
            INSERT INTO users (tg_id, username, full_name)
            VALUES ($1, $2, $3)
            ON CONFLICT (tg_id) DO UPDATE
                SET username  = EXCLUDED.username,
                    full_name = EXCLUDED.full_name
            RETURNING *
        ), seen AS (
            INSERT INTO bot_users (bot_uuid, user_id, last_active)
            SELECT $4, u.id, now() FROM u
            ON CONFLICT (bot_uuid, user_id) DO UPDATE SET last_active = now()
        )
        SELECT * FROM u
    "#;

    let user = sqlx::query_as::<_, User>(sql)
        .bind(tg_id)
        .bind(username)
        .bind(full_name)
        .bind(bot_uuid)
        .fetch_one(pool)
        .await?;

    Ok(user)
}

pub async fn get_by_tg_id(tg_id: i64, pool: &PgPool) -> Result<Option<User>> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE tg_id = $1")
        .bind(tg_id)
        .fetch_optional(pool)
        .await?;
    Ok(user)
}

pub async fn get_language(tg_id: i64, pool: &PgPool) -> Result<Lang> {
    let lang: Option<String> = sqlx::query_scalar("SELECT lang FROM users WHERE tg_id = $1")
        .bind(tg_id)
        .fetch_optional(pool)
        .await?;
    Ok(lang.as_deref().map(Lang::from_code).unwrap_or_default())
}

pub async fn set_language(tg_id: i64, lang: Lang, pool: &PgPool) -> Result<()> {
    sqlx::query("UPDATE users SET lang = $1 WHERE tg_id = $2")
        .bind(lang.code())
        .bind(tg_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn set_tos_accepted(tg_id: i64, pool: &PgPool) -> Result<()> {
    sqlx::query("UPDATE users SET tos_accepted = true WHERE tg_id = $1")
        .bind(tg_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn is_admin(tg_id: i64, pool: &PgPool) -> Result<bool> {
    let admin: Option<bool> = sqlx::query_scalar("SELECT is_admin FROM users WHERE tg_id = $1")
        .bind(tg_id)
        .fetch_optional(pool)
        .await?;
    Ok(admin.unwrap_or(false))
}

/// `ADMIN_IDS` is the only source of admin rights: listed users become admins
/// (created if needed), everyone else loses the flag.
pub async fn sync_admins(admin_ids: &[i64], pool: &PgPool) -> Result<()> {
    let mut tx = pool.begin().await?;

    sqlx::query(
        r#"
        INSERT INTO users (tg_id, is_admin, trial_used, tos_accepted)
        SELECT unnest($1::BIGINT[]), true, true, true
        ON CONFLICT (tg_id) DO UPDATE SET is_admin = true
        "#,
    )
    .bind(admin_ids)
    .execute(&mut *tx)
    .await?;

    let demoted =
        sqlx::query("UPDATE users SET is_admin = false WHERE is_admin AND NOT tg_id = ANY($1)")
            .bind(admin_ids)
            .execute(&mut *tx)
            .await?
            .rows_affected();

    tx.commit().await?;

    if demoted > 0 {
        info!("🔐 Сняты права администратора у {} пользователей", demoted);
    }
    Ok(())
}

// ─── Trial ────────────────────────────────────────────────────────────────────

/// Marks the trial as used; returns `false` if it already was. Claiming before the
/// panel call means a double tap cannot start two trials.
pub async fn claim_trial(tg_id: i64, pool: &PgPool) -> Result<bool> {
    let claimed =
        sqlx::query("UPDATE users SET trial_used = true WHERE tg_id = $1 AND NOT trial_used")
            .bind(tg_id)
            .execute(pool)
            .await?
            .rows_affected();
    Ok(claimed > 0)
}

/// Gives the trial back when activation failed for a technical reason.
pub async fn release_trial(tg_id: i64, pool: &PgPool) -> Result<()> {
    sqlx::query("UPDATE users SET trial_used = false WHERE tg_id = $1")
        .bind(tg_id)
        .execute(pool)
        .await?;
    Ok(())
}

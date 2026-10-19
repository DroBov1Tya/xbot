use anyhow::Result;
use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgExecutor, PgPool};
use uuid::Uuid;

use crate::app::domain::Lang;

pub struct NewSubscription<'a> {
    pub tg_id: i64,
    pub plan_id: Option<i32>,
    pub rw_username: &'a str,
    pub rw_short_uuid: &'a str,
    pub sub_url: &'a str,
    pub expires_at: DateTime<Utc>,
}

/// Latest known expiry, active or not: renewals of an expired subscription start from now.
pub async fn get_expiry(tg_id: i64, pool: &PgPool) -> Result<Option<DateTime<Utc>>> {
    let expiry = sqlx::query_scalar(
        r#"
        SELECT s.expires_at
        FROM subscriptions s
        JOIN users u ON u.id = s.user_id
        WHERE u.tg_id = $1
        "#,
    )
    .bind(tg_id)
    .fetch_optional(pool)
    .await?;
    Ok(expiry)
}

/// Expiry of an active subscription.
pub async fn active_until(tg_id: i64, pool: &PgPool) -> Result<Option<DateTime<Utc>>> {
    Ok(get_expiry(tg_id, pool)
        .await?
        .filter(|expires_at| *expires_at > Utc::now()))
}

pub async fn get_sub_url(tg_id: i64, pool: &PgPool) -> Result<Option<String>> {
    let url = sqlx::query_scalar(
        r#"
        SELECT s.sub_url
        FROM subscriptions s
        JOIN users u ON u.id = s.user_id
        WHERE u.tg_id = $1
        "#,
    )
    .bind(tg_id)
    .fetch_optional(pool)
    .await?;
    Ok(url)
}

/// Stores the new period; reminders start over for it.
pub async fn upsert<'e>(sub: NewSubscription<'_>, db: impl PgExecutor<'e>) -> Result<()> {
    sqlx::query(
        r#"
        INSERT INTO subscriptions (user_id, plan_id, rw_username, rw_short_uuid, sub_url, expires_at)
        SELECT id, $2, $3, $4, $5, $6 FROM users WHERE tg_id = $1
        ON CONFLICT (user_id) DO UPDATE
            SET plan_id        = COALESCE(EXCLUDED.plan_id, subscriptions.plan_id),
                rw_username    = EXCLUDED.rw_username,
                rw_short_uuid  = EXCLUDED.rw_short_uuid,
                sub_url        = EXCLUDED.sub_url,
                expires_at     = EXCLUDED.expires_at,
                reminder_stage = 0,
                updated_at     = now()
        "#,
    )
    .bind(sub.tg_id)
    .bind(sub.plan_id)
    .bind(sub.rw_username)
    .bind(sub.rw_short_uuid)
    .bind(sub.sub_url)
    .bind(sub.expires_at)
    .execute(db)
    .await?;
    Ok(())
}

// ─── Reminders ────────────────────────────────────────────────────────────────

#[derive(Debug, FromRow)]
pub struct DueReminder {
    pub subscription_id: i64,
    pub tg_id: i64,
    lang: String,
    /// The bot the user was last active in: the reminder comes from there.
    pub bot_uuid: Uuid,
    pub expires_at: DateTime<Utc>,
    /// Stage this reminder moves the subscription to.
    pub stage: i16,
}

impl DueReminder {
    pub fn lang(&self) -> Lang {
        Lang::from_code(&self.lang)
    }
}

/// Subscriptions that crossed a reminder threshold (3 days, then 1 day) and have not
/// been reminded about it yet. One query for all users and bots.
pub async fn due_reminders(pool: &PgPool) -> Result<Vec<DueReminder>> {
    let rows = sqlx::query_as::<_, DueReminder>(
        r#"
        SELECT DISTINCT ON (s.id)
            s.id AS subscription_id,
            u.tg_id,
            u.lang,
            bu.bot_uuid,
            s.expires_at,
            CASE WHEN s.expires_at <= now() + INTERVAL '1 day' THEN 2 ELSE 1 END::SMALLINT AS stage
        FROM subscriptions s
        JOIN users u      ON u.id = s.user_id AND NOT u.is_banned
        JOIN bot_users bu ON bu.user_id = u.id
        JOIN tg_bots b    ON b.bot_uuid = bu.bot_uuid AND NOT b.is_banned
        WHERE s.expires_at > now()
          AND s.expires_at <= now() + INTERVAL '3 days'
          AND s.reminder_stage < CASE WHEN s.expires_at <= now() + INTERVAL '1 day' THEN 2 ELSE 1 END
        ORDER BY s.id, bu.last_active DESC
        "#,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn set_reminder_stage(subscription_id: i64, stage: i16, pool: &PgPool) -> Result<()> {
    sqlx::query(
        "UPDATE subscriptions SET reminder_stage = GREATEST(reminder_stage, $2) WHERE id = $1",
    )
    .bind(subscription_id)
    .bind(stage)
    .execute(pool)
    .await?;
    Ok(())
}

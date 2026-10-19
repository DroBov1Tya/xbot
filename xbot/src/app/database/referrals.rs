use anyhow::{Error, Result};
use sqlx::{PgPool, Row};
use tracing::{error, info, warn};

pub struct ReferralStats {
    pub ref_count: i32,
    pub bonus_days: i32,
}

pub struct Referrer {
    pub uuid: String,
    pub tg_id: i64,
}

/// Links a new user to the referrer. Users who already had a subscription are not
/// "new" and cannot be attached to someone after the fact.
pub async fn create_referral(referrer_tg_id: i64, referee_tg_id: i64, pool: &PgPool) -> Result<()> {
    if referrer_tg_id == referee_tg_id {
        warn!("⚠️ Попытка самоприглашения, tg_id: {}", referrer_tg_id);
        return Ok(());
    }

    let sql = r#"
        INSERT INTO referrals (referrer_id, referee_id, bonus_days)
        SELECT r.id, e.id, $3
        FROM users r, users e
        WHERE r.tg_id = $1
          AND e.tg_id = $2
          AND NOT EXISTS (SELECT 1 FROM subscriptions s WHERE s.user_id = e.id)
        ON CONFLICT (referee_id) DO NOTHING
    "#;

    sqlx::query(sql)
        .bind(referrer_tg_id)
        .bind(referee_tg_id)
        .bind(crate::config::cfg().referral_bonus_days)
        .execute(pool)
        .await
        .map(|r| {
            if r.rows_affected() > 0 {
                info!(
                    "✅ Реферальная связка создана: {} пригласил {}",
                    referrer_tg_id, referee_tg_id
                );
            } else {
                warn!(
                    "⚠️ Реферальная связка не создана: {} → {} (уже приглашён, не новый или реферер не найден)",
                    referrer_tg_id, referee_tg_id
                );
            }
        })
        .map_err(|e| {
            error!(
                "❌ Создание реферальной связки: {} → {}, Ошибка: {}",
                referrer_tg_id, referee_tg_id, e
            );
            Error::new(e)
        })
}

pub async fn activate_referral(referee_tg_id: i64, pool: &PgPool) -> Result<Option<i64>> {
    let sql = r#"
        UPDATE referrals r
        SET activated = true
        FROM users u
        WHERE r.referrer_id = u.id
          AND r.referee_id = (SELECT id FROM users WHERE tg_id = $1)
          AND r.activated = false
        RETURNING u.tg_id AS referrer_tg_id
    "#;

    sqlx::query(sql)
        .bind(referee_tg_id)
        .fetch_optional(pool)
        .await
        .map(|row| {
            let referrer = row.map(|r| r.get::<i64, _>("referrer_tg_id"));
            if referrer.is_some() {
                info!("✅ Реферал активирован, referee: {}", referee_tg_id);
            }
            referrer
        })
        .map_err(|e| {
            error!(
                "❌ Активация реферала, referee: {}, Ошибка: {}",
                referee_tg_id, e
            );
            Error::new(e)
        })
}

pub async fn get_referral_stats(tg_id: i64, pool: &PgPool) -> Result<ReferralStats> {
    let sql = r#"
        SELECT
            COUNT(r.id)::int                                                    AS ref_count,
            COALESCE(SUM(r.bonus_days) FILTER (WHERE r.activated = true), 0)::int AS bonus_days
        FROM referrals r
        JOIN users u ON u.id = r.referrer_id
        WHERE u.tg_id = $1
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .fetch_one(pool)
        .await
        .map(|row| {
            info!("✅ Получение реферальной статистики, tg_id: {}", tg_id);
            ReferralStats {
                ref_count: row.get("ref_count"),
                bonus_days: row.get("bonus_days"),
            }
        })
        .map_err(|e| {
            error!(
                "❌ Получение реферальной статистики, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn get_referrer(referee_tg_id: i64, pool: &PgPool) -> Result<Option<Referrer>> {
    let row: Option<(String, i64)> = sqlx::query_as(
        r#"
        SELECT u_ref.uuid, u_ref.tg_id
        FROM referrals r
        JOIN users u     ON u.id = r.referee_id
        JOIN users u_ref ON u_ref.id = r.referrer_id
        WHERE u.tg_id = $1
        "#,
    )
    .bind(referee_tg_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|(uuid, tg_id)| Referrer { uuid, tg_id }))
}

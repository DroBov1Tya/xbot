use anyhow::Result;
use sqlx::{PgPool, Postgres, Transaction};
use tracing::{info, warn};

pub struct ReferralStats {
    pub ref_count: i64,
    pub bonus_days: i64,
}

/// Links a new user to the referrer. Users who already had a subscription are not
/// "new" and cannot be attached to someone after the fact.
pub async fn create(
    referrer_tg_id: i64,
    referee_tg_id: i64,
    bonus_days: i32,
    pool: &PgPool,
) -> Result<bool> {
    if referrer_tg_id == referee_tg_id {
        warn!("⚠️ Попытка самоприглашения, tg_id: {}", referrer_tg_id);
        return Ok(false);
    }

    let created = sqlx::query(
        r#"
        INSERT INTO referrals (referrer_id, referee_id, bonus_days)
        SELECT r.id, e.id, $3
        FROM users r, users e
        WHERE r.tg_id = $1
          AND e.tg_id = $2
          AND NOT EXISTS (SELECT 1 FROM subscriptions s WHERE s.user_id = e.id)
        ON CONFLICT (referee_id) DO NOTHING
        "#,
    )
    .bind(referrer_tg_id)
    .bind(referee_tg_id)
    .bind(bonus_days)
    .execute(pool)
    .await?
    .rows_affected()
        > 0;

    if created {
        info!(
            "✅ Реферальная связка создана: {} пригласил {}",
            referrer_tg_id, referee_tg_id
        );
    }
    Ok(created)
}

pub struct Referrer {
    pub user_id: i64,
    pub tg_id: i64,
}

pub async fn get_referrer<'e>(
    referee_tg_id: i64,
    db: impl sqlx::PgExecutor<'e>,
) -> Result<Option<Referrer>> {
    let row: Option<(i64, i64)> = sqlx::query_as(
        r#"
        SELECT u_ref.id, u_ref.tg_id
        FROM referrals r
        JOIN users u     ON u.id = r.referee_id
        JOIN users u_ref ON u_ref.id = r.referrer_id
        WHERE u.tg_id = $1
        "#,
    )
    .bind(referee_tg_id)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|(user_id, tg_id)| Referrer { user_id, tg_id }))
}

/// Marks the referral as paid on the referee's first payment.
/// Returns the referrer's Telegram id only the first time.
pub async fn activate(
    referee_tg_id: i64,
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Option<i64>> {
    let referrer = sqlx::query_scalar(
        r#"
        UPDATE referrals r
        SET activated = true
        FROM users e, users u_ref
        WHERE e.tg_id = $1
          AND r.referee_id = e.id
          AND u_ref.id = r.referrer_id
          AND NOT r.activated
        RETURNING u_ref.tg_id
        "#,
    )
    .bind(referee_tg_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(referrer)
}

pub async fn stats(tg_id: i64, pool: &PgPool) -> Result<ReferralStats> {
    let (ref_count, bonus_days): (i64, i64) = sqlx::query_as(
        r#"
        SELECT
            count(r.id),
            COALESCE(sum(r.bonus_days) FILTER (WHERE r.activated), 0)
        FROM referrals r
        JOIN users u ON u.id = r.referrer_id
        WHERE u.tg_id = $1
        "#,
    )
    .bind(tg_id)
    .fetch_one(pool)
    .await?;
    Ok(ReferralStats {
        ref_count,
        bonus_days,
    })
}

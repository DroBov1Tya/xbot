use anyhow::Result;
use sqlx::{PgPool, Postgres, Transaction};

pub async fn create(code: &str, duration_days: i32, pool: &PgPool) -> Result<()> {
    sqlx::query("INSERT INTO vouchers (code, duration_days) VALUES ($1, $2)")
        .bind(code)
        .bind(duration_days)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn exists(code: &str, pool: &PgPool) -> Result<bool> {
    let exists = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM vouchers WHERE code = $1)")
        .bind(code)
        .fetch_one(pool)
        .await?;
    Ok(exists)
}

/// Takes one use of the voucher for this user inside `tx`.
/// Returns the voucher duration, or `None` when it is unknown, used up, expired,
/// or was already redeemed by this user. The row stays locked until `tx` ends,
/// so concurrent redemptions of the same code are serialized.
pub async fn claim(
    code: &str,
    tg_id: i64,
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Option<i32>> {
    let claimed: Option<(i32, i32)> = sqlx::query_as(
        r#"
        UPDATE vouchers v
        SET used_count = v.used_count + 1
        FROM users u
        WHERE v.code = $1
          AND u.tg_id = $2
          AND v.used_count < v.max_uses
          AND (v.expires_at IS NULL OR v.expires_at > now())
          AND NOT EXISTS (
              SELECT 1 FROM voucher_uses vu
              WHERE vu.voucher_id = v.id AND vu.user_id = u.id
          )
        RETURNING v.id, v.duration_days
        "#,
    )
    .bind(code)
    .bind(tg_id)
    .fetch_optional(&mut **tx)
    .await?;

    let Some((voucher_id, days)) = claimed else {
        return Ok(None);
    };

    sqlx::query(
        "INSERT INTO voucher_uses (voucher_id, user_id) SELECT $1, id FROM users WHERE tg_id = $2",
    )
    .bind(voucher_id)
    .bind(tg_id)
    .execute(&mut **tx)
    .await?;

    Ok(Some(days))
}

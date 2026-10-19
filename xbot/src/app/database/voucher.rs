use anyhow::{Error, Result};
use sqlx::{PgPool, Postgres, Row, Transaction};
use tracing::{error, info};

// ─── Create ───────────────────────────────────────────────────────────────────

pub async fn create_voucher(code: String, duration_days: i32, pool: &PgPool) -> Result<()> {
    let sql = r#"
        INSERT INTO vouchers (code, duration_days, max_uses, used_count)
        VALUES ($1, $2, 1, 0)
    "#;

    sqlx::query(sql)
        .bind(&code)
        .bind(duration_days)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Создание ваучера, Код: {}, Дней: {}",
                code, duration_days
            )
        })
        .map_err(|e| {
            error!("❌ Создание ваучера, Код: {}, Ошибка: {}", code, e);
            Error::new(e)
        })
}

// ─── Check ────────────────────────────────────────────────────────────────────

pub async fn check_voucher_status(code: String, pool: &PgPool) -> Result<Option<bool>> {
    let sql = r#"
        SELECT
            used_count,
            max_uses,
            expires_at
        FROM vouchers
        WHERE code = $1
    "#;

    match sqlx::query(sql).bind(&code).fetch_optional(pool).await {
        Ok(Some(row)) => {
            let used_count: i32 = row.get("used_count");
            let max_uses: i32 = row.get("max_uses");
            let expires_at: Option<chrono::DateTime<chrono::Utc>> = row.get("expires_at");

            let is_expired = expires_at.map(|e| e < chrono::Utc::now()).unwrap_or(false);

            let is_used = used_count >= max_uses || is_expired;

            info!(
                "✅ Проверка ваучера, Код: {}, used: {}/{}, expired: {}",
                code, used_count, max_uses, is_expired
            );
            Ok(Some(is_used))
        }
        Ok(None) => {
            info!("⚠️ Ваучер не найден, Код: {}", code);
            Ok(None)
        }
        Err(e) => {
            error!("❌ Проверка ваучера, Код: {}, Ошибка: {}", code, e);
            Err(Error::new(e))
        }
    }
}

// ─── Redeem ──────────────────────────────────────────────────────────────────

/// Takes one use of the voucher for this user inside `tx`.
/// Returns the voucher duration, or `None` when it is unknown, used up, expired,
/// or was already redeemed by this user. The row stays locked until `tx` ends,
/// so concurrent redemptions of the same code are serialized.
pub async fn claim(
    tx: &mut Transaction<'_, Postgres>,
    code: &str,
    tg_id: i64,
) -> Result<Option<i32>> {
    let claimed: Option<(i32, i32)> = sqlx::query_as(
        r#"
        UPDATE vouchers v
        SET used_count = v.used_count + 1
        FROM users u
        WHERE v.code = $1
          AND u.tg_id = $2
          AND v.used_count < v.max_uses
          AND (v.expires_at IS NULL OR v.expires_at > NOW())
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
        r#"
        INSERT INTO voucher_uses (voucher_id, user_id)
        SELECT $1, id FROM users WHERE tg_id = $2
        "#,
    )
    .bind(voucher_id)
    .bind(tg_id)
    .execute(&mut **tx)
    .await?;

    Ok(Some(days))
}

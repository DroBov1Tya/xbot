// database/voucher.rs

use anyhow::{Error, Result};
use sqlx::{PgPool, Row};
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

// ─── Get duration ─────────────────────────────────────────────────────────────

pub async fn get_voucher_days(code: &str, pool: &PgPool) -> Result<i32> {
    let row: Option<(Option<i32>,)> = sqlx::query_as(
        r#"
        SELECT duration_days
        FROM vouchers
        WHERE code = $1
          AND used_count < max_uses
          AND (expires_at IS NULL OR expires_at > NOW())
        "#,
    )
    .bind(code)
    .fetch_optional(pool)
    .await?;

    match row {
        Some((Some(days),)) => Ok(days),
        Some((None,)) => Err(anyhow::anyhow!(
            "Ваучер не содержит duration_days: {}",
            code
        )),
        None => Err(anyhow::anyhow!(
            "Ваучер не найден, просрочен или исчерпан: {}",
            code
        )),
    }
}

// ─── Mark used ─────────────────────────────────────────────────────────────

pub async fn mark_voucher_used(tg_id: i64, code: &str, pool: &PgPool) -> Result<()> {
    let mut tx = pool.begin().await?;

    sqlx::query("UPDATE vouchers SET used_count = used_count + 1 WHERE code = $1")
        .bind(code)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        r#"
        INSERT INTO voucher_uses (voucher_id, user_id)
        SELECT v.id, u.id
        FROM vouchers v
        JOIN users u ON u.tg_id = $1
        WHERE v.code = $2
        "#,
    )
    .bind(tg_id)
    .bind(code)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

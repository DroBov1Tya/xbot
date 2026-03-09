// database/voucher.rs

use anyhow::{Error, Result};
use sqlx::{PgPool, Row};
use tracing::{error, info};

// ─── Create ───────────────────────────────────────────────────────────────────

pub async fn create_voucher(code: String, duration_days: i32, pool: &PgPool) -> Result<()> {
    let sql = r#"
        INSERT INTO vouchers (code, discount_type, value, max_uses, used_count)
        VALUES ($1, 'days', $2, 1, 0)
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

pub async fn get_voucher_days(code: &str, pool: &PgPool) -> Result<i64> {
    let sql = r#"
        SELECT value FROM vouchers WHERE code = $1
    "#;

    sqlx::query(sql)
        .bind(code)
        .fetch_one(pool)
        .await
        .map(|row| {
            let days: i32 = row.get("value");
            days as i64
        })
        .map_err(|e| {
            error!(
                "❌ Получение длительности ваучера, Код: {}, Ошибка: {}",
                code, e
            );
            Error::new(e)
        })
}

// ─── Activate ─────────────────────────────────────────────────────────────────

pub async fn activate_voucher(tg_id: i64, code: &str, pool: &PgPool) -> Result<()> {
    let days = get_voucher_days(code, pool).await?;

    let user_id: i64 = sqlx::query("SELECT id FROM users WHERE tg_id = $1")
        .bind(tg_id)
        .fetch_one(pool)
        .await
        .map(|row| row.get("id"))
        .map_err(|e| {
            error!("❌ Получение user_id, tg_id: {}, Ошибка: {}", tg_id, e);
            Error::new(e)
        })?;

    let voucher_id: i32 = sqlx::query("SELECT id FROM vouchers WHERE code = $1")
        .bind(code)
        .fetch_one(pool)
        .await
        .map(|row| row.get("id"))
        .map_err(|e| {
            error!("❌ Получение voucher_id, Код: {}, Ошибка: {}", code, e);
            Error::new(e)
        })?;

    let sql_sub = r#"
        INSERT INTO subscriptions (user_id, status, expires_at)
        VALUES (
            $1,
            'active',
            COALESCE(
                (SELECT expires_at FROM subscriptions
                 WHERE user_id = $1 AND status = 'active'
                 ORDER BY expires_at DESC LIMIT 1),
                NOW()
            ) + ($2 || ' days')::INTERVAL
        )
        ON CONFLICT DO NOTHING
    "#;

    sqlx::query(sql_sub)
        .bind(user_id)
        .bind(days.to_string())
        .execute(pool)
        .await
        .map_err(|e| {
            error!(
                "❌ Создание подписки через ваучер, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })?;

    sqlx::query("UPDATE vouchers SET used_count = used_count + 1 WHERE id = $1")
        .bind(voucher_id)
        .execute(pool)
        .await
        .map_err(|e| {
            error!("❌ Инкремент used_count, Код: {}, Ошибка: {}", code, e);
            Error::new(e)
        })?;

    sqlx::query(
        "INSERT INTO voucher_uses (voucher_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(voucher_id)
    .bind(user_id)
    .execute(pool)
    .await
    .map_err(|e| {
        error!("❌ Запись voucher_uses, Код: {}, Ошибка: {}", code, e);
        Error::new(e)
    })?;

    info!(
        "✅ Ваучер активирован, tg_id: {}, Код: {}, Дней: {}",
        tg_id, code, days
    );
    Ok(())
}

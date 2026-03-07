use anyhow::{Error, Result};
use sqlx::Row;
use sqlx::postgres::PgPool;
use tracing::{error, info, warn};

// ─── Helpers ──────────────────────────────────────────────────────────────────

async fn sync_sequence(pool: &PgPool) {
    let sql = r#"
        SELECT setval(
            'users_id_seq',
            (SELECT COALESCE(MAX(id), 1) FROM users)
        );
    "#;

    match sqlx::query(sql).execute(pool).await {
        Ok(_) => info!("✅ Действие: Синхронизация id для users, Результат: Успешно"),
        Err(e) => error!(
            "❌ Действие: Синхронизация id для users, Результат: Провал, Ошибка: {}",
            e
        ),
    }
}

// ─── User ─────────────────────────────────────────────────────────────────────

pub async fn user_create(
    tg_id: i64,
    username: Option<&str>,
    full_name: &str,
    current_time: i64,
    pool: &PgPool,
) -> Result<()> {
    let sql = r#"
        INSERT INTO users (tg_id, username, full_name, lang, created_at)
        VALUES ($1, $2, $3, 'en', NOW())
        ON CONFLICT (tg_id) DO NOTHING
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .bind(username)
        .bind(full_name)
        .execute(pool)
        .await
        .map(|_| info!("✅ Действие: Создание пользователя, tg_id: {}", tg_id))
        .map_err(|e| {
            error!(
                "❌ Действие: Создание пользователя, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}
pub async fn get_user_info(tg_id: i64, pool: &PgPool) -> Result<bool> {
    let sql = r#"
        SELECT id FROM users WHERE tg_id = $1;
    "#;

    match sqlx::query(sql).bind(tg_id).fetch_optional(pool).await {
        Ok(Some(_)) => {
            info!(
                "✅ Действие: Получение информации о пользователе, Результат: Найден, tg_id: {}",
                tg_id
            );
            Ok(true)
        }
        Ok(None) => {
            warn!(
                "⚠️ Действие: Получение информации о пользователе, Результат: Не найден, tg_id: {}",
                tg_id
            );
            Ok(false)
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение информации о пользователе, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Err(Error::new(e))
        }
    }
}

pub async fn is_admin(tg_id: i64, pool: &PgPool) -> Result<bool> {
    let sql = r#"
        SELECT is_admin FROM users WHERE tg_id = $1;
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .fetch_one(pool)
        .await
        .map(|row| row.get::<bool, _>("is_admin"))
        .map_err(|e| {
            error!(
                "❌ Действие: Проверка прав администратора, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn get_user_subscription_info(tg_id: i64, pool: &PgPool) -> Result<Option<chrono::DateTime<chrono::Utc>>> {
    let sql = r#"
        SELECT s.expires_at
        FROM subscriptions s
        JOIN users u ON u.id = s.user_id
        WHERE u.tg_id = $1
          AND s.status = 'active'
          AND s.expires_at > NOW()
        ORDER BY s.expires_at DESC
        LIMIT 1
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .fetch_optional(pool)   // ↓ не падаем если строки нет
        .await
        .map(|row| row.and_then(|r| r.get("expires_at")))
        .map_err(|e| {
            error!("❌ Получение подписки, tg_id: {}, Ошибка: {}", tg_id, e);
            Error::new(e)
        })
}

pub async fn set_language(tg_id: i64, lang: String, pool: &PgPool) -> Result<()> {
    let sql = r#"
        UPDATE users SET lang = $1 WHERE tg_id = $2;
    "#;

    sqlx::query(sql)
        .bind(&lang)
        .bind(tg_id)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Смена языка, Результат: Успешно, tg_id: {}, Язык: {}",
                tg_id, lang
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Смена языка, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn get_user_language(tg_id: i64, pool: &PgPool) -> Result<String> {
    let sql = r#"
        SELECT lang FROM users WHERE tg_id = $1;
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            error!(
                "❌ Действие: Получение языка, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
        .and_then(|row| {
            let lang: String = row.try_get("lang")?;
            info!(
                "✅ Действие: Получение языка, Результат: Успешно, tg_id: {}",
                tg_id
            );
            Ok(lang)
        })
}

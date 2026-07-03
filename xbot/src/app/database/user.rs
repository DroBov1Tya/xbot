use anyhow::{Context, Error, Result};
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sqlx::Row;
use sqlx::postgres::PgPool;
use tracing::{error, info, warn};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub uuid: String,
    pub tg_id: i64,
    pub balance: Decimal,
    pub username: Option<String>,
    pub full_name: Option<String>,
    pub lang: String,
    pub is_banned: bool,
    pub is_admin: bool,
    pub trial_used: bool,
    pub referrer_id: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub tos_accepted: bool,
}

#[derive(Debug)]
pub struct Subscription {
    pub id: i64,
    pub user_id: i64,
    pub plan_id: Option<i32>,
    pub rw_username: String,
    pub rw_uuid: Option<Uuid>,
    pub status: String,
    pub expires_at: Option<DateTime<Utc>>,
}

pub struct SubInfo {
    pub rw_uuid: Option<Uuid>,
    pub expires_at: Option<DateTime<Utc>>,
}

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
    let uuid = Uuid::new_v4().to_string();

    let sql = r#"
        INSERT INTO users (uuid, tg_id, username, full_name, lang)
        VALUES ($1, $2, $3, $4, 'en')
        ON CONFLICT (tg_id) DO NOTHING
    "#;

    sqlx::query(sql)
        .bind(&uuid)
        .bind(tg_id)
        .bind(username)
        .bind(full_name)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Регистрация пользователя, tg_id: {}, uuid: {}",
                tg_id, uuid
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Регистрация пользователя, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn register_user_activity(pool: &PgPool, tg_id: i64, bot_uuid: &str) -> Result<()> {
    let sql = r#"
        INSERT INTO bot_users (bot_uuid, tg_id, last_active)
        VALUES ($1, $2, NOW())
        ON CONFLICT (bot_uuid, tg_id) 
        DO UPDATE SET last_active = NOW()
    "#;

    sqlx::query(sql)
        .bind(bot_uuid)
        .bind(tg_id)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn get_user_info(tg_id: i64, pool: &PgPool) -> Result<Option<User>> {
    let sql = r#"
        SELECT * FROM users WHERE tg_id = $1;
    "#;

    match sqlx::query_as::<_, User>(sql)
        .bind(tg_id)
        .fetch_optional(pool)
        .await
    {
        Ok(Some(user)) => {
            info!(
                "✅ Действие: Получение информации о пользователе, Результат: Найден, tg_id: {}",
                tg_id
            );
            Ok(Some(user))
        }
        Ok(None) => {
            warn!(
                "⚠️ Действие: Получение информации о пользователе, Результат: Не найден, tg_id: {}",
                tg_id
            );
            Ok(None)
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

pub async fn get_user_id(tg_id: i64, pool: &PgPool) -> Result<bool> {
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

pub async fn get_user_subscription_info(
    tg_id: i64,
    pool: &PgPool,
) -> Result<Option<chrono::DateTime<chrono::Utc>>> {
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
        .fetch_optional(pool)
        .await
        .map(|row| row.and_then(|r| r.get("expires_at")))
        .map_err(|e| {
            error!("❌ Получение подписки, tg_id: {}, Ошибка: {}", tg_id, e);
            Error::new(e)
        })
}

pub async fn get_sub_for_update(
    tg_id: i64,
    pool: &PgPool,
) -> Result<Option<(uuid::Uuid, DateTime<Utc>)>> {
    let row: Option<(String, DateTime<Utc>)> = sqlx::query_as(
        r#"
        SELECT s.rw_uuid, s.expires_at
        FROM subscriptions s
        JOIN users u ON u.id = s.user_id
        WHERE u.tg_id = $1
          AND s.status = 'active'
        ORDER BY s.expires_at DESC
        LIMIT 1
        "#,
    )
    .bind(tg_id)
    .fetch_optional(pool)
    .await?;

    Ok(match row {
        Some((uuid_str, expire)) => {
            let uuid = uuid::Uuid::parse_str(&uuid_str)
                .with_context(|| format!("Невалидный rw_uuid: {}", uuid_str))?;
            Some((uuid, expire))
        }
        None => None,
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

pub async fn set_tos_accepted(tg_id: i64, pool: &PgPool) -> Result<()> {
    let sql = r#"
        UPDATE users SET tos_accepted = true WHERE tg_id = $1;
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Принятие TOS, Результат: Успешно, tg_id: {}",
                tg_id
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Принятие TOS, Результат: Провал, tg_id: {}, Ошибка: {}",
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

pub async fn get_trial_used(tg_id: i64, pool: &PgPool) -> Result<bool> {
    let sql = r#"
        SELECT trial_used FROM users WHERE tg_id = $1
    "#;

    sqlx::query_scalar(sql)
        .bind(tg_id)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            error!(
                "❌ Действие: Получение trial_used, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn set_trial_used(tg_id: i64, pool: &PgPool) -> Result<()> {
    let sql = r#"
        UPDATE users SET trial_used = true WHERE tg_id = $1
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Активация триала, Результат: Успешно, tg_id: {}",
                tg_id
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Активация триала, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

// ─── Subscriptions ────────────────────────────────────────────────────────────

pub async fn upsert_subscription(
    tg_id: i64,
    rw_uuid: &String,
    rw_username: &str,
    sub_url: &str,
    plan_id: Option<i32>,
    expire_at: DateTime<Utc>,
    pool: &PgPool,
) -> Result<()> {
    let sql = r#"
        INSERT INTO subscriptions (
            user_id, plan_id, rw_username, sub_url, rw_uuid, status, expires_at, notified_expiry
        )
        VALUES (
            (SELECT id FROM users WHERE tg_id = $1),
            $2, $3, $4, $5, 'active', $6, false
        )
        ON CONFLICT (user_id) 
        DO UPDATE SET 
            plan_id = EXCLUDED.plan_id,
            rw_username = EXCLUDED.rw_username,
            sub_url = EXCLUDED.sub_url,
            rw_uuid = EXCLUDED.rw_uuid,
            status = 'active',
            expires_at = EXCLUDED.expires_at,
            notified_expiry = false
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .bind(plan_id)
        .bind(rw_username)
        .bind(sub_url)
        .bind(rw_uuid)
        .bind(expire_at)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Upsert подписки, Результат: Успешно, tg_id: {}",
                tg_id
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Upsert подписки, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn get_subscription_rw_uuid(tg_id: i64, pool: &PgPool) -> Result<Option<Uuid>> {
    let sql = r#"
        SELECT s.rw_uuid
        FROM subscriptions s
        JOIN users u ON u.id = s.user_id
        WHERE u.tg_id = $1
    "#;

    sqlx::query_scalar(sql)
        .bind(tg_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| {
            error!(
                "❌ Действие: Получение rw_uuid, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn set_subscription_status(tg_id: i64, status: &str, pool: &PgPool) -> Result<()> {
    let sql = r#"
        UPDATE subscriptions
        SET status = $1
        WHERE user_id = (SELECT id FROM users WHERE tg_id = $2)
    "#;

    sqlx::query(sql)
        .bind(status)
        .bind(tg_id)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Смена статуса подписки, Результат: Успешно, tg_id: {}, Статус: {}",
                tg_id, status
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Смена статуса подписки, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn mark_expiry_notified(tg_id: i64, pool: &PgPool) -> Result<()> {
    let sql = r#"
        UPDATE subscriptions
        SET notified_expiry = true
        WHERE user_id = (SELECT id FROM users WHERE tg_id = $1)
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .execute(pool)
        .await
        .map(|_| {
            info!(
                "✅ Действие: Пометка уведомления об истечении, Результат: Успешно, tg_id: {}",
                tg_id
            );
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Пометка уведомления об истечении, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn get_subscription_sub_url(tg_id: i64, pool: &PgPool) -> Result<Option<String>> {
    let sql = r#"
        SELECT s.sub_url
        FROM subscriptions s
        JOIN users u ON u.id = s.user_id
        WHERE u.tg_id = $1
    "#;

    sqlx::query(sql)
        .bind(tg_id)
        .fetch_optional(pool)
        .await
        .map(|row_opt| {
            row_opt.map(|row| {
                let url: String = row.get("sub_url");
                info!(
                    "✅ Действие: Получение sub_url, Результат: Успешно, tg_id: {}",
                    tg_id
                );
                url
            })
        })
        .map_err(|e| {
            error!(
                "❌ Действие: Получение sub_url, Результат: Провал, tg_id: {}, Ошибка: {}",
                tg_id, e
            );
            Error::new(e)
        })
}

pub async fn add_balance(user_uuid: &str, amount: Decimal, pool: &PgPool) -> Result<()> {
    sqlx::query(r#"UPDATE users SET balance = balance + $1 WHERE uuid = $2"#)
        .bind(amount)
        .bind(user_uuid)
        .execute(pool)
        .await
        .map(|_| {
            info!("✅ Баланс начислен uuid={} amount={}", user_uuid, amount);
        })
        .map_err(|e| {
            error!("❌ add_balance uuid={} err={}", user_uuid, e);
            Error::new(e)
        })
}

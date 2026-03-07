use sqlx::postgres::PgPool;
use sqlx::Row;
use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info, warn};

pub async fn sync_sequence(pg_conn: &PgPool) {
    let sql = r#"
    SELECT setval(
        'users_id_seq', 
        (SELECT COALESCE(MAX(id), 1) FROM users)
    );
    "#;

    match sqlx::query(sql).execute(pg_conn).await {
        Ok(_) => info!("✅ Действие: Синхронизация id для users, Результат: Успешно"),
        Err(e) => error!(
            "❌ ✅ Действие: Синхронизация id для users, Результат: Провал, Ошибка: {}",
            e
        ),
    }
}

pub async fn user_create(
    tgid: String,
    subscription: i64,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
        INSERT INTO users 
        (tgid, is_banned, subscription) 
        VALUES ($1, $2, $3)
        ON CONFLICT (id) DO NOTHING;
    "#;

    let _ = sync_sequence(pg_conn).await;

    match sqlx::query(sql)
        .bind(&tgid)
        .bind(false)
        .bind(subscription)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!(
                "✅ Действие: создание пользователя, Результат: Успешно, TGID: {}",
                tgid
            );
            Ok(())
        }
        Err(e) => {
            error!(
                "❌ Действие: создание пользователя, Результат: Провал. Ошибка при создании пользователя {}: {}",
                tgid, e
            );
            Err(Box::new(e))
        }
    }
}

pub async fn get_user_info(tgid: String, pg_conn: &PgPool) -> Result<bool, Box<dyn Error>> {
    let sql = r#"
        SELECT * 
        FROM users 
        WHERE tgid = $1;
    "#;

    match sqlx::query(sql)
        .bind(&tgid)
        .fetch_optional(pg_conn)
        .await
    {
        Ok(Some(_)) => {
            info!(
                "✅ Действие: Получение информации о пользователе, Результат: Успешно, TGID: {}",
                tgid
            );
            Ok(true)
        }
        Ok(None) => {
            warn!(
                "⚠️ Действие: Получение информации о пользователе, Результат: Не найден, TGID: {}",
                tgid
            );
            Ok(false)
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение информации о пользователе, Результат: Ошибка: {}",
                e
            );
            Ok(false)
        }
    }
}

pub async fn is_admin(tgid: String, pg_conn: &PgPool) -> Result<bool, Box<dyn Error>> {
    let sql = r#"
    SELECT is_admin
    FROM users
    WHERE tgid = $1
    "#;

    let row = sqlx::query(sql).bind(&tgid).fetch_one(pg_conn).await;

    match row {
        Ok(row) => {
            let is_admin: bool = row.get("is_admin");
            Ok(is_admin)
        }
        Err(e) => {
            error!("❌ Ошибка при проверке на админа: {}", e);
            Ok(false)
        }
    }
}

pub async fn get_user_subscription(tgid: String, pg_conn: &PgPool) -> Result<i64, Box<dyn Error>> {
    let sql = r#"
        SELECT subscription FROM users WHERE tgid = $1;
    "#;

    match sqlx::query(sql).bind(&tgid).fetch_one(pg_conn).await {
        Ok(row) => {
            let subscription_time: i64 = row.get("subscription");

            info!(
                "✅ Действие: Получение информации о времени подписки пользователя, Результат: Успешно, Подписка: {}",
                subscription_time
            );
            Ok(subscription_time)
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение информации о времени подписки пользователя, Результат: Ошибка: {}",
                e
            );
            Err(Box::new(e))
        }
    }
}

pub async fn choose_language(
    tgid: String,
    language: String,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    UPDATE users
    SET lang = $1
    WHERE tgid = $2
    "#;

    match sqlx::query(sql)
        .bind(language)
        .bind(tgid)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!("✅ Действие: Изменение языка пользователя, Результат: Успешно");
            Ok(())
        }
        Err(e) => {
            error!(
                "❌ Действие: Изменение языка пользователя, Результат: Провал, Ошибка: {}",
                e
            );
            Err(Box::new(e))
        }
    }
}

pub async fn get_user_language(tgid: String, pg_conn: &PgPool) -> Result<String, Box<dyn Error>> {
    let sql = r#"
    SELECT lang
    FROM users
    WHERE tgid = $1;
    "#;
    match sqlx::query(sql).bind(tgid).fetch_one(pg_conn).await {
        Ok(row) => {
            let language: String = row.try_get("lang")?;
            info!("✅ Действие: Получение языка пользователя, Результат: Успешно");
            Ok(language)
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение языка пользователя, Результат: Провал, Ошибка: {}",
                e
            );
            Err(Box::new(e))
        }
    }
}
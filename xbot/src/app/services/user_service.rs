use anyhow::{Context, Error, Result, anyhow};
use sqlx::PgPool;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info, warn};

use crate::app::bot::utils::register::TelegramUser;
use crate::app::database::user;

// ─── User Service ─────────────────────────────────────────────────────────────

pub async fn user_create(user: &TelegramUser, pool: &PgPool, bot_uuid: String) -> Result<()> {
    let current_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("❌ Системное время раньше UNIX_EPOCH")?
        .as_secs() as i64
        + 86_400;

    user::user_create(
        user.tg_id,
        user.username.as_deref(),
        &user.full_name,
        current_time,
        pool,
    )
    .await
    .with_context(|| format!("❌ Действие: Создание пользователя, tg_id: {}", user.tg_id))?;

    user::register_user_activity(pool, user.tg_id, bot_uuid.as_str())
        .await
        .with_context(|| {
            format!(
                "❌ Действие: Добавление пользователя в группу бота, tg_id: {}",
                user.tg_id
            )
        })?;

    info!(
        "✅ Действие: Создание пользователя, Результат: Успешно, tg_id: {}",
        user.tg_id
    );
    Ok(())
}

pub async fn get_user_id(tg_id: i64, pool: &PgPool) -> Result<bool> {
    user::get_user_id(tg_id, pool)
        .await
        .with_context(|| format!("❌ Действие: Получение id пользователя, tg_id: {}", tg_id))
}

pub async fn get_user_info(tg_id: i64, pool: &PgPool) -> Result<user::User> {
    let sql = r#"
        SELECT * FROM users WHERE tg_id = $1;
    "#;

    match sqlx::query_as::<_, user::User>(sql)
        .bind(tg_id)
        .fetch_optional(pool)
        .await
    {
        Ok(Some(user)) => {
            info!(
                "✅ Действие: Получение информации о пользователе, Результат: Найден, tg_id: {}",
                tg_id
            );
            Ok(user)
        }
        Ok(None) => {
            warn!(
                "⚠️ Действие: Получение информации о пользователе, Результат: Не найден, tg_id: {}",
                tg_id
            );
            Err(anyhow!("Пользователь с tg_id {} не найден", tg_id))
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

pub async fn set_language(tg_id: i64, language: String, pool: &PgPool) -> Result<()> {
    user::set_language(tg_id, language.clone(), pool)
        .await
        .with_context(|| {
            format!(
                "❌ Действие: Смена языка пользователя, tg_id: {}, Язык: {}",
                tg_id, language
            )
        })?;

    info!(
        "✅ Действие: Смена языка пользователя, Результат: Успешно, tg_id: {}",
        tg_id
    );
    Ok(())
}

pub async fn get_user_language(tg_id: i64, pool: &PgPool) -> Result<String> {
    user::get_user_language(tg_id, pool).await.with_context(|| {
        format!(
            "❌ Действие: Получение языка пользователя, tg_id: {}",
            tg_id
        )
    })
}

pub async fn get_user_subscription_info(
    tg_id: i64,
    pool: &PgPool,
) -> Result<Option<chrono::DateTime<chrono::Utc>>> {
    user::get_user_subscription_info(tg_id, pool)
        .await
        .with_context(|| format!("❌ Действие: Получение времени подписки, tg_id: {}", tg_id))
}

pub async fn is_admin(tg_id: i64, pool: &PgPool) -> Result<bool> {
    user::is_admin(tg_id, pool).await.with_context(|| {
        format!(
            "❌ Действие: Проверка прав администратора, tg_id: {}",
            tg_id
        )
    })
}

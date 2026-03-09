use anyhow::{Context, Result};
use sqlx::PgPool;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::info;

use crate::app::bot::utils::register::TelegramUser;
use crate::app::database::user;

// ─── User Service ─────────────────────────────────────────────────────────────

pub async fn user_create(user: &TelegramUser, pool: &PgPool) -> Result<()> {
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

    info!(
        "✅ Действие: Создание пользователя, Результат: Успешно, tg_id: {}",
        user.tg_id
    );
    Ok(())
}

pub async fn get_user_info(tg_id: i64, pool: &PgPool) -> Result<bool> {
    user::get_user_info(tg_id, pool).await.with_context(|| {
        format!(
            "❌ Действие: Получение информации о пользователе, tg_id: {}",
            tg_id
        )
    })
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
    user::get_user_language(tg_id, pool)
        .await
        .with_context(|| format!("❌ Действие: Получение языка пользователя, tg_id: {}", tg_id))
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
    user::is_admin(tg_id, pool)
        .await
        .with_context(|| format!("❌ Действие: Проверка прав администратора, tg_id: {}", tg_id))
}

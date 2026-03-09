use anyhow::{Context, Result};
use sqlx::PgPool;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info};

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
        user.tgid,
        user.username.as_deref(),
        &user.full_name,
        current_time,
        pool,
    )
    .await
    .with_context(|| format!("❌ Действие: Создание пользователя, TGID: {}", user.tgid))?;

    info!(
        "✅ Действие: Создание пользователя, Результат: Успешно, TGID: {}",
        user.tgid
    );
    Ok(())
}

pub async fn get_user_info(tgid: i64, pool: &PgPool) -> Result<bool> {
    user::get_user_info(tgid, pool).await.with_context(|| {
        format!(
            "❌ Действие: Получение информации о пользователе, TGID: {}",
            tgid
        )
    })
}

pub async fn set_language(tgid: i64, language: String, pool: &PgPool) -> Result<()> {
    user::set_language(tgid, language.clone(), pool)
        .await
        .with_context(|| {
            format!(
                "❌ Действие: Смена языка пользователя, TGID: {}, Язык: {}",
                tgid, language
            )
        })?;

    info!(
        "✅ Действие: Смена языка пользователя, Результат: Успешно, TGID: {}",
        tgid
    );
    Ok(())
}

pub async fn get_user_language(tgid: i64, pool: &PgPool) -> Result<String> {
    user::get_user_language(tgid, pool)
        .await
        .with_context(|| format!("❌ Действие: Получение языка пользователя, TGID: {}", tgid))
}

pub async fn get_user_subscription_info(
    tgid: i64,
    pool: &PgPool,
) -> Result<Option<chrono::DateTime<chrono::Utc>>> {
    user::get_user_subscription_info(tgid, pool)
        .await
        .with_context(|| format!("❌ Действие: Получение времени подписки, TGID: {}", tgid))
}

pub async fn is_admin(tgid: i64, pool: &PgPool) -> Result<bool> {
    user::is_admin(tgid, pool)
        .await
        .with_context(|| format!("❌ Действие: Проверка прав администратора, TGID: {}", tgid))
}

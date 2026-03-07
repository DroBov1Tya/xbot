use anyhow::{Context, Result};
use sqlx::postgres::{PgPool, PgPoolOptions};
use tracing::info;

use crate::constants;

pub async fn init_new() -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(50)
        .connect(constants::POSTGRES_DSN)
        .await
        .context("❌ Ошибка подключения к базе данных")?;

    info!("✅ Подключение к базе данных установлено");
    Ok(pool)
}

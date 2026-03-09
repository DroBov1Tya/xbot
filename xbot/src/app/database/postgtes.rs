use anyhow::{Context, Result};
use sqlx::postgres::{PgPool, PgPoolOptions};
use tracing::info;

use crate::constants;

pub async fn init_new() -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(50)
        .connect(&constants::cfg().postgres_dsn)
        .await
        .context("❌ Error when connecting to database")?;

    info!("✅ Database connected successfully");
    Ok(pool)
}

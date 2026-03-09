use anyhow::{Error, Result};
use chrono::DateTime;
use sqlx::PgPool;
use sqlx::Row;
use tracing::{error, info};

pub struct Plan {
    pub id: i32,
    pub duration_days: i32,
    pub traffic_bytes: Option<i64>,
}

pub async fn get_by_id(plan_id: i32, pool: &PgPool) -> Result<Option<Plan>> {
    let row = sqlx::query(r#"SELECT id, duration_days, traffic_bytes FROM plans WHERE id = $1"#)
        .bind(plan_id)
        .fetch_optional(pool)
        .await
        .map_err(|e| {
            error!("❌ Получение плана id={}, Ошибка: {}", plan_id, e);
            Error::new(e)
        })?;

    Ok(row.map(|r| Plan {
        id: r.get("id"),
        duration_days: r.get("duration_days"),
        traffic_bytes: r.get("traffic_bytes"),
    }))
}

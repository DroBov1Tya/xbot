use anyhow::{Error, Result};
use rust_decimal::Decimal;
use sqlx::PgPool;
use sqlx::Row;
use tracing::error;

pub struct PlanWithBotPrice {
    pub id: i32,
    pub name: String,
    pub duration_days: i32,
    pub traffic_bytes: i64,
    pub base_price: Decimal,
    pub bot_price: Decimal,
}

pub async fn get_plans_with_bot_prices(
    bot_uuid: &str,
    pool: &PgPool,
) -> Result<Vec<PlanWithBotPrice>> {
    let rows = sqlx::query(
        r#"
        SELECT 
            p.id,
            p.name,
            p.duration_days,
            p.traffic_bytes,
            p.price                             AS base_price,
            COALESCE(bpp.price, p.price)        AS bot_price
        FROM plans p
        LEFT JOIN bot_plan_prices bpp
            ON p.id = bpp.plan_id
           AND bpp.bot_uuid = $1
        WHERE p.is_active = true
        ORDER BY p.id
        "#,
    )
    .bind(bot_uuid)
    .fetch_all(pool)
    .await
    .map_err(|e| {
        error!("❌ Ошибка получения тарифов для бота {}: {}", bot_uuid, e);
        anyhow::Error::new(e)
    })?;

    let plans = rows
        .into_iter()
        .map(|r| PlanWithBotPrice {
            id: r.get("id"),
            name: r.get("name"),
            duration_days: r.get("duration_days"),
            traffic_bytes: r.get("traffic_bytes"),
            base_price: r.get("base_price"),
            bot_price: r.get("bot_price"),
        })
        .collect();

    Ok(plans)
}

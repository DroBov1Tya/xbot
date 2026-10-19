use anyhow::Result;
use rust_decimal::Decimal;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::app::domain::PlanCode;

#[derive(Debug, Clone, FromRow)]
pub struct PlanWithBotPrice {
    pub id: i32,
    code: String,
    pub name: String,
    pub duration_days: i32,
    pub traffic_bytes: i64,
    pub base_price: Decimal,
    pub bot_price: Decimal,
}

impl PlanWithBotPrice {
    /// `None` for plans that no button refers to.
    pub fn code(&self) -> Option<PlanCode> {
        self.code.parse().ok()
    }
}

/// Active plans with this bot's prices (the base price where the bot has none).
pub async fn with_bot_prices(bot_uuid: Uuid, pool: &PgPool) -> Result<Vec<PlanWithBotPrice>> {
    let plans = sqlx::query_as::<_, PlanWithBotPrice>(
        r#"
        SELECT
            p.id,
            p.code,
            p.name,
            p.duration_days,
            p.traffic_bytes,
            p.price_usd                        AS base_price,
            COALESCE(bpp.price_usd, p.price_usd) AS bot_price
        FROM plans p
        LEFT JOIN bot_plan_prices bpp
            ON p.id = bpp.plan_id
           AND bpp.bot_uuid = $1
        WHERE p.is_active
        ORDER BY p.duration_days
        "#,
    )
    .bind(bot_uuid)
    .fetch_all(pool)
    .await?;
    Ok(plans)
}

pub async fn find(
    bot_uuid: Uuid,
    code: PlanCode,
    pool: &PgPool,
) -> Result<Option<PlanWithBotPrice>> {
    Ok(with_bot_prices(bot_uuid, pool)
        .await?
        .into_iter()
        .find(|p| p.code() == Some(code)))
}

pub async fn find_by_id(
    bot_uuid: Uuid,
    plan_id: i32,
    pool: &PgPool,
) -> Result<Option<PlanWithBotPrice>> {
    Ok(with_bot_prices(bot_uuid, pool)
        .await?
        .into_iter()
        .find(|p| p.id == plan_id))
}

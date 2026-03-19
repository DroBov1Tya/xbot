use anyhow::Result;
use sqlx::PgPool;
use sqlx::Row;
use std::collections::HashMap;
use tracing::error;

pub async fn upsert_rates(rates: &HashMap<String, f64>, pool: &PgPool) {
    let sql = r#"
        INSERT INTO crypto_rates (ticker, usd_price, updated_at)
        VALUES ($1, $2, NOW())
        ON CONFLICT (ticker) DO UPDATE
            SET usd_price  = EXCLUDED.usd_price,
                updated_at = NOW()
    "#;

    for (ticker, price) in rates {
        if let Err(e) = sqlx::query(sql)
            .bind(ticker)
            .bind(price)
            .execute(pool)
            .await
        {
            error!("❌ Обновление курса {}, Ошибка: {}", ticker, e);
        }
    }
}

pub async fn get_rate(ticker: &str, pool: &PgPool) -> Result<f64> {
    let sql = r#"
        SELECT usd_price FROM crypto_rates WHERE ticker = $1
    "#;

    sqlx::query(sql)
        .bind(ticker)
        .fetch_one(pool)
        .await
        .map(|row| row.get::<f64, _>("usd_price"))
        .map_err(|e| {
            error!("❌ Получение курса {}, Ошибка: {}", ticker, e);
            e.into()
        })
}

pub async fn get_all_rates(pool: &PgPool) -> Result<HashMap<String, f64>> {
    let sql = r#"
        SELECT ticker, usd_price FROM crypto_rates
    "#;

    sqlx::query(sql)
        .fetch_all(pool)
        .await
        .map(|rows| {
            rows.iter()
                .map(|row| {
                    (
                        row.get::<String, _>("ticker"),
                        row.get::<f64, _>("usd_price"),
                    )
                })
                .collect()
        })
        .map_err(|e| {
            error!("❌ Получение всех курсов, Ошибка: {}", e);
            e.into()
        })
}

pub async fn upsert_stars_rate(rate: f64, pool: &PgPool) {
    let result = sqlx::query(
        r#"
        INSERT INTO crypto_rates (ticker, usd_price, updated_at)
        VALUES ('XTR', $1, NOW())
        ON CONFLICT (ticker) DO UPDATE
            SET usd_price = EXCLUDED.usd_price,
                updated_at = NOW()
        "#,
    )
    .bind(rate)
    .execute(pool)
    .await;

    if let Err(e) = result {
        tracing::error!("❌ upsert_stars_rate err={}", e);
    }
}

pub async fn get_xtr_rate(pool: &PgPool) -> Option<f64> {
    sqlx::query_scalar::<_, f64>("SELECT usd_price FROM crypto_rates WHERE ticker = 'XTR' LIMIT 1")
        .fetch_optional(pool)
        .await
        .map_err(|e| tracing::error!("❌ get_xtr_rate err={}", e))
        .ok()
        .flatten()
}

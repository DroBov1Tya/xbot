use anyhow::Result;
use rust_decimal::Decimal;
use sqlx::PgPool;

/// Ticker of one Telegram Star.
pub const XTR: &str = "XTR";

/// Crypto prices are refreshed every few minutes; older ones are not used.
pub fn crypto_max_age() -> chrono::Duration {
    chrono::Duration::minutes(30)
}

/// The Stars price barely moves; without a fresh one the configured fallback is used.
pub fn stars_max_age() -> chrono::Duration {
    chrono::Duration::days(2)
}

/// Stores all prices in one statement.
pub async fn upsert(prices: &[(String, Decimal)], pool: &PgPool) -> Result<()> {
    let (tickers, values): (Vec<String>, Vec<Decimal>) = prices.iter().cloned().unzip();
    sqlx::query(
        r#"
        INSERT INTO crypto_rates (ticker, usd_price, updated_at)
        SELECT t, p, now() FROM unnest($1::TEXT[], $2::NUMERIC[]) AS x(t, p)
        ON CONFLICT (ticker) DO UPDATE
            SET usd_price  = EXCLUDED.usd_price,
                updated_at = now()
        "#,
    )
    .bind(tickers)
    .bind(values)
    .execute(pool)
    .await?;
    Ok(())
}

/// USD price of one unit, if it was updated within `max_age`. A stale rate is
/// treated as unknown: selling at last month's price loses money.
pub async fn get_fresh(
    ticker: &str,
    max_age: chrono::Duration,
    pool: &PgPool,
) -> Result<Option<Decimal>> {
    let price = sqlx::query_scalar(
        "SELECT usd_price FROM crypto_rates WHERE ticker = $1 AND updated_at > now() - $2",
    )
    .bind(ticker)
    .bind(max_age)
    .fetch_optional(pool)
    .await?;
    Ok(price)
}

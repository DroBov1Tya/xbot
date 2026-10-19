use anyhow::Result;
use rust_decimal::Decimal;
use sqlx::PgPool;

/// Ticker of one Telegram Star.
pub const XTR: &str = "XTR";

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

/// USD price of one unit, if known.
pub async fn get(ticker: &str, pool: &PgPool) -> Result<Option<Decimal>> {
    let price = sqlx::query_scalar("SELECT usd_price FROM crypto_rates WHERE ticker = $1")
        .bind(ticker)
        .fetch_optional(pool)
        .await?;
    Ok(price)
}

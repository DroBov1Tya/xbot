use anyhow::Result;
use reqwest::Client;
use rust_decimal::Decimal;
use serde::Deserialize;

/// Public feed of the Telegram Stars price; the value is sanity-checked by the caller.
const STARS_RATE_URL: &str = "https://bes-dev.github.io/telegram_stars_rates/api.json";

#[derive(Deserialize)]
struct StarsRate {
    usdt_per_star: f64,
}

pub async fn fetch_usd_per_star(http: &Client) -> Result<Decimal> {
    let rate: StarsRate = http
        .get(STARS_RATE_URL)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Decimal::try_from(rate.usdt_per_star)
        .map_err(|e| anyhow::anyhow!("invalid stars rate {}: {}", rate.usdt_per_star, e))
}

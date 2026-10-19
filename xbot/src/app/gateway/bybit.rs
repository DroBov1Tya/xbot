use anyhow::{Result, anyhow};
use reqwest::Client;
use rust_decimal::Decimal;
use serde::Deserialize;
use std::str::FromStr;
use tracing::warn;

use crate::app::domain::Asset;

const TICKERS_URL: &str = "https://api.bybit.com/v5/market/tickers";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BybitResponse {
    ret_code: i32,
    ret_msg: String,
    result: Option<BybitResult>,
}

#[derive(Deserialize)]
struct BybitResult {
    list: Vec<BybitTicker>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BybitTicker {
    last_price: String,
}

/// USD prices of the assets we sell in; USDT is 1 by definition and not fetched.
pub async fn fetch_prices(http: &Client) -> Result<Vec<(Asset, Decimal)>> {
    let mut prices = Vec::new();

    for asset in Asset::ALL.into_iter().filter(|a| *a != Asset::Usdt) {
        match fetch_price(http, asset).await {
            Ok(price) => prices.push((asset, price)),
            Err(e) => warn!("⚠️ Bybit price {} unavailable: {:#}", asset, e),
        }
    }

    if prices.is_empty() {
        return Err(anyhow!("Bybit returned no valid prices"));
    }
    Ok(prices)
}

async fn fetch_price(http: &Client, asset: Asset) -> Result<Decimal> {
    let symbol = format!("{}USDT", asset.ticker());
    let resp: BybitResponse = http
        .get(TICKERS_URL)
        .query(&[("category", "spot"), ("symbol", symbol.as_str())])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    if resp.ret_code != 0 {
        return Err(anyhow!(
            "Bybit API error {}: {}",
            resp.ret_code,
            resp.ret_msg
        ));
    }

    let ticker = resp
        .result
        .and_then(|r| r.list.into_iter().next())
        .ok_or_else(|| anyhow!("pair {} not found", symbol))?;

    let price = Decimal::from_str(&ticker.last_price)?;
    if price <= Decimal::ZERO {
        return Err(anyhow!("non-positive price for {}", symbol));
    }
    Ok(price)
}

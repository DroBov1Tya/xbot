use anyhow::{Result, anyhow};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{info, warn};

#[derive(Deserialize)]
struct BybitResponse {
    retCode: i32,
    retMsg: String,
    result: BybitResult,
}

#[derive(Deserialize)]
struct BybitResult {
    list: Vec<BybitTicker>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct BybitTicker {
    symbol: String,
    lastPrice: String,
}

const TRACKED_PAIRS: &[(&str, &str)] = &[
    ("BTC", "BTCUSDT"),
    ("ETH", "ETHUSDT"),
    ("LTC", "LTCUSDT"),
    ("GRAM", "GRAMUSDT"),
    ("BNB", "BNBUSDT"),
    ("SOL", "SOLUSDT"),
    ("XRP", "XRPUSDT"),
    ("DOGE", "DOGEUSDT"),
    ("ADA", "ADAUSDT"),
    ("TRX", "TRXUSDT"),
    ("AVAX", "AVAXUSDT"),
    ("DOT", "DOTUSDT"),
    ("LINK", "LINKUSDT"),
    ("UNI", "UNIUSDT"),
    ("XMR", "XMRUSDT"),
];

pub async fn fetch_all_prices() -> Result<HashMap<String, f64>> {
    let url = "https://api.bybit.com/v5/market/tickers?category=spot";

    let client = Client::new();
    let resp = client.get(url).send().await?;
    let status = resp.status();

    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Bybit HTTP error {}: {}", status, body));
    }

    let parsed: BybitResponse = resp.json().await?;

    if parsed.retCode != 0 {
        return Err(anyhow!(
            "Bybit API error {}: {}",
            parsed.retCode,
            parsed.retMsg
        ));
    }

    let lookup: HashMap<&str, f64> = parsed
        .result
        .list
        .iter()
        .filter_map(|t| {
            let price = t.lastPrice.parse::<f64>().ok().filter(|&p| p > 0.0)?;
            Some((t.symbol.as_str(), price))
        })
        .collect();

    let mut prices = HashMap::new();

    for (ticker, pair) in TRACKED_PAIRS {
        match lookup.get(pair) {
            Some(&price) => {
                prices.insert(ticker.to_string(), price);
            }
            None => {
                warn!("⚠️ Pair {} not found in Bybit response", pair);
            }
        }
    }

    if prices.is_empty() {
        return Err(anyhow!("Bybit returned no valid prices"));
    }

    info!("💹 Fetched {} prices from Bybit", prices.len());
    Ok(prices)
}

// gateway/binance.rs

use anyhow::{Result, anyhow};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use tracing::{info, warn};

#[derive(Deserialize)]
struct TickerPrice {
    symbol: String,
    price: String,
}

const TRACKED_PAIRS: &[(&str, &str)] = &[
    ("BTC", "BTCUSDT"),
    ("ETH", "ETHUSDT"),
    ("LTC", "LTCUSDT"),
    ("TON", "TONUSDT"),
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
    // Один запрос — все цены сразу
    let url = "https://api.binance.com/api/v3/ticker/price";

    let client = Client::new();
    let resp = client.get(url).send().await?;
    let status = resp.status();

    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Binance error {}: {}", status, body));
    }

    let tickers: Vec<TickerPrice> = resp.json().await?;

    let lookup: HashMap<&str, f64> = tickers
        .iter()
        .filter_map(|t| {
            let price = t.price.parse::<f64>().ok().filter(|&p| p > 0.0)?;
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
                warn!("⚠️ Pair {} not found in Binance response", pair);
            }
        }
    }

    if prices.is_empty() {
        return Err(anyhow!("Binance returned no valid prices"));
    }

    info!("💹 Fetched {} prices from Binance", prices.len());
    Ok(prices)
}

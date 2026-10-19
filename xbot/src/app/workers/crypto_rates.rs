use anyhow::Result;
use serde::Deserialize;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{Duration, interval};
use tracing::{error, info, warn};

use crate::app::database::rates;
use crate::app::gateway::bybit;
use crate::config;

#[derive(Deserialize)]
pub struct StarsRate {
    pub usdt_per_star: f64,
}

pub async fn fetch_stars_rate() -> Result<f64> {
    let rate = reqwest::get("https://bes-dev.github.io/telegram_stars_rates/api.json")
        .await?
        .json::<StarsRate>()
        .await?;

    Ok(rate.usdt_per_star)
}

pub async fn run(pool: Arc<PgPool>) {
    let mut ticker = interval(Duration::from_mins(config::cfg().crypto_rate_interval));

    info!(
        "💹 Price updater started (interval: {}m)",
        config::cfg().crypto_rate_interval
    );

    loop {
        ticker.tick().await;

        // ── Крипто (Bybit) ───────────────────────────────────────────────
        match bybit::fetch_all_prices().await {
            Ok(prices) => {
                rates::upsert_rates(&prices, &pool).await;
                info!(
                    "✅ Синхронизация цен криптовалют завершена ({} активов)",
                    prices.len()
                );
            }
            Err(e) => error!("❌ Failed to fetch rates from Bybit: {}", e),
        }

        // ── Telegram Stars ───────────────────────────────────────────────
        match fetch_stars_rate().await {
            Ok(rate) if !config::XTR_RATE_RANGE.contains(&rate) => {
                warn!(
                    "⚠️ Stars rate {} looks wrong, keeping the previous one",
                    rate
                )
            }
            Ok(rate) => {
                rates::upsert_stars_rate(rate, &pool).await;
                info!("⭐️ Stars rate updated: 1 XTR = {:.6} USDT", rate);
            }
            Err(e) => warn!("⚠️ Failed to fetch Stars rate: {}", e),
        }
    }
}

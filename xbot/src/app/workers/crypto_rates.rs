use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{Duration, interval};
use tracing::{error, info};

use crate::app::database::rates;
use crate::app::gateway::bybit;
use crate::config;

pub async fn run(pool: Arc<PgPool>) {
    let mut ticker = interval(Duration::from_mins(config::cfg().crypto_rate_interval));

    info!(
        "💹 Price updater started (interval: {}m)",
        config::cfg().crypto_rate_interval
    );

    loop {
        ticker.tick().await;

        match bybit::fetch_all_prices().await {
            Ok(prices) => {
                rates::upsert_rates(&prices, &pool).await;
                info!(
                    "✅ Синхронизация цен криптовалют с Binance успешно завершена ({} активов)",
                    prices.len()
                );
            }
            Err(e) => error!("❌ Failed to fetch rates from Binance: {}", e),
        }
    }
}

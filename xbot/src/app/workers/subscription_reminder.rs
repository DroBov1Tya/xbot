use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{Duration, interval};
use tracing::{error, info};

use crate::app::database::bot;
use crate::app::utils::notify;

pub async fn run(pool: Arc<PgPool>) {
    let mut ticker = interval(Duration::from_secs(10 * 3600));

    info!("⏰ Subscription reminder worker started (interval: 10h)");

    loop {
        ticker.tick().await;

        let bots = match bot::get_bots(&pool).await {
            Ok(b) => b,
            Err(e) => {
                error!("❌ Failed to fetch bots for reminder: {}", e);
                continue;
            }
        };

        for (token, tg_bot) in &bots {
            info!("⏰ Checking subscriptions for bot_uuid={}", tg_bot.bot_uuid);
            notify::notify_subscription(&pool, &tg_bot.bot_uuid).await;
            info!("⏰ Done checking bot_uuid={}", tg_bot.bot_uuid);
        }

        info!(
            "⏰ Subscription reminder cycle completed ({} bots)",
            bots.len()
        );
    }
}

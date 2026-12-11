use std::sync::Arc;

use tokio::time::{Duration, interval};
use tracing::{error, info};

use crate::app::context::AppContext;
use crate::app::utils::notify;

/// Checked hourly; each subscription gets at most one reminder per threshold.
const CHECK_INTERVAL: Duration = Duration::from_secs(3600);

pub async fn run(ctx: Arc<AppContext>) {
    let mut ticker = interval(CHECK_INTERVAL);
    info!("⏰ Subscription reminder worker started (interval: 1h)");

    loop {
        ticker.tick().await;
        if let Err(e) = notify::send_expiry_reminders(&ctx).await {
            error!("❌ Subscription reminders failed: {:#}", e);
        }
    }
}

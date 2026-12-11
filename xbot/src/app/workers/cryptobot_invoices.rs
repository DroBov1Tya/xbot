use std::sync::Arc;

use tokio::time::sleep;
use tracing::{error, info};

use crate::app::context::AppContext;
use crate::app::services::payments_service;

/// One worker for all bots: polls CryptoBot, then activates every confirmed invoice
/// (CryptoBot and Stars alike), retrying the ones that failed before.
pub async fn run(ctx: Arc<AppContext>) {
    let interval = ctx.config.invoices_interval;
    info!(
        "🧾 invoices worker started (interval: {}s)",
        interval.as_secs()
    );

    loop {
        if let Err(e) = payments_service::poll_cryptobot(&ctx).await {
            error!("❌ CryptoBot polling failed: {:#}", e);
        }
        if let Err(e) = payments_service::activate_confirmed(&ctx).await {
            error!("❌ Invoice activation run failed: {:#}", e);
        }
        sleep(interval).await;
    }
}

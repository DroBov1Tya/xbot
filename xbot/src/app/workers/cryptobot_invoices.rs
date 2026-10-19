use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::mpsc::Sender;
use tokio::time::{Duration, sleep};
use tracing::info;

use crate::app::utils::notify::PaymentNotification;
use crate::{app::services::payments_service, config};

/// One worker for all bots: polls CryptoBot, then activates every confirmed invoice
/// (CryptoBot and Stars alike), retrying the ones that failed before.
pub async fn run(notify_tx: Sender<PaymentNotification>, pool: Arc<PgPool>) {
    info!(
        "🧾 invoices worker started (interval: {}s)",
        config::cfg().invoices_w
    );

    loop {
        payments_service::poll_cryptobot_invoices(&pool).await;
        payments_service::activate_confirmed(&notify_tx, &pool).await;
        sleep(Duration::from_secs(config::cfg().invoices_w)).await;
    }
}

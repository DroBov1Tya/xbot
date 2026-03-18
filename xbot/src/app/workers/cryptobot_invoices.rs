use std::sync::Arc;
use sqlx::PgPool;
use tokio::time::{Duration, sleep};
use tracing::info;
use tokio::sync::mpsc::Sender;
use crate::app::utils::notify::PaymentNotification;

use crate::{app::services::payments_service, config};

pub async fn run(notify_tx: Sender<PaymentNotification>, pool: Arc<PgPool>) {
    info!("🧾 invoices worker started (interval: {}s)", config::cfg().invoices_w);

    loop {
        payments_service::process_pending_invoices(notify_tx.clone(), &pool).await;
        sleep(Duration::from_secs(config::cfg().invoices_w)).await;
    }
}

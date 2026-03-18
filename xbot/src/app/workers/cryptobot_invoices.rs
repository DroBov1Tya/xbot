use crate::app::database::bot::TgBot;
use crate::app::utils::notify::PaymentNotification;
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::mpsc::Sender;
use tokio::time::{Duration, sleep};
use tracing::info;

use crate::{app::services::payments_service, config};

pub async fn run(notify_tx: Sender<PaymentNotification>, pool: Arc<PgPool>, bot_info: TgBot) {
    info!(
        "🧾 invoices worker started (interval: {}s)",
        config::cfg().invoices_w
    );

    loop {
        payments_service::process_pending_invoices(notify_tx.clone(), &pool, bot_info.clone())
            .await;
        sleep(Duration::from_secs(config::cfg().invoices_w)).await;
    }
}

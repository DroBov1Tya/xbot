use std::sync::Arc;

use sqlx::PgPool;
use tokio::time::{Duration, sleep};
use tracing::info;

use crate::{app::service::payments, config};

pub async fn run(pool: Arc<PgPool>) {
    info!("🧾 invoices worker started (interval: {}s)", config::cfg().invoices_w);

    loop {
        payments::process_pending_invoices(&pool).await;
        sleep(Duration::from_secs(config::cfg().invoices_w)).await;
    }
}

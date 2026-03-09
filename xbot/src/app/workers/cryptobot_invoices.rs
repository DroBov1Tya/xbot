use std::sync::Arc;

use sqlx::PgPool;
use tokio::time::{sleep, Duration};
use tracing::info;

use crate::app::service::payments;

pub async fn run(pool: Arc<PgPool>) {
    info!("🧾 invoices worker started (interval: 30s)");

    loop {
        payments::process_pending_invoices(&pool).await;
        sleep(Duration::from_secs(30)).await;
    }
}

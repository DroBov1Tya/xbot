use anyhow::{Error, Result};
use sqlx::postgres::PgPool;
use std::sync::Arc;
use tracing::info;

pub mod bot;
pub mod database;
pub mod gateway;
pub mod services;
pub mod utils;
pub mod workers;

use crate::config;
use database::invoices;
use database::postgres::init_new;
use utils::notify;
use workers::{bot_manager, crypto_rates, cryptobot_invoices, subscription_reminder};

pub struct Application {
    pg_conn: Arc<PgPool>,
}

impl Application {
    pub async fn build() -> Result<Self> {
        dotenv::dotenv().ok();
        config::init();

        tracing::info!("🔧 Building application...");
        let pg_conn = Arc::new(init_new().await?);

        Ok(Self { pg_conn })
    }

    pub async fn run(self) -> Result<(), Error> {
        info!("🚀 Starting bots...");

        let requeued = invoices::requeue_interrupted(&self.pg_conn).await?;
        if requeued > 0 {
            info!("🔁 Re-queued {} interrupted invoice activations", requeued);
        }

        // Global Workers
        let (notify_tx, notify_rx) = notify::create_channel();
        notify::spawn_notification_worker(self.pg_conn.clone(), notify_rx);
        tokio::spawn(crypto_rates::run(self.pg_conn.clone()));
        tokio::spawn(subscription_reminder::run(self.pg_conn.clone()));
        tokio::spawn(cryptobot_invoices::run(
            notify_tx.clone(),
            self.pg_conn.clone(),
        ));

        // Bots
        bot_manager::bot_manager_worker(self.pg_conn.clone(), notify_tx).await;

        Ok(())
    }
}

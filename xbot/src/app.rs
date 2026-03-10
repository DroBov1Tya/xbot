use anyhow::{Context, Error, Result};
use database::postgtes::init_new;
use sqlx::postgres::PgPool;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::info;

pub mod bot;
pub mod database;
pub mod gateway;
pub mod service;
pub mod workers;
mod utils;

use super::{config, logger};

use workers::crypto_rates;
use utils::notify;

pub enum ShutdownMessage {
    Countdown { seconds_left: u32 },
    Complete,
}

pub struct Application {
    shutdown_tx: broadcast::Sender<()>,
    pg_conn: Arc<PgPool>,
}

impl Application {
    pub async fn build() -> Result<Self, Error> {
        dotenv::dotenv().ok();
        logger::init();
        config::init();
    
        tracing::info!("🔧 Building application...");
        let pg_conn = Arc::new(init_new().await.unwrap());

        let (shutdown_tx, _) = broadcast::channel(1);

        Ok(Self {
            shutdown_tx,
            pg_conn,
        })
    }

    pub async fn run(self) -> Result<(), Error> {
        info!("🚀 Starting bots...");
        
        // Notifyer
        let (notify_tx, notify_rx) = notify::create_channel();

        // Workers
        tokio::spawn(crypto_rates::run(self.pg_conn.clone()));
        tokio::spawn(workers::cryptobot_invoices::run(notify_tx, self.pg_conn.clone()));

        // Bots
        bot::runner::start_bot(config::cfg().bot_token.clone(), self.pg_conn.clone(), notify_rx).await;

        Ok(())
    }
}

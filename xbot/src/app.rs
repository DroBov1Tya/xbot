use anyhow::{Context, Error, Result};
use database::postgtes::init_new;
use sqlx::postgres::PgPool;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::info;

pub mod bot;
pub mod database;
pub mod gateway;
pub mod services;
pub mod workers;
pub mod webapp;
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

        // Web App
        // tokio::spawn(webapp::run_server(self.pg_conn.clone()));

        // Global Workers
        tokio::spawn(crypto_rates::run(self.pg_conn.clone()));

        // Bots
        workers::bot_manager::bot_manager_worker(self.pg_conn.clone()).await;

        Ok(())
    }
}

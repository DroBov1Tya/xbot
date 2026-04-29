use anyhow::{Error, Result};
use sqlx::postgres::PgPool;
use std::sync::Arc;
use tracing::info;

pub mod bot;
pub mod database;
pub mod gateway;
pub mod services;
pub mod utils;
pub mod webapp;
pub mod workers;

use crate::{config, logger};
use database::postgres::init_new;
use workers::{bot_manager, crypto_rates};

pub struct Application {
    pg_conn: Arc<PgPool>,
}

impl Application {
    pub async fn build() -> Result<Self> {
        dotenv::dotenv().ok();
        config::init();

        tracing::info!("🔧 Building application...");
        let pg_conn = Arc::new(init_new().await.unwrap());

        Ok(Self { pg_conn })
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

use database::postgtes::init_new;
use std::sync::Arc;
use tracing::info;
use tokio::sync::broadcast;
use sqlx::postgres::PgPool;
use anyhow::{Result, Context, Error};

pub mod service;
pub mod bot;
pub mod checker;
pub mod database;
pub mod gateway;

use super::constants;

pub enum ShutdownMessage {
    Countdown { seconds_left: u32 },
    Complete,
}

pub struct Application {
    shutdown_tx: broadcast::Sender<()>,
    pg_conn: Arc<PgPool>
}

impl Application {
    pub async fn build() -> Result<Self, Error> {
        tracing::info!("🔧 Building application...");
        let pg_conn = Arc::new(init_new().await.unwrap());

        let (shutdown_tx, _) = broadcast::channel(1);

        Ok(Self { shutdown_tx, pg_conn })
    }

    pub async fn run(self) -> Result<(), Error> {
        info!("🚀 Starting bot...");
        
        bot::runner::start_bot(constants::BOT_TOKEN.to_string(), self.pg_conn).await;
        
        Ok(())
    }
}
use std::sync::Arc;

use anyhow::Result;
use tokio::sync::mpsc::Receiver;
use tracing::info;

pub mod bot;
pub mod context;
pub mod database;
pub mod domain;
pub mod gateway;
pub mod services;
pub mod utils;
pub mod workers;

use crate::config::Config;
use context::AppContext;
use database::{invoices, postgres, user};
use services::bot_service;
use utils::notify::{self, PaymentNotification};
use workers::{bot_manager, crypto_rates, cryptobot_invoices, subscription_reminder};

/// Creates or upgrades the schema without starting anything (`xbot migrate`).
pub async fn migrate_only(config: &Config) -> Result<()> {
    let pool = postgres::connect(config).await?;
    postgres::migrate(&pool).await
}

pub struct Application {
    ctx: Arc<AppContext>,
    notify_rx: Receiver<PaymentNotification>,
}

impl Application {
    /// Connects, migrates the schema and registers admins and the main bot.
    pub async fn build(config: Config) -> Result<Self> {
        info!("🔧 Building application...");

        let pool = postgres::connect(&config).await?;
        postgres::migrate(&pool).await?;

        let (notify_tx, notify_rx) = notify::create_channel();
        let ctx = AppContext::new(config, pool, notify_tx)?;

        user::sync_admins(&ctx.config.admin_ids, &ctx.pool).await?;
        let main_bot = bot_service::register_main_bot(&ctx).await?;
        info!("👑 Главный бот зарегистрирован, bot_uuid={}", main_bot);

        let requeued = invoices::requeue_interrupted(&ctx.pool).await?;
        if requeued > 0 {
            info!("🔁 Re-queued {} interrupted invoice activations", requeued);
        }

        Ok(Self { ctx, notify_rx })
    }

    pub async fn run(self) -> Result<()> {
        info!("🚀 Starting bots...");

        // Global Workers
        notify::spawn_notification_worker(self.ctx.clone(), self.notify_rx);
        tokio::spawn(crypto_rates::run(self.ctx.clone()));
        tokio::spawn(subscription_reminder::run(self.ctx.clone()));
        tokio::spawn(cryptobot_invoices::run(self.ctx.clone()));

        // Bots
        bot_manager::run(self.ctx).await;
        Ok(())
    }
}

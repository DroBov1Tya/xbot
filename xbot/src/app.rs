use std::sync::Arc;

use anyhow::Result;
use tokio::sync::mpsc::Receiver;
use tokio::sync::watch;
use tracing::info;

pub mod bot;
pub mod context;
pub mod database;
pub mod domain;
pub mod gateway;
pub mod services;
pub mod utils;
pub mod webapp;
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

        // Bots, until SIGTERM / Ctrl+C. Background loops are idempotent and simply
        // stop with the process; an interrupted activation is re-queued on start.
        let (shutdown_tx, shutdown) = watch::channel(false);
        tokio::spawn(async move {
            wait_for_signal().await;
            info!("🛑 Shutdown requested");
            let _ = shutdown_tx.send(true);
        });

        if let Some(bind) = self.ctx.config.webapp_bind {
            let (ctx, shutdown) = (self.ctx.clone(), shutdown.clone());
            tokio::spawn(async move {
                if let Err(e) = webapp::serve(ctx, bind, shutdown).await {
                    tracing::error!("❌ {:#}", e);
                }
            });
        }

        bot_manager::run(self.ctx, shutdown).await;
        info!("👋 Stopped");
        Ok(())
    }
}

async fn wait_for_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! {
                    _ = term.recv() => {}
                    _ = tokio::signal::ctrl_c() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

use std::collections::HashSet;
use tokio::sync::broadcast;
use tokio::time::{interval, Duration};
use sqlx::PgPool;
use std::sync::Arc;
use tokio::sync::mpsc::Receiver;
use tracing::{info, error};

use crate::app::services::bot_service;
use crate::app::notify;
use crate::app::bot::runner;
use super::cryptobot_invoices;

pub async fn bot_manager_worker(
    pool: Arc<PgPool>,
) {
    let mut running_bots: HashSet<String> = HashSet::new();
    let mut ticker = interval(Duration::from_secs(30));

    loop {
        ticker.tick().await;

        match bot_service::get_all_bots(&pool).await {
            Ok(bots) => {
                for (token, bot_info) in bots {
                    
                    
                    if !running_bots.contains(&token) {
                        let msg = format!("🚀 Обнаружен новый бот {}, запускаем...", &bot_info.bot_name);
                        info!(msg);
                        
                        // Notifyer
                        let (notify_tx, notify_rx) = notify::create_channel();
                        
                        // Workers
                        tokio::spawn(cryptobot_invoices::run(notify_tx, pool.clone()));
                        
                        let pool_clone = pool.clone();
                        let token_clone = token.clone();

                        tokio::spawn(async move {
                            runner::start_bot(bot_info, pool_clone, notify_rx).await;
                        });

                        running_bots.insert(token);
                    }
                }
            }
            Err(e) => {
                error!("❌ Ошибка получения ботов в менеджере: {}", e);
            }
        }
    }
}

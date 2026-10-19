use sqlx::PgPool;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::mpsc::Sender;
use tokio::time::{Duration, interval};
use tracing::{error, info};

use crate::app::bot::runner;
use crate::app::services::bot_service;
use crate::app::utils::notify;

pub async fn bot_manager_worker(pool: Arc<PgPool>, notify_tx: Sender<notify::PaymentNotification>) {
    let mut running_bots: HashSet<String> = HashSet::new();
    let mut ticker = interval(Duration::from_secs(30));

    loop {
        ticker.tick().await;

        match bot_service::get_all_bots(&pool).await {
            Ok(bots) => {
                for (token, bot_info) in bots {
                    if !running_bots.contains(&token) {
                        let msg = format!(
                            "🚀 Обнаружен новый бот {}, запускаем...",
                            &bot_info.bot_name
                        );
                        info!(msg);

                        tokio::spawn(runner::start_bot(bot_info, pool.clone(), notify_tx.clone()));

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

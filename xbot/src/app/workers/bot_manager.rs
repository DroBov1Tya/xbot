use std::collections::HashSet;
use std::sync::Arc;

use tokio::time::{Duration, interval};
use tracing::{error, info};
use uuid::Uuid;

use crate::app::bot::runner;
use crate::app::context::AppContext;
use crate::app::database::bot;

/// New bots are picked up from `tg_bots` without a restart.
const POLL_INTERVAL: Duration = Duration::from_secs(30);

pub async fn run(ctx: Arc<AppContext>) {
    let mut running: HashSet<Uuid> = HashSet::new();
    let mut ticker = interval(POLL_INTERVAL);

    loop {
        ticker.tick().await;

        let bots = match bot::list_active(&ctx.pool).await {
            Ok(bots) => bots,
            Err(e) => {
                error!("❌ Ошибка получения ботов в менеджере: {:#}", e);
                continue;
            }
        };

        for bot_info in bots {
            if running.insert(bot_info.bot_uuid) {
                info!("🚀 Обнаружен новый бот {}, запускаем...", bot_info.bot_name);
                tokio::spawn(runner::start_bot(ctx.clone(), bot_info));
            }
        }
    }
}

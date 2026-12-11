//! Keeps the running bots in line with `tg_bots`: starts new ones, stops removed or
//! banned ones, restarts failed ones with backoff, and disables bots whose token
//! Telegram rejects.

use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::{Duration, Instant, interval};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::app::bot::runner::{self, BotExit};
use crate::app::context::AppContext;
use crate::app::database::bot::{self, TgBot};
use crate::app::utils::notify;

/// New or changed bots are picked up from `tg_bots` without a restart.
const POLL_INTERVAL: Duration = Duration::from_secs(30);
const MIN_BACKOFF: Duration = Duration::from_secs(30);
const MAX_BACKOFF: Duration = Duration::from_secs(15 * 60);
/// How long a bot gets to finish in-flight updates on shutdown.
const STOP_GRACE: Duration = Duration::from_secs(10);

struct Running {
    token: String,
    stop: watch::Sender<bool>,
    handle: JoinHandle<BotExit>,
}

/// A bot that stopped by itself and waits before the next attempt.
struct Backoff {
    until: Instant,
    delay: Duration,
}

pub async fn run(ctx: Arc<AppContext>, mut shutdown: watch::Receiver<bool>) {
    let mut running: HashMap<Uuid, Running> = HashMap::new();
    let mut backoff: HashMap<Uuid, Backoff> = HashMap::new();
    let mut ticker = interval(POLL_INTERVAL);

    loop {
        tokio::select! {
            _ = ticker.tick() => {}
            _ = shutdown.wait_for(|stop| *stop) => break,
        }

        reap_finished(&ctx, &mut running, &mut backoff).await;

        let bots = match bot::list_active(&ctx.pool).await {
            Ok(bots) => bots,
            Err(e) => {
                error!("❌ Ошибка получения ботов в менеджере: {:#}", e);
                continue;
            }
        };

        stop_unwanted(&bots, &mut running);

        for bot_info in bots {
            if running.contains_key(&bot_info.bot_uuid) {
                continue;
            }
            if backoff
                .get(&bot_info.bot_uuid)
                .is_some_and(|b| b.until > Instant::now())
            {
                continue;
            }
            info!("🚀 Запускаем бота {}", bot_info.bot_name);
            running.insert(bot_info.bot_uuid, spawn(&ctx, bot_info));
        }
    }

    stop_all(running).await;
}

fn spawn(ctx: &Arc<AppContext>, bot_info: TgBot) -> Running {
    let (stop, stop_rx) = watch::channel(false);
    let token = bot_info.bot_token.clone();
    let handle = tokio::spawn(runner::start_bot(ctx.clone(), bot_info, stop_rx));
    Running {
        token,
        stop,
        handle,
    }
}

/// Stops bots that were removed, banned, or got a new token (restarted next tick).
fn stop_unwanted(bots: &[TgBot], running: &mut HashMap<Uuid, Running>) {
    for (uuid, bot) in running.iter() {
        let wanted = bots
            .iter()
            .any(|b| b.bot_uuid == *uuid && b.bot_token == bot.token);
        if !wanted {
            info!("⏹ Останавливаем бота bot_uuid={}", uuid);
            let _ = bot.stop.send(true);
        }
    }
}

async fn reap_finished(
    ctx: &AppContext,
    running: &mut HashMap<Uuid, Running>,
    backoff: &mut HashMap<Uuid, Backoff>,
) {
    let finished: Vec<Uuid> = running
        .iter()
        .filter(|(_, r)| r.handle.is_finished())
        .map(|(uuid, _)| *uuid)
        .collect();

    for uuid in finished {
        let Some(bot) = running.remove(&uuid) else {
            continue;
        };
        let asked_to_stop = *bot.stop.borrow();
        match bot.handle.await {
            Ok(BotExit::InvalidToken) => disable(ctx, uuid).await,
            Ok(BotExit::Stopped) if asked_to_stop => {
                backoff.remove(&uuid);
            }
            outcome => {
                let delay = backoff
                    .get(&uuid)
                    .map(|b| (b.delay * 2).min(MAX_BACKOFF))
                    .unwrap_or(MIN_BACKOFF);
                warn!(
                    "⚠️ Бот bot_uuid={} остановился ({:?}), повтор через {}s",
                    uuid,
                    outcome.map_err(|e| e.to_string()),
                    delay.as_secs()
                );
                backoff.insert(
                    uuid,
                    Backoff {
                        until: Instant::now() + delay,
                        delay,
                    },
                );
            }
        }
    }
}

/// A rejected token never comes back by itself: the bot is switched off and
/// admins are told, instead of retrying it forever.
async fn disable(ctx: &AppContext, uuid: Uuid) {
    match bot::disable(uuid, &ctx.pool).await {
        Ok(Some(name)) => {
            error!("🛑 Бот @{} отключён: Telegram отклонил токен", name);
            notify::notify_admins(
                ctx,
                &format!(
                    "🛑 Бот @{name} отключён: Telegram больше не принимает его токен \
                     (бот удалён или токен отозван). Чтобы вернуть, обновите токен в tg_bots \
                     и снимите is_banned."
                ),
            )
            .await;
        }
        Ok(None) => {}
        Err(e) => error!("❌ disable bot_uuid={} err={:#}", uuid, e),
    }
}

async fn stop_all(running: HashMap<Uuid, Running>) {
    info!("⏹ Останавливаем {} ботов...", running.len());
    for bot in running.values() {
        let _ = bot.stop.send(true);
    }
    for (uuid, bot) in running {
        if tokio::time::timeout(STOP_GRACE, bot.handle).await.is_err() {
            warn!(
                "⚠️ Бот bot_uuid={} не остановился за {}s",
                uuid,
                STOP_GRACE.as_secs()
            );
        }
    }
}

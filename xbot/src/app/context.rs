use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result};
use sqlx::PgPool;
use teloxide::Bot;
use tokio::sync::mpsc::Sender;
use tokio::sync::{Mutex, OwnedMutexGuard};

use crate::app::gateway::cryptobot::CryptoBotClient;
use crate::app::gateway::remnawave::RemnaClient;
use crate::app::utils::notify::PaymentNotification;
use crate::config::Config;

/// Everything services need, built once at startup and shared by all bots and workers.
pub struct AppContext {
    pub config: Config,
    pub pool: PgPool,
    pub http: reqwest::Client,
    pub panel: RemnaClient,
    pub cryptobot: CryptoBotClient,
    pub notify_tx: Sender<PaymentNotification>,
    user_locks: moka::sync::Cache<i64, Arc<Mutex<()>>>,
}

impl AppContext {
    pub fn new(
        config: Config,
        pool: PgPool,
        notify_tx: Sender<PaymentNotification>,
    ) -> Result<Arc<Self>> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .user_agent(concat!("xbot/", env!("CARGO_PKG_VERSION")))
            .build()
            .context("build http client")?;

        let panel = RemnaClient::new(
            http.clone(),
            &config.remnawave_url,
            config.remnawave_token.clone(),
        );
        let cryptobot = CryptoBotClient::new(
            http.clone(),
            &config.cryptobot_url,
            config.cryptobot_token.clone(),
        );

        Ok(Arc::new(Self {
            config,
            pool,
            http,
            panel,
            cryptobot,
            notify_tx,
            // Idle-based expiry: an entry is never evicted while operations keep using it.
            user_locks: moka::sync::Cache::builder()
                .time_to_idle(Duration::from_secs(600))
                .build(),
        }))
    }

    /// A Bot API client for `token`, honouring `TELEGRAM_API_URL`.
    pub fn telegram_bot(&self, token: &str) -> Bot {
        let bot = Bot::new(token);
        match &self.config.telegram_api_url {
            Some(url) => bot.set_api_url(url.clone()),
            None => bot,
        }
    }

    /// Serializes changes to one user's subscription. Each change reads the stored
    /// expiry and writes a new absolute date, so two at once would lose days.
    pub async fn lock_user(&self, tg_id: i64) -> OwnedMutexGuard<()> {
        self.user_locks
            .get_with(tg_id, || Arc::new(Mutex::new(())))
            .lock_owned()
            .await
    }

    /// The main bot issues Stars invoices for every bot.
    pub fn main_bot(&self) -> Bot {
        self.telegram_bot(self.config.bot_token.expose())
    }
}

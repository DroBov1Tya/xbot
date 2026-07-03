use std::sync::OnceLock;

mod bytes {
    pub const KB: i64 = 1024;
    pub const MB: i64 = 1024 * KB;
    pub const GB: i64 = 1024 * MB;
    pub const fn gb(n: i64) -> i64 {
        n * GB
    }
}

#[derive(Debug)]
pub struct Config {
    // Bot
    pub bot_token: String,

    // Database
    pub postgres_dsn: String,

    // Remnawave
    pub remnawave_url: String,
    pub remnawave_token: String,
    pub remnawave_squad_uuids: String,
    pub remnawave_traffic_limit: i64,
    pub remnawave_trial_traffic_limit: i64,

    // WebApp
    pub webapp_url: String,

    // Trial & Referral
    pub trial_days: i64,
    pub referral_bonus_days: i32,
    pub device_limit: i32,

    // CryptoBot
    pub cryptobot_token: String,
    pub cryptobot_url: String,

    // Stars pricing
    pub stars_3day: u32,
    pub stars_week: u32,
    pub stars_month: u32,
    pub stars_three: u32,
    pub stars_six: u32,
    pub stars_year: u32,

    // Workers
    pub crypto_rate_interval: u64,
    pub invoices_w: u64,

    pub referal_pct: i32,

    // BOT TTL
    pub users_to_bot: u64,

    pub messages_per_sec_chat: u32,
    pub messages_per_sec_overall: u32,
    pub messages_per_min_chat: u32,
    pub messages_per_min_channel_or_supergroup: u32,
}

static CONFIG: OnceLock<Config> = OnceLock::new();

fn env(key: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| panic!("Missing env var: {}", key))
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_parse<T: std::str::FromStr>(key: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    env(key)
        .parse()
        .unwrap_or_else(|e| panic!("Invalid env var {}: {:?}", key, e))
}

fn env_parse_or<T: std::str::FromStr>(key: &str, default: T) -> T
where
    T::Err: std::fmt::Debug,
{
    std::env::var(key)
        .map(|v| {
            v.parse()
                .unwrap_or_else(|e| panic!("Invalid env var {}: {:?}", key, e))
        })
        .unwrap_or(default)
}

impl Config {
    fn load() -> Self {
        Self {
            bot_token: env("BOT_TOKEN"),

            postgres_dsn: env("POSTGRES_DSN"),

            remnawave_url: env("REMNAWAVE_URL"),
            remnawave_token: env("REMNAWAVE_TOKEN"),
            remnawave_squad_uuids: env_or("REMNAWAVE_SQUAD_UUIDS", ""),
            remnawave_traffic_limit: bytes::gb(env_parse("REMNAWAVE_TRAFFIC_LIMIT_GB")),
            remnawave_trial_traffic_limit: bytes::gb(env_parse("REMNAWAVE_TRIAL_TRAFFIC_LIMIT_GB")),

            trial_days: env_parse("TRIAL_DAYS"),
            referral_bonus_days: env_parse("REFERRAL_BONUS_DAYS"),
            device_limit: env_parse("DEVICE_LIMIT"),

            webapp_url: env_or("WEBAPP_URL", "https://example.com"),

            cryptobot_token: env("CRYPTOBOT_TOKEN"),
            cryptobot_url: env_or("CRYPTOBOT_URL", "https://pay.crypt.bot"),

            stars_3day: env_parse("STARS_3DAY"),
            stars_week: env_parse("STARS_WEEK"),
            stars_month: env_parse("STARS_MONTH"),
            stars_three: env_parse("STARS_THREE"),
            stars_six: env_parse("STARS_SIX"),
            stars_year: env_parse("STARS_YEAR"),

            crypto_rate_interval: env_parse_or("CRYPTO_RATE_W", 1),
            invoices_w: env_parse_or("INVOICES_W", 30),

            referal_pct: 15,

            users_to_bot: 300, //ms
            messages_per_sec_chat: 3,
            messages_per_sec_overall: 3,
            messages_per_min_chat: 40,
            messages_per_min_channel_or_supergroup: 40,
        }
    }
}

pub fn init() {
    CONFIG
        .set(Config::load())
        .expect("Config already initialized");
}

pub fn cfg() -> &'static Config {
    CONFIG
        .get()
        .expect("Config not initialized - call constants::init() first")
}

mod bytes {
    pub const KB: i64 = 1024;
    pub const MB: i64 = 1024 * KB;
    pub const GB: i64 = 1024 * MB;

    pub const fn gb(n: i64) -> i64 {
        n * GB
    }

    pub const fn mb(n: i64) -> i64 {
        n * MB
    }
}

// pub const BOT_TOKEN: &str = "***REMOVED***"; //test
pub const CRYPTOBOT_TOKEN: &str = "***REMOVED***"; //test
pub const CRYPTOBOT_URL: &str = "https://testnet-pay.crypt.bot"; //test

pub const BOT_TOKEN: &str = "***REMOVED***";
// pub const CRYPTOBOT_TOKEN: &str = "***REMOVED***";
// pub const CRYPTOBOT_URL: &str = "https://pay.crypt.bot";

pub const POSTGRES_DSN: &str = "postgresql://postgres:***REMOVED***@localhost:5432/xui_db";

pub const ONE_MONTH_PRICE: f64 = 1.0;
pub const THREE_MONTHS_PRICE: f64 = 1.0;
pub const SIX_MONTH_PRICE: f64 = 27.0;
pub const YEAR_PRICE: f64 = 48.0;

pub const STARS_MONTH: u32 = 80;
pub const STARS_THREE: u32 = 160;
pub const STARS_SIX: u32 = 250;
pub const STARS_YEAR: u32 = 500;

pub const REMNAWAVE_URL: &str = "https://panel.example.com";
pub const REMNAWAVE_TOKEN: &str = "***REMOVED***";
pub const REMNAWAVE_SQUAD_UUIDS: &str = "04d4d30f-6fb3-4d79-9c02-a98f699e5c55";
pub const REMNAWAVE_TRIAL_TRAFFIC_LIMIT: i64 = bytes::gb(1);
pub const REMNAWAVE_TRAFFIC_LIMIT: i64 = bytes::gb(100);
pub const TRIAL_DAYS: i64 = 1;

pub const CRYPTO_RATE_INTERVAL: u64 = 1;

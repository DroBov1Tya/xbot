//! Configuration from environment variables (and `.env`).
//!
//! Every variable is validated at startup; all problems are reported at once,
//! so a broken `.env` is fixed in one pass instead of one restart per mistake.

use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

use rust_decimal::Decimal;
use url::Url;
use uuid::Uuid;

mod bytes {
    pub const GB: i64 = 1024 * 1024 * 1024;
}

/// Plausible USD price of one Telegram Star. A value outside this range is a
/// misconfiguration or a broken rate feed and would sell plans for nothing.
pub fn xtr_rate_range() -> std::ops::RangeInclusive<Decimal> {
    Decimal::new(5, 3)..=Decimal::new(5, 2)
}

// ─── Secret ───────────────────────────────────────────────────────────────────

/// A value that must never reach logs: `Debug` and `Display` print `***`.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

// ─── Config ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Config {
    // Telegram
    /// Token of the main bot: it issues Stars invoices for every bot.
    pub bot_token: Secret,
    /// Telegram ids with access to the admin panel; the first one owns the main bot.
    pub admin_ids: Vec<i64>,
    /// Custom Bot API server (e.g. a local `telegram-bot-api`).
    pub telegram_api_url: Option<Url>,

    // Database
    pub postgres_dsn: Secret,

    // Remnawave
    pub remnawave_url: Url,
    pub remnawave_token: Secret,
    pub remnawave_squad_uuids: Vec<Uuid>,
    pub traffic_limit_bytes: i64,
    pub trial_traffic_limit_bytes: i64,

    // Trial & Referral
    pub trial_days: i64,
    pub referral_bonus_days: i32,
    pub referral_pct: u32,
    pub device_limit: i32,

    // CryptoBot
    pub cryptobot_token: Secret,
    pub cryptobot_url: Url,

    // Stars: USD per Star when no fresh rate is available
    pub xtr_fallback_rate: Decimal,

    // Links shown to users
    pub support_username: String,
    pub tos_url: Url,

    // Mini App: public HTTPS URL (enables the button) and the local address to serve it on
    pub webapp_url: Option<Url>,
    pub webapp_bind: Option<std::net::SocketAddr>,

    // Files
    pub images_dir: PathBuf,

    // Workers
    pub invoices_interval: Duration,
    pub crypto_rate_interval: Duration,
}

#[derive(Debug, PartialEq)]
pub struct ConfigError(pub Vec<String>);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "invalid configuration:")?;
        for problem in &self.0 {
            writeln!(f, "  - {problem}")?;
        }
        Ok(())
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_source(|key| std::env::var(key).ok())
    }

    /// Reads from any key-value source; tests pass a map instead of the process env.
    pub fn from_source(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let mut env = Env {
            get: &get,
            problems: Vec::new(),
        };

        let config = Self {
            bot_token: env.secret("BOT_TOKEN"),
            admin_ids: env.admin_ids("ADMIN_IDS"),
            telegram_api_url: env.optional_url("TELEGRAM_API_URL"),

            postgres_dsn: env.secret("POSTGRES_DSN"),

            remnawave_url: env.url("REMNAWAVE_URL", None),
            remnawave_token: env.secret("REMNAWAVE_TOKEN"),
            remnawave_squad_uuids: env.uuid_list("REMNAWAVE_SQUAD_UUIDS"),
            traffic_limit_bytes: env.ranged("REMNAWAVE_TRAFFIC_LIMIT_GB", Some(100), 0..=100_000)
                * bytes::GB,
            trial_traffic_limit_bytes: env.ranged(
                "REMNAWAVE_TRIAL_TRAFFIC_LIMIT_GB",
                Some(1),
                0..=100_000,
            ) * bytes::GB,

            trial_days: env.ranged("TRIAL_DAYS", Some(1), 1..=365),
            referral_bonus_days: env.ranged("REFERRAL_BONUS_DAYS", Some(7), 0..=365),
            referral_pct: env.ranged("REFERRAL_PCT", Some(15), 0..=100),
            device_limit: env.ranged("DEVICE_LIMIT", Some(5), 1..=100),

            cryptobot_token: env.secret("CRYPTOBOT_TOKEN"),
            cryptobot_url: env.url("CRYPTOBOT_URL", Some("https://pay.crypt.bot")),

            xtr_fallback_rate: env.xtr_rate("XTR_FALLBACK_RATE"),

            support_username: env.username("SUPPORT_USERNAME", "talon_admin"),
            tos_url: env.url(
                "TOS_URL",
                Some("https://telegra.ph/Usloviya-ispolzovaniya-07-03-2"),
            ),

            webapp_url: env.optional_https_url("WEBAPP_URL"),
            webapp_bind: env.optional_socket("WEBAPP_BIND"),

            images_dir: PathBuf::from(env.string("IMAGES_DIR", Some("images"))),

            invoices_interval: Duration::from_secs(env.ranged("INVOICES_W", Some(30), 5..=3600)),
            crypto_rate_interval: Duration::from_secs(
                60 * env.ranged::<u64>("CRYPTO_RATE_W", Some(1), 1..=1440),
            ),
        };

        if env.problems.is_empty() {
            Ok(config)
        } else {
            Err(ConfigError(env.problems))
        }
    }

    pub fn support_url(&self) -> String {
        format!("https://t.me/{}", self.support_username)
    }
}

// ─── Parsing helpers ──────────────────────────────────────────────────────────

struct Env<'a> {
    get: &'a dyn Fn(&str) -> Option<String>,
    problems: Vec<String>,
}

impl Env<'_> {
    fn raw(&self, key: &str) -> Option<String> {
        (self.get)(key)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    fn string(&mut self, key: &str, default: Option<&str>) -> String {
        match (self.raw(key), default) {
            (Some(v), _) => v,
            (None, Some(d)) => d.to_string(),
            (None, None) => {
                self.problems.push(format!("{key} is required"));
                String::new()
            }
        }
    }

    fn secret(&mut self, key: &str) -> Secret {
        Secret::new(self.string(key, None))
    }

    fn ranged<T>(&mut self, key: &str, default: Option<T>, range: std::ops::RangeInclusive<T>) -> T
    where
        T: FromStr + PartialOrd + Copy + Default + fmt::Debug,
    {
        let value = match (self.raw(key), default) {
            (Some(v), _) => match v.parse::<T>() {
                Ok(n) => n,
                Err(_) => {
                    self.problems.push(format!("{key}={v:?} is not a number"));
                    return T::default();
                }
            },
            (None, Some(d)) => d,
            (None, None) => {
                self.problems.push(format!("{key} is required"));
                return T::default();
            }
        };
        if !range.contains(&value) {
            self.problems
                .push(format!("{key}={value:?} must be within {range:?}"));
        }
        value
    }

    fn url(&mut self, key: &str, default: Option<&str>) -> Url {
        let raw = self.string(key, default);
        match Url::parse(&raw) {
            Ok(url) if matches!(url.scheme(), "http" | "https") => url,
            _ => {
                if !raw.is_empty() {
                    self.problems
                        .push(format!("{key}={raw:?} is not an http(s) URL"));
                }
                Url::parse("http://invalid.invalid").expect("static URL")
            }
        }
    }

    fn optional_url(&mut self, key: &str) -> Option<Url> {
        self.raw(key)?;
        Some(self.url(key, None))
    }

    fn optional_https_url(&mut self, key: &str) -> Option<Url> {
        let url = self.optional_url(key)?;
        if url.scheme() != "https" {
            self.problems.push(format!("{key} must be an https URL"));
        }
        Some(url)
    }

    fn optional_socket(&mut self, key: &str) -> Option<std::net::SocketAddr> {
        let raw = self.raw(key)?;
        match raw.parse() {
            Ok(addr) => Some(addr),
            Err(_) => {
                self.problems
                    .push(format!("{key}={raw:?} must look like 172.18.0.1:8085"));
                None
            }
        }
    }

    fn admin_ids(&mut self, key: &str) -> Vec<i64> {
        let raw = self.string(key, None);
        let mut ids = Vec::new();
        for part in raw.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            match part.parse::<i64>() {
                Ok(id) if id > 0 => ids.push(id),
                _ => self
                    .problems
                    .push(format!("{key}: {part:?} is not a Telegram user id")),
            }
        }
        if ids.is_empty() && !raw.is_empty() {
            self.problems
                .push(format!("{key} must list at least one id"));
        }
        ids
    }

    fn uuid_list(&mut self, key: &str) -> Vec<Uuid> {
        let raw = self.raw(key).unwrap_or_default();
        let mut uuids = Vec::new();
        for part in raw.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            match Uuid::parse_str(part) {
                Ok(uuid) => uuids.push(uuid),
                Err(_) => self.problems.push(format!("{key}: {part:?} is not a UUID")),
            }
        }
        uuids
    }

    fn xtr_rate(&mut self, key: &str) -> Decimal {
        let raw = self.string(key, Some("0.013"));
        match Decimal::from_str(&raw) {
            Ok(rate) if xtr_rate_range().contains(&rate) => rate,
            _ => {
                self.problems.push(format!(
                    "{key}={raw:?} must be a USD price within {:?}",
                    xtr_rate_range()
                ));
                Decimal::new(13, 3)
            }
        }
    }

    fn username(&mut self, key: &str, default: &str) -> String {
        let name = self.string(key, Some(default));
        let name = name.trim_start_matches('@').to_string();
        let valid = (5..=32).contains(&name.len())
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        if !valid {
            self.problems
                .push(format!("{key}={name:?} is not a Telegram username"));
        }
        name
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

/// Minimal valid variables, used by tests.
#[doc(hidden)]
pub const TEST_VARS: [(&str, &str); 7] = [
    ("BOT_TOKEN", "1:test"),
    ("ADMIN_IDS", "1000"),
    ("POSTGRES_DSN", "postgres://unused"),
    ("REMNAWAVE_URL", "http://127.0.0.1:9"),
    ("REMNAWAVE_TOKEN", "panel-token"),
    ("CRYPTOBOT_TOKEN", "cryptobot-token"),
    ("CRYPTOBOT_URL", "http://127.0.0.1:9"),
];

impl Config {
    /// A valid configuration for tests; `overrides` replace or add variables.
    #[doc(hidden)]
    pub fn for_tests(overrides: &[(&str, &str)]) -> Self {
        Self::from_vars(overrides).expect("valid test config")
    }

    #[doc(hidden)]
    pub fn from_vars(overrides: &[(&str, &str)]) -> Result<Self, ConfigError> {
        let mut vars: std::collections::HashMap<&str, &str> = TEST_VARS.into_iter().collect();
        vars.extend(overrides.iter().copied());
        Self::from_source(|k| vars.get(k).map(|v| v.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn minimal_config_uses_defaults() {
        let cfg = Config::for_tests(&[]);
        assert_eq!(cfg.admin_ids, vec![1000]);
        assert_eq!(cfg.trial_days, 1);
        assert_eq!(cfg.referral_pct, 15);
        assert_eq!(cfg.traffic_limit_bytes, 100 * bytes::GB);
        assert_eq!(cfg.invoices_interval, Duration::from_secs(30));
        assert_eq!(cfg.support_url(), "https://t.me/talon_admin");
    }

    #[test]
    fn reports_every_problem_at_once() {
        let vars: HashMap<_, _> = [("ADMIN_IDS", "abc"), ("TRIAL_DAYS", "0")].into();
        let err = Config::from_source(|k| vars.get(k).map(|v| v.to_string())).unwrap_err();
        let text = err.to_string();
        for needle in [
            "BOT_TOKEN is required",
            "POSTGRES_DSN is required",
            "REMNAWAVE_URL is required",
            "ADMIN_IDS: \"abc\"",
            "TRIAL_DAYS=0",
        ] {
            assert!(text.contains(needle), "missing {needle:?} in:\n{text}");
        }
    }

    #[test]
    fn rejects_bad_values() {
        for (key, value) in [
            ("XTR_FALLBACK_RATE", "1.5"),
            ("XTR_FALLBACK_RATE", "abc"),
            ("REMNAWAVE_URL", "ftp://panel"),
            ("REMNAWAVE_SQUAD_UUIDS", "not-a-uuid"),
            ("SUPPORT_USERNAME", "a b"),
            ("WEBAPP_URL", "http://insecure.example"),
            ("WEBAPP_BIND", "not-an-address"),
            ("REFERRAL_PCT", "101"),
        ] {
            let err = Config::from_vars(&[(key, value)]).unwrap_err();
            assert!(err.to_string().contains(key), "{key}={value}: {err}");
        }
    }

    #[test]
    fn secrets_are_redacted() {
        let cfg = Config::for_tests(&[("BOT_TOKEN", "123:super-secret")]);
        assert!(!format!("{cfg:?}").contains("super-secret"));
        assert_eq!(cfg.bot_token.expose(), "123:super-secret");
    }

    #[test]
    fn parses_lists() {
        let cfg = Config::for_tests(&[
            ("ADMIN_IDS", " 1, 2 ,3 "),
            (
                "REMNAWAVE_SQUAD_UUIDS",
                "00000000-0000-4000-8000-000000000001,00000000-0000-4000-8000-000000000002",
            ),
            ("SUPPORT_USERNAME", "@my_support"),
        ]);
        assert_eq!(cfg.admin_ids, vec![1, 2, 3]);
        assert_eq!(cfg.remnawave_squad_uuids.len(), 2);
        assert_eq!(cfg.support_username, "my_support");
    }
}

//! Small value types shared by every layer. Each has exactly one wire format.

use std::fmt;
use std::str::FromStr;

// ─── Lang ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    Ru,
    #[default]
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Ru => "ru",
            Lang::En => "en",
        }
    }

    /// Unknown codes fall back to English.
    pub fn from_code(code: &str) -> Self {
        match code {
            "ru" => Lang::Ru,
            _ => Lang::En,
        }
    }

    /// Picks the text for this language.
    pub fn pick<T>(self, ru: T, en: T) -> T {
        match self {
            Lang::Ru => ru,
            Lang::En => en,
        }
    }
}

// ─── Plan ─────────────────────────────────────────────────────────────────────

/// A plan as buttons refer to it; matches `plans.code` in the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanCode {
    Day3,
    Week,
    Month,
    Three,
    Six,
    Year,
}

impl PlanCode {
    /// Display order.
    pub const ALL: [PlanCode; 6] = [
        PlanCode::Day3,
        PlanCode::Week,
        PlanCode::Month,
        PlanCode::Three,
        PlanCode::Six,
        PlanCode::Year,
    ];

    pub fn code(self) -> &'static str {
        match self {
            PlanCode::Day3 => "3day",
            PlanCode::Week => "week",
            PlanCode::Month => "month",
            PlanCode::Three => "three",
            PlanCode::Six => "six",
            PlanCode::Year => "year",
        }
    }
}

impl FromStr for PlanCode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        PlanCode::ALL.into_iter().find(|p| p.code() == s).ok_or(())
    }
}

impl fmt::Display for PlanCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

// ─── Asset ────────────────────────────────────────────────────────────────────

/// Crypto assets accepted through CryptoBot (checked against its getCurrencies).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asset {
    Usdt,
    Btc,
    Ltc,
    Ton,
}

impl Asset {
    pub const ALL: [Asset; 4] = [Asset::Usdt, Asset::Btc, Asset::Ltc, Asset::Ton];

    pub fn ticker(self) -> &'static str {
        match self {
            Asset::Usdt => "USDT",
            Asset::Btc => "BTC",
            Asset::Ltc => "LTC",
            Asset::Ton => "TON",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Asset::Usdt => "🪙",
            Asset::Btc => "₿",
            Asset::Ltc => "Ł",
            Asset::Ton => "💎",
        }
    }

    /// Decimal places of invoice amounts.
    pub fn decimals(self) -> u32 {
        match self {
            Asset::Usdt => 2,
            _ => 6,
        }
    }

    /// CryptoBot rejects tiny BTC invoices, so short plans are not offered in BTC.
    pub fn offers(self, duration_days: i32) -> bool {
        self != Asset::Btc || duration_days >= 180
    }
}

impl FromStr for Asset {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, ()> {
        Asset::ALL.into_iter().find(|a| a.ticker() == s).ok_or(())
    }
}

impl fmt::Display for Asset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.ticker())
    }
}

// ─── Platform ─────────────────────────────────────────────────────────────────

/// Devices with a setup guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Mac,
    Ios,
    Android,
}

impl Platform {
    pub const ALL: [Platform; 4] = [
        Platform::Windows,
        Platform::Mac,
        Platform::Ios,
        Platform::Android,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Platform::Windows => "windows",
            Platform::Mac => "mac",
            Platform::Ios => "ios",
            Platform::Android => "android",
        }
    }

    pub fn download_url(self) -> &'static str {
        match self {
            Platform::Windows | Platform::Mac => "https://github.com/Happ-proxy",
            Platform::Ios => "https://apps.apple.com/us/app/happ-proxy-utility/id6504287215",
            Platform::Android => {
                "https://play.google.com/store/apps/details?id=com.happproxy&hl=en-US"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for plan in PlanCode::ALL {
            assert_eq!(plan.code().parse::<PlanCode>(), Ok(plan));
        }
        for asset in Asset::ALL {
            assert_eq!(asset.ticker().parse::<Asset>(), Ok(asset));
        }
        for lang in [Lang::Ru, Lang::En] {
            assert_eq!(Lang::from_code(lang.code()), lang);
        }
        assert_eq!(Lang::from_code("de"), Lang::En);
        assert!(
            "GRAM".parse::<Asset>().is_err(),
            "CryptoBot does not accept GRAM"
        );
    }

    #[test]
    fn btc_offers_only_long_plans() {
        assert!(!Asset::Btc.offers(30));
        assert!(Asset::Btc.offers(180));
        assert!(Asset::Usdt.offers(3));
    }
}

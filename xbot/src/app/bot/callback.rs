//! Callback data of inline buttons.
//!
//! Callback data comes from the client and can be forged, so it is parsed into
//! this enum against an allowlist before any handler sees it. The wire format
//! is kept compatible with keyboards already sent to users.

use std::fmt;
use std::str::FromStr;

use crate::app::domain::{Asset, Lang, PlanCode, Platform};

/// Price steps offered to bot owners, in cents.
pub const PRICE_STEPS_CENTS: [i64; 8] = [-100, -50, -10, -1, 1, 10, 50, 100];

/// Voucher durations offered in the admin panel, in days.
pub const VOUCHER_DAYS: [i32; 5] = [1, 7, 30, 180, 365];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Callback {
    // Navigation
    Menu,
    BackToMenu,
    Account,
    AcceptTos,
    Help,
    HelpPlatform(Platform),
    CreateBotInfo,
    Delete,
    Language(Lang),

    // Subscription
    Trial,
    SubLink,
    Referrals,
    WithdrawFunds,

    // Payment
    PaymentMethods,
    PayWithStars,
    PayWithCrypto,
    StarsBuy(PlanCode),
    CryptoPlans(Asset),
    CryptoBuy(PlanCode, Asset),

    // Bot management
    ManageBot,
    ToggleMultiBot,
    ManagePrices,
    ManageStats,
    EditTariff(i32),
    AdjustPrice { plan_id: i32, cents: i64 },
    ManageLogo,
    ManageText,
    ManageBroadcast,

    // Admin
    AdminMenu,
    AdminVoucherCreate,
    AdminVoucherNew(i32),
}

impl FromStr for Callback {
    type Err = ();

    fn from_str(data: &str) -> Result<Self, ()> {
        use Callback::*;

        let parts: Vec<&str> = data.split(':').collect();
        let cb = match parts.as_slice() {
            ["menu"] => Menu,
            ["back_to_menu"] => BackToMenu,
            ["account_menu"] => Account,
            ["accept_tos"] => AcceptTos,
            ["help_menu"] => Help,
            ["create_bot_info"] => CreateBotInfo,
            ["delete"] => Delete,
            ["language_ru"] => Language(Lang::Ru),
            ["language_en"] => Language(Lang::En),
            [help] if help.starts_with("help_") => {
                let code = &help["help_".len()..];
                HelpPlatform(
                    Platform::ALL
                        .into_iter()
                        .find(|p| p.code() == code)
                        .ok_or(())?,
                )
            }

            ["trial_activate"] => Trial,
            ["get_sub_link"] => SubLink,
            ["referral_menu"] => Referrals,
            ["withdraw_funds"] => WithdrawFunds,

            ["payment_methods"] => PaymentMethods,
            ["pay_with_stars"] => PayWithStars,
            ["pay_with_crypto"] => PayWithCrypto,
            ["stars_buy", plan] => StarsBuy(plan.parse()?),
            ["crypto_plans", asset] => CryptoPlans(asset.parse()?),
            // Old keyboards carry a trailing amount; prices are always computed server-side.
            ["sub_buy", plan, asset] | ["sub_buy", plan, asset, _] => {
                CryptoBuy(plan.parse()?, asset.parse()?)
            }

            ["manage_my_bot"] => ManageBot,
            ["toggle_multi_bot"] => ToggleMultiBot,
            ["manage_bot_prices"] => ManagePrices,
            ["manage_bot_stats"] => ManageStats,
            ["edit_tariff", plan_id] => EditTariff(parse_plan_id(plan_id)?),
            ["adj_p", plan_id, delta] => AdjustPrice {
                plan_id: parse_plan_id(plan_id)?,
                cents: parse_price_step(delta)?,
            },
            ["manage_bot_logo"] => ManageLogo,
            ["manage_bot_text"] => ManageText,
            ["manage_bot_broadcast"] => ManageBroadcast,

            ["admin_menu"] => AdminMenu,
            ["admin_voucher_create"] => AdminVoucherCreate,
            ["admin_voucher_new", days] => {
                let days: i32 = days.parse().map_err(|_| ())?;
                if !VOUCHER_DAYS.contains(&days) {
                    return Err(());
                }
                AdminVoucherNew(days)
            }

            _ => return Err(()),
        };
        Ok(cb)
    }
}

fn parse_plan_id(raw: &str) -> Result<i32, ()> {
    match raw.parse::<i32>() {
        Ok(id) if (1..=1000).contains(&id) => Ok(id),
        _ => Err(()),
    }
}

/// Accepts "-0.50", "0.5", "1.0", "1.00" … but only the offered steps.
fn parse_price_step(raw: &str) -> Result<i64, ()> {
    let (negative, digits) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw),
    };
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() || whole.len() > 3 || frac.len() > 2 {
        return Err(());
    }
    if !whole
        .bytes()
        .chain(frac.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return Err(());
    }
    let whole: i64 = whole.parse().map_err(|_| ())?;
    let frac: i64 = format!("{frac:0<2}").parse().map_err(|_| ())?;
    let cents = (whole * 100 + frac) * if negative { -1 } else { 1 };
    if PRICE_STEPS_CENTS.contains(&cents) {
        Ok(cents)
    } else {
        Err(())
    }
}

impl fmt::Display for Callback {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Callback::*;

        match self {
            Menu => f.write_str("menu"),
            BackToMenu => f.write_str("back_to_menu"),
            Account => f.write_str("account_menu"),
            AcceptTos => f.write_str("accept_tos"),
            Help => f.write_str("help_menu"),
            HelpPlatform(p) => write!(f, "help_{}", p.code()),
            CreateBotInfo => f.write_str("create_bot_info"),
            Delete => f.write_str("delete"),
            Language(lang) => write!(f, "language_{}", lang.code()),

            Trial => f.write_str("trial_activate"),
            SubLink => f.write_str("get_sub_link"),
            Referrals => f.write_str("referral_menu"),
            WithdrawFunds => f.write_str("withdraw_funds"),

            PaymentMethods => f.write_str("payment_methods"),
            PayWithStars => f.write_str("pay_with_stars"),
            PayWithCrypto => f.write_str("pay_with_crypto"),
            StarsBuy(plan) => write!(f, "stars_buy:{plan}"),
            CryptoPlans(asset) => write!(f, "crypto_plans:{asset}"),
            CryptoBuy(plan, asset) => write!(f, "sub_buy:{plan}:{asset}"),

            ManageBot => f.write_str("manage_my_bot"),
            ToggleMultiBot => f.write_str("toggle_multi_bot"),
            ManagePrices => f.write_str("manage_bot_prices"),
            ManageStats => f.write_str("manage_bot_stats"),
            EditTariff(plan_id) => write!(f, "edit_tariff:{plan_id}"),
            AdjustPrice { plan_id, cents } => {
                let sign = if *cents < 0 { "-" } else { "" };
                let abs = cents.abs();
                write!(f, "adj_p:{plan_id}:{sign}{}.{:02}", abs / 100, abs % 100)
            }
            ManageLogo => f.write_str("manage_bot_logo"),
            ManageText => f.write_str("manage_bot_text"),
            ManageBroadcast => f.write_str("manage_bot_broadcast"),

            AdminMenu => f.write_str("admin_menu"),
            AdminVoucherCreate => f.write_str("admin_voucher_create"),
            AdminVoucherNew(days) => write!(f, "admin_voucher_new:{days}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn all_samples() -> Vec<Callback> {
        use Callback::*;
        let mut v = vec![
            Menu,
            BackToMenu,
            Account,
            AcceptTos,
            Help,
            CreateBotInfo,
            Delete,
            Language(Lang::Ru),
            Language(Lang::En),
            Trial,
            SubLink,
            Referrals,
            WithdrawFunds,
            PaymentMethods,
            PayWithStars,
            PayWithCrypto,
            ManageBot,
            ToggleMultiBot,
            ManagePrices,
            ManageStats,
            EditTariff(4),
            ManageLogo,
            ManageText,
            ManageBroadcast,
            AdminMenu,
            AdminVoucherCreate,
        ];
        v.extend(Platform::ALL.map(HelpPlatform));
        v.extend(PlanCode::ALL.map(StarsBuy));
        v.extend(Asset::ALL.map(CryptoPlans));
        for plan in PlanCode::ALL {
            v.extend(Asset::ALL.map(|a| CryptoBuy(plan, a)));
        }
        v.extend(PRICE_STEPS_CENTS.map(|cents| AdjustPrice { plan_id: 3, cents }));
        v.extend(VOUCHER_DAYS.map(AdminVoucherNew));
        v
    }

    #[test]
    fn every_callback_round_trips_and_fits_telegram_limit() {
        for cb in all_samples() {
            let wire = cb.to_string();
            assert!(wire.len() <= 64, "{wire} is longer than 64 bytes");
            assert_eq!(wire.parse::<Callback>(), Ok(cb), "{wire}");
        }
    }

    #[test]
    fn accepts_legacy_wire_formats() {
        assert_eq!(
            "sub_buy:month:USDT:4.99".parse(),
            Ok(Callback::CryptoBuy(PlanCode::Month, Asset::Usdt))
        );
        assert_eq!(
            "adj_p:1:-1.0".parse(),
            Ok(Callback::AdjustPrice {
                plan_id: 1,
                cents: -100
            })
        );
        assert_eq!(
            "adj_p:1:0.10".parse(),
            Ok(Callback::AdjustPrice {
                plan_id: 1,
                cents: 10
            })
        );
        assert_eq!(
            "help_windows".parse(),
            Ok(Callback::HelpPlatform(Platform::Windows))
        );
    }

    #[test]
    fn rejects_forged_values() {
        for data in [
            "",
            "admin_voucher_new:100000",
            "admin_voucher_new:-1",
            "adj_p:1:-1000",
            "adj_p:1:0.3",
            "adj_p:1:1e2",
            "adj_p:1:+1.0",
            "adj_p:0:1.0",
            "adj_p:abc:1.0",
            "sub_buy:month:DOGE",
            "sub_buy:forever:USDT",
            "stars_buy:month:extra",
            "crypto_plans:usdt",
            "help_linux",
            "language_de",
            "menu:extra",
        ] {
            assert_eq!(data.parse::<Callback>(), Err(()), "{data:?}");
        }
    }

    proptest! {
        #[test]
        fn parser_never_panics(data in "\\PC{0,80}") {
            let _ = data.parse::<Callback>();
        }

        #[test]
        fn parsed_callbacks_re_encode_to_valid_callbacks(data in "[a-z_:0-9.\\-A-Z]{0,40}") {
            if let Ok(cb) = data.parse::<Callback>() {
                prop_assert_eq!(cb.to_string().parse::<Callback>(), Ok(cb));
            }
        }
    }
}

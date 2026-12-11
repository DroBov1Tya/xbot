//! Telegram Mini App authentication.
//!
//! Telegram signs `initData` with a key derived from the bot token:
//! `secret = HMAC_SHA256(key = "WebAppData", msg = bot_token)` and
//! `hash = hex(HMAC_SHA256(key = secret, msg = data_check_string))`, where the
//! data check string is every other field as `key=value`, sorted, joined by `\n`.
//! See <https://core.telegram.org/bots/webapps#validating-data-received-via-the-mini-app>.

use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// `initData` is longer than this only if something is wrong.
const MAX_INIT_DATA_LEN: usize = 4096;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct WebAppUser {
    pub id: i64,
    pub first_name: String,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub language_code: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum AuthError {
    Malformed,
    BadSignature,
    Expired,
}

/// Verifies `init_data` against `bot_token` and returns the user it vouches for.
/// `now` and `max_age_secs` bound replay of leaked init data.
pub fn verify(
    init_data: &str,
    bot_token: &str,
    now: i64,
    max_age_secs: i64,
) -> Result<WebAppUser, AuthError> {
    if init_data.is_empty() || init_data.len() > MAX_INIT_DATA_LEN {
        return Err(AuthError::Malformed);
    }

    let mut hash = None;
    let mut fields: Vec<(String, String)> = Vec::new();
    for (key, value) in url::form_urlencoded::parse(init_data.as_bytes()) {
        if key == "hash" {
            if hash.replace(value.into_owned()).is_some() {
                return Err(AuthError::Malformed);
            }
        } else {
            fields.push((key.into_owned(), value.into_owned()));
        }
    }
    let hash = hex::decode(hash.ok_or(AuthError::Malformed)?).map_err(|_| AuthError::Malformed)?;

    fields.sort_by(|a, b| a.0.cmp(&b.0));
    let check_string = fields
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n");

    let mut secret = HmacSha256::new_from_slice(b"WebAppData").expect("any key length");
    secret.update(bot_token.as_bytes());
    let secret = secret.finalize().into_bytes();

    let mut mac = HmacSha256::new_from_slice(&secret).expect("any key length");
    mac.update(check_string.as_bytes());
    // Constant-time comparison.
    mac.verify_slice(&hash)
        .map_err(|_| AuthError::BadSignature)?;

    let field = |name: &str| {
        fields
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };

    let auth_date: i64 = field("auth_date")
        .and_then(|v| v.parse().ok())
        .ok_or(AuthError::Malformed)?;
    if now - auth_date > max_age_secs || auth_date - now > 60 {
        return Err(AuthError::Expired);
    }

    let user: WebAppUser = serde_json::from_str(field("user").ok_or(AuthError::Malformed)?)
        .map_err(|_| AuthError::Malformed)?;
    if user.id <= 0 {
        return Err(AuthError::Malformed);
    }
    Ok(user)
}

/// Signs fields the way Telegram does; used by tests.
#[doc(hidden)]
pub fn sign(fields: &[(&str, &str)], bot_token: &str) -> String {
    let mut sorted: Vec<_> = fields.to_vec();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    let check_string = sorted
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\n");

    let mut secret = HmacSha256::new_from_slice(b"WebAppData").expect("any key length");
    secret.update(bot_token.as_bytes());
    let secret = secret.finalize().into_bytes();
    let mut mac = HmacSha256::new_from_slice(&secret).expect("any key length");
    mac.update(check_string.as_bytes());
    let hash = hex::encode(mac.finalize().into_bytes());

    let mut out = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in fields {
        out.append_pair(k, v);
    }
    out.append_pair("hash", &hash);
    out.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    const TOKEN: &str = "123456:ABC-test-token";
    const NOW: i64 = 1_800_000_000;
    const USER: &str = r#"{"id":42,"first_name":"Ann","language_code":"ru"}"#;

    fn signed(auth_date: i64) -> String {
        sign(
            &[
                ("auth_date", &auth_date.to_string()),
                ("query_id", "AAE"),
                ("user", USER),
            ],
            TOKEN,
        )
    }

    #[test]
    fn accepts_fresh_signed_data() {
        let user = verify(&signed(NOW - 10), TOKEN, NOW, 3600).unwrap();
        assert_eq!(user.id, 42);
        assert_eq!(user.language_code.as_deref(), Some("ru"));
    }

    #[test]
    fn rejects_other_bots_token() {
        assert_eq!(
            verify(&signed(NOW), "999:other", NOW, 3600),
            Err(AuthError::BadSignature)
        );
    }

    #[test]
    fn rejects_tampered_user() {
        let forged = signed(NOW).replace("%22id%22%3A42", "%22id%22%3A1");
        assert_eq!(
            verify(&forged, TOKEN, NOW, 3600),
            Err(AuthError::BadSignature)
        );
    }

    #[test]
    fn rejects_old_and_future_data() {
        assert_eq!(
            verify(&signed(NOW - 7200), TOKEN, NOW, 3600),
            Err(AuthError::Expired)
        );
        assert_eq!(
            verify(&signed(NOW + 600), TOKEN, NOW, 3600),
            Err(AuthError::Expired)
        );
    }

    #[test]
    fn rejects_malformed_input() {
        for data in [
            "",
            "hash=zz",
            "auth_date=1",
            "hash=00&hash=00",
            &"a".repeat(5000),
        ] {
            assert!(verify(data, TOKEN, NOW, 3600).is_err(), "{data}");
        }
    }

    proptest! {
        #[test]
        fn never_panics(data in "\\PC{0,300}") {
            let _ = verify(&data, TOKEN, NOW, 3600);
        }
    }
}

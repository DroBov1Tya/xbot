pub mod admin;
pub mod menu;
pub mod payment;

use teloxide::types::InlineKeyboardButton as Btn;
use url::Url;

use crate::app::bot::callback::Callback;

/// A callback button; the data always comes from [`Callback`], so it matches the router.
fn cb(label: impl Into<String>, callback: Callback) -> Btn {
    Btn::callback(label, callback.to_string())
}

/// A link button; links are static or validated before they get here.
fn link(label: impl Into<String>, url: Url) -> Btn {
    Btn::url(label, url)
}

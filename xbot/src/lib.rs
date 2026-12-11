//! xbot: Telegram bot for selling VPN subscriptions on top of a Remnawave panel.
//!
//! Layers, from the outside in:
//! - `app::bot` — Telegram handlers, keyboards and texts;
//! - `app::services` — business rules (payments, subscriptions, vouchers);
//! - `app::database` — SQL queries, one module per table group;
//! - `app::gateway` — HTTP clients for Remnawave, CryptoBot and rate feeds;
//! - `app::workers` — background loops (bot manager, invoices, rates, reminders).

pub mod app;
pub mod config;
pub mod logger;

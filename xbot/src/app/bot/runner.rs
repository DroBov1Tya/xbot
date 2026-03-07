use std::sync::Arc;

use anyhow::Error;
use dptree::case;
use sqlx::PgPool;
use teloxide::{
    dispatching::{
        UpdateHandler,
        dialogue::{Dialogue, InMemStorage},
    },
    filter_command,
    prelude::*,
    types::{CallbackQuery, Message},
    utils::command::BotCommands,
};
use tracing::info;

use super::handlers::{callbacks, commands};

// ─── Types ───────────────────────────────────────────────────────────────────

pub type HandlerResult = Result<(), Error>;
pub type MyDialogue = Dialogue<State, InMemStorage<State>>;

// ─── State ───────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, Default)]
pub enum State {
    #[default]
    Idle,
    WaitingForVoucher,
}

// ─── Commands ────────────────────────────────────────────────────────────────

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Available commands:")]
pub enum Command {
    #[command(description = "Show help.")]
    Help,
    #[command(description = "Start.")]
    Start,
    #[command(description = "Open menu.")]
    Menu,
    #[command(description = "Activate a voucher.")]
    Voucher,
    #[command(description = "Admin panel.")]
    Admin,
}

// ─── Shared State ────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct AppState {
    pub pool: Arc<PgPool>,
}

impl AppState {
    pub fn new(pool: Arc<PgPool>) -> Self {
        Self { pool }
    }
}

// ─── Dispatcher ──────────────────────────────────────────────────────────────

pub async fn start_bot(token: String, pool: Arc<PgPool>) {
    let bot = Bot::new(token);
    let state = Arc::new(AppState::new(pool));

    if let Err(e) = commands::set_commands(&bot).await {
        eprintln!("Failed to set bot commands: {e}");
    }

    info!("🤖 Dispatcher is running");

    Dispatcher::builder(bot, schema())
        .dependencies(dptree::deps![InMemStorage::<State>::new(), state])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

// ─── Schema ──────────────────────────────────────────────────────────────────

fn schema() -> UpdateHandler<Error> {
    dptree::entry()
        .branch(message_handler())
        .branch(callback_handler())
}

fn message_handler() -> UpdateHandler<Error> {
    Update::filter_message()
        .enter_dialogue::<Message, InMemStorage<State>, State>()
        .branch(
            filter_command::<Command, _>()
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Start].endpoint(commands::handle_start)),
                )
                .branch(
                    case![State::Idle].branch(case![Command::Help].endpoint(commands::handle_help)),
                )
                .branch(
                    case![State::Idle].branch(case![Command::Menu].endpoint(commands::handle_menu)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Voucher].endpoint(commands::handle_voucher)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Admin].endpoint(commands::handle_admin)),
                ),
        )
        .branch(case![State::WaitingForVoucher].endpoint(commands::receive_voucher))
}

fn callback_handler() -> UpdateHandler<Error> {
    Update::filter_callback_query().endpoint(route_callback)
}

// ─── Callback Router ─────────────────────────────────────────────────────────

async fn route_callback(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> HandlerResult {
    let data = match &query.data {
        Some(d) => d.clone(),
        None => {
            info!("⚠️ Received callback with no data");
            return Ok(());
        }
    };

    info!("🔘 Callback: {:?}", data);

    let parts: Vec<&str> = data.split_whitespace().collect();

    match parts.as_slice() {
        // ── Navigation ───────────────────────────────────────────────────────
        ["menu"] => callbacks::menu::open(bot, query, state).await,
        ["learn_more"] => callbacks::menu::learn_more(bot, query, state).await,
        ["account_menu"] => callbacks::menu::account(bot, query, state).await,
        ["help"] => callbacks::menu::help(bot, query, state).await,
        ["back_to_menu"] => callbacks::menu::back(bot, query, state).await,
        ["delete"] => callbacks::menu::delete(bot, query, state).await,

        // ── Language ─────────────────────────────────────────────────────────
        ["language_en"] => callbacks::menu::set_language(bot, query, state, "en").await,
        ["language_ru"] => callbacks::menu::set_language(bot, query, state, "ru").await,

        // ── Payments ─────────────────────────────────────────────────────────
        ["top_up_balance"] => callbacks::payment::top_up(bot, query, state).await,
        ["pay_with_crypto"] => callbacks::payment::select_crypto(bot, query, state).await,
        ["pay_with_usdt"] => callbacks::payment::pay(bot, query, state, "USDT").await,
        ["pay_with_btc"] => callbacks::payment::pay(bot, query, state, "BTC").await,
        ["pay_with_ltc"] => callbacks::payment::pay(bot, query, state, "LTC").await,
        ["pay_with_ton"] => callbacks::payment::pay(bot, query, state, "TON").await,

        // ── Subscriptions ─────────────────────────────────────────────────────
        ["one_month_subscription", asset, amount] => {
            callbacks::payment::create_invoice(bot, query, state, "month", asset, amount).await
        }
        ["six_month_subscription", asset, amount] => {
            callbacks::payment::create_invoice(bot, query, state, "six", asset, amount).await
        }
        ["year_subscription", asset, amount] => {
            callbacks::payment::create_invoice(bot, query, state, "year", asset, amount).await
        }

        // ── Admin ─────────────────────────────────────────────────────────────
        ["admin_voucher_menu"] => callbacks::admin::voucher_menu(bot, query, state).await,
        ["admin_create_voucher", duration] => {
            callbacks::admin::create_voucher(bot, query, state, duration.to_string()).await
        }

        _ => {
            info!("⚠️ Unknown callback: {:?}", data);
            Ok(())
        }
    }
}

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
    types::{CallbackQuery, Message, PreCheckoutQuery},
    utils::command::BotCommands,
};
use tracing::info;
use tokio::sync::mpsc::Receiver;

use crate::app::{database::bot::TgBot, utils::notify};
use super::handlers::{callbacks, commands};

pub type HandlerResult = Result<(), Error>;
pub type MyDialogue = Dialogue<State, InMemStorage<State>>;

#[derive(Clone, Debug, Default)]
pub enum State {
    #[default]
    Idle,
    WaitingForVoucher,
}

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "Available commands:")]
pub enum Command {
    #[command(description = "Start.")]
    Start,
    #[command(description = "Open menu.")]
    Menu,
    #[command(description = "Show help.")]
    Help,
    #[command(description = "Activate a voucher.")]
    Voucher,
    #[command(description = "Admin panel.")]
    Admin,
    #[command(description = "Create your own bot")]
    Createbot
}

#[derive(Clone)]
pub struct AppState {
    pub pool: Arc<PgPool>,
    pub bot_info: TgBot,
}

impl AppState {
    pub fn new(pool: Arc<PgPool>, bot_info: TgBot) -> Self {
        Self { pool, bot_info }
    }
}

pub async fn start_bot(bot_info: TgBot, pool: Arc<PgPool>, mut notify_rx: Receiver<notify::PaymentNotification>) {
    let bot = Bot::new(&bot_info.bot_token);
    let state = Arc::new(AppState::new(pool.clone(), bot_info.clone()));

    if let Err(e) = commands::set_commands(&bot).await {
        eprintln!("set_commands failed: {e}");
    }

    let msg = format!("🤖 Bot {} is running", bot_info.bot_name);
    info!(msg);
    
    notify::spawn_notification_worker(bot.clone(), pool.clone(), notify_rx);

    Dispatcher::builder(bot, schema())
        .dependencies(dptree::deps![InMemStorage::<State>::new(), state])
        .build()
        .dispatch()
        .await;
}

fn schema() -> UpdateHandler<Error> {
    dptree::entry()
        .branch(message_handler())
        .branch(callback_handler())
        .branch(pre_checkout_handler())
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
                    case![State::Idle].branch(case![Command::Menu].endpoint(commands::handle_menu)),
                )
                .branch(
                    case![State::Idle].branch(case![Command::Help].endpoint(commands::handle_help)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Voucher].endpoint(commands::handle_voucher)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Admin].endpoint(commands::handle_admin)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Createbot].endpoint(commands::create_bot)),
                ),
        )
        .branch(case![State::WaitingForVoucher].endpoint(commands::receive_voucher))
        .branch(
            dptree::filter(|msg: Message| msg.successful_payment().is_some())
                .endpoint(callbacks::rw_controller::handle_successful_payment_stars),
        )
    // .branch(
    //     dptree::filter(|msg: Message| msg.refunded_payment().is_some())
    //         .endpoint(callbacks::rw_controller::handle_refunded_payment)
    // )
}

fn callback_handler() -> UpdateHandler<Error> {
    Update::filter_callback_query().endpoint(route_callback)
}

fn pre_checkout_handler() -> UpdateHandler<Error> {
    Update::filter_pre_checkout_query().endpoint(callbacks::rw_controller::handle_pre_checkout)
}

async fn route_callback(bot: Bot, query: CallbackQuery, state: Arc<AppState>) -> HandlerResult {
    let data = match &query.data {
        Some(d) => d.clone(),
        None => return Ok(()),
    };

    info!("callback: {}", data);

    let parts: Vec<&str> = data.split_whitespace().collect();

    match parts.as_slice() {
        // ── Navigation ────────────────────────────────────────────────────────
        ["menu"] => callbacks::menu::open(bot, query, state).await,
        ["back_to_menu"] => callbacks::menu::back(bot, query, state).await,
        ["account_menu"] => callbacks::menu::account(bot, query, state).await,
        ["help_menu"] => callbacks::menu::help(bot, query, state).await,
        ["create_bot_info"] => callbacks::menu::create_bot_info_menu(bot, query, state).await,
        ["delete"] => callbacks::menu::delete(bot, query, state).await,

        // ── Language ──────────────────────────────────────────────────────────
        ["language_en"] => callbacks::menu::set_language(bot, query, state, "en").await,
        ["language_ru"] => callbacks::menu::set_language(bot, query, state, "ru").await,

        // ── Trial & Subscription ──────────────────────────────────────────────
        ["trial_activate"] => callbacks::rw_controller::handle_trial(bot, query, state).await,
        ["get_sub_link"] => callbacks::rw_controller::handle_get_sub_link(bot, query, state).await,

        // ── Referals ──────────────────────────────────────────────
        ["referral_menu"]   => callbacks::menu::referrals(bot, query, state).await,
        ["withdraw_funds"]   => callbacks::menu::referrals(bot, query, state).await,

        // ── Payment methods ───────────────────────────────────────────────────
        ["payment_methods"] => callbacks::payment::select_method(bot, query, state).await,
        ["pay_with_stars"] => callbacks::payment::select_stars(bot, query, state).await,
        ["pay_with_crypto"] => callbacks::payment::select_crypto(bot, query, state).await,

        // ── Stars plans: "stars_buy month" | "stars_buy six" | "stars_buy year"
        ["stars_buy", duration] => {
            callbacks::payment::create_stars_invoice(bot, query, state, duration).await
        }
        ["test_activate_stars", duration] => {
            callbacks::rw_controller::handle_test_stars(bot, query, state, duration).await
        }

        // ── Crypto currency: "crypto_plans USDT" | "crypto_plans BTC" | ...
        ["crypto_plans", currency] => {
            callbacks::payment::select_crypto_plan(bot, query, state, currency).await
        }

        // ── Crypto invoice: "sub_buy month USDT 4.99"
        ["sub_buy", duration, currency, amount] => {
            callbacks::payment::create_crypto_invoice(bot, query, state, duration, currency, amount)
                .await
        }

        // ── Admin ─────────────────────────────────────────────────────────────
        ["admin_menu"] => callbacks::admin::menu(bot, query, state).await,
        ["admin_voucher_create"] => callbacks::admin::voucher_duration(bot, query, state).await,
        ["admin_voucher_new", days] => {
            callbacks::admin::create_voucher(bot, query, state, days).await
        }

        _ => {
            info!("unknown callback: {}", data);
            Ok(())
        }
    }
}

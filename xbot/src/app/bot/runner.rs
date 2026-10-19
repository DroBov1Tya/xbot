use anyhow::Error;
use dptree::case;
use moka::future::Cache;
use sqlx::PgPool;
use std::sync::Arc;
use teloxide::adaptors::throttle::{Limits, Throttle};
use teloxide::{
    dispatching::{
        UpdateHandler,
        dialogue::{Dialogue, InMemStorage},
    },
    filter_command,
    prelude::*,
    types::{CallbackQuery, Message, PreCheckoutQuery, Update, UpdateKind},
    utils::command::BotCommands,
};
use tokio::sync::mpsc::Sender;
use tokio::time::Duration;
use tracing::info;

use super::handlers::{callbacks, commands};
use crate::app::{database::bot::TgBot, utils::notify};
use crate::config;

pub type MyBot = Throttle<Bot>;
pub type HandlerResult = Result<(), Error>;
pub type MyDialogue = Dialogue<State, InMemStorage<State>>;

#[derive(Clone, Debug, Default)]
pub enum State {
    #[default]
    Idle,
    WaitingForVoucher,
    AwaitingBotLogo {
        bot_uuid: String,
    },
    AwaitingBotStartText {
        bot_uuid: String,
    },
    AwaitingBotBroadcast {
        bot_uuid: String,
    },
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
    Createbot,
}

#[derive(Clone)]
pub struct AppState {
    pub pool: Arc<PgPool>,
    pub bot_info: TgBot,
    pub notify_tx: Sender<notify::PaymentNotification>,
    pub rate_limit_cache: Cache<i64, ()>,
}

impl AppState {
    pub fn new(
        pool: Arc<PgPool>,
        bot_info: TgBot,
        notify_tx: Sender<notify::PaymentNotification>,
    ) -> Self {
        Self {
            pool,
            bot_info,
            notify_tx,
            rate_limit_cache: Cache::builder()
                .time_to_live(Duration::from_millis(config::cfg().users_to_bot))
                .build(),
        }
    }

    /// The bot may have no owner (the column is nullable), so this never panics.
    pub fn is_owner(&self, user_uuid: &str) -> bool {
        self.bot_info.owner_uid.as_deref() == Some(user_uuid)
    }
}

async fn check_global_rate_limit(update: Update, state: Arc<AppState>) -> bool {
    match &update.kind {
        UpdateKind::PreCheckoutQuery(_) => return true,
        UpdateKind::Message(msg) if msg.successful_payment().is_some() => return true,
        _ => {}
    }

    let tg_id = match &update.kind {
        UpdateKind::Message(msg) | UpdateKind::EditedMessage(msg) => {
            if let Some(user) = msg.from() {
                user.id.0 as i64
            } else {
                return true;
            }
        }
        UpdateKind::CallbackQuery(query) => query.from.id.0 as i64,
        UpdateKind::PreCheckoutQuery(query) => query.from.id.0 as i64,
        _ => return true,
    };

    if state.rate_limit_cache.contains_key(&tg_id) {
        return false;
    }

    state.rate_limit_cache.insert(tg_id, ()).await;
    true
}

pub async fn start_bot(
    bot_info: TgBot,
    pool: Arc<PgPool>,
    notify_tx: Sender<notify::PaymentNotification>,
) {
    let bot = Bot::new(&bot_info.bot_token);
    let state = Arc::new(AppState::new(pool, bot_info.clone(), notify_tx));

    let custom_limits = Limits {
        messages_per_sec_chat: config::cfg().messages_per_sec_chat,
        messages_per_sec_overall: config::cfg().messages_per_sec_overall,
        messages_per_min_chat: config::cfg().messages_per_min_chat,
        messages_per_min_channel_or_supergroup: config::cfg()
            .messages_per_min_channel_or_supergroup,
    };
    let throttled_bot = bot.throttle(custom_limits);

    if let Err(e) = commands::idle::set_commands(&throttled_bot).await {
        tracing::error!("set_commands failed bot={}: {}", bot_info.bot_name, e);
    }

    let msg = format!("🤖 Bot {} is running", bot_info.bot_name);
    info!(msg);

    Dispatcher::builder(throttled_bot, schema())
        .dependencies(dptree::deps![InMemStorage::<State>::new(), state])
        .build()
        .dispatch()
        .await;
}

fn schema() -> UpdateHandler<Error> {
    dptree::entry()
        .filter_async(check_global_rate_limit)
        .branch(message_handler())
        .branch(callback_handler())
        .branch(pre_checkout_handler())
}

fn message_handler() -> UpdateHandler<Error> {
    Update::filter_message()
        .enter_dialogue::<Message, InMemStorage<State>, State>()
        // Payments first: a pending dialogue (e.g. waiting for a voucher) must never swallow them.
        .branch(
            dptree::filter(|msg: Message| msg.successful_payment().is_some())
                .endpoint(callbacks::rw_controller::handle_successful_payment_stars),
        )
        .branch(
            filter_command::<Command, _>()
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Start].endpoint(commands::idle::handle_start)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Menu].endpoint(commands::idle::handle_menu)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Help].endpoint(commands::idle::handle_help)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Voucher].endpoint(commands::idle::handle_voucher)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Admin].endpoint(commands::idle::handle_admin)),
                )
                .branch(
                    case![State::Idle]
                        .branch(case![Command::Createbot].endpoint(commands::idle::create_bot)),
                ),
        )
        .branch(case![State::WaitingForVoucher].endpoint(commands::voucher::receive_voucher))
        .branch(
            case![State::AwaitingBotLogo { bot_uuid }]
                .endpoint(commands::bot_management::handle_awaiting_logo),
        )
        .branch(
            case![State::AwaitingBotStartText { bot_uuid }]
                .endpoint(commands::bot_management::handle_awaiting_start_text),
        )
        .branch(
            case![State::AwaitingBotBroadcast { bot_uuid }]
                .endpoint(commands::bot_management::handle_awaiting_broadcast),
        )
}

fn callback_handler() -> UpdateHandler<Error> {
    Update::filter_callback_query()
        .enter_dialogue::<CallbackQuery, InMemStorage<State>, State>()
        .endpoint(route_callback)
}

fn pre_checkout_handler() -> UpdateHandler<Error> {
    Update::filter_pre_checkout_query().endpoint(callbacks::rw_controller::handle_pre_checkout)
}

async fn route_callback(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> HandlerResult {
    let data = match &query.data {
        Some(d) => d.clone(),
        None => return Ok(()),
    };

    info!("callback: {}", data);

    let parts: Vec<&str> = data.split(':').collect();

    match parts.as_slice() {
        // ── Navigation ────────────────────────────────────────────────────────
        ["menu"] => callbacks::menu::open(bot, query, state).await,
        ["back_to_menu"] => callbacks::menu::back(bot, query, state).await,
        ["account_menu"] => callbacks::menu::account(bot, query, state).await,
        ["accept_tos"] => callbacks::menu::accept_tos(bot, query, state).await,
        ["help_menu"] => callbacks::menu::help(bot, query, state).await,
        ["help_windows"] => callbacks::menu::help_windows(bot, query, state).await,
        ["help_mac"] => callbacks::menu::help_mac(bot, query, state).await,
        ["help_ios"] => callbacks::menu::help_ios(bot, query, state).await,
        ["help_android"] => callbacks::menu::help_android(bot, query, state).await,
        ["create_bot_info"] => callbacks::menu::create_bot_info(bot, query, state).await,
        ["delete"] => callbacks::menu::delete(bot, query, state).await,

        // ── Bot Manage Center ──────────────────────────────────────────────────────────
        ["manage_my_bot"] => callbacks::bot_menu::manage_my_bot(bot, query, state).await,
        ["toggle_multi_bot"] => callbacks::bot_menu::toggle_multi_bot(bot, query, state).await,
        ["manage_bot_prices"] => callbacks::bot_menu::manage_bot_prices(bot, query, state).await,
        ["manage_bot_stats"] => callbacks::bot_menu::manage_bot_stats(bot, query, state).await,
        ["edit_tariff", plan_id] => {
            callbacks::bot_menu::edit_bot_tariffs(bot, query, state, plan_id).await
        }
        ["adj_p", plan_id, delta] => {
            callbacks::bot_menu::adjust_bot_price(bot, query, state, plan_id, delta).await
        }
        ["manage_bot_logo"] => {
            callbacks::bot_menu::request_bot_logo(bot, query, dialogue, state).await
        }
        ["manage_bot_text"] => {
            callbacks::bot_menu::request_bot_start_text(bot, query, dialogue, state).await
        }
        ["manage_bot_broadcast"] => {
            callbacks::bot_menu::request_bot_broadcast(bot, query, dialogue, state).await
        }

        // ── Language ──────────────────────────────────────────────────────────
        ["language_en"] => callbacks::menu::set_language(bot, query, state, "en").await,
        ["language_ru"] => callbacks::menu::set_language(bot, query, state, "ru").await,

        // ── Trial & Subscription ──────────────────────────────────────────────
        ["trial_activate"] => callbacks::rw_controller::handle_trial(bot, query, state).await,
        ["get_sub_link"] => callbacks::rw_controller::handle_get_sub_link(bot, query, state).await,

        // ── Referals ──────────────────────────────────────────────
        ["referral_menu"] => callbacks::menu::referrals(bot, query, state).await,
        ["withdraw_funds"] => callbacks::menu::referrals(bot, query, state).await,

        // ── Payment methods ───────────────────────────────────────────────────
        ["payment_methods"] => callbacks::payment::select_method(bot, query, state).await,
        ["pay_with_stars"] => callbacks::payment::select_stars(bot, query, state).await,
        ["pay_with_crypto"] => callbacks::payment::select_crypto(bot, query, state).await,

        // ── Stars plans: "stars_buy month" | "stars_buy six" | "stars_buy year"
        ["stars_buy", duration] => {
            callbacks::payment::create_stars_invoice(bot, query, state, duration).await
        }

        // ── Crypto currency: "crypto_plans USDT" | "crypto_plans BTC" | ...
        ["crypto_plans", currency] => {
            callbacks::payment::select_crypto_plan(bot, query, state, currency).await
        }

        // ── Crypto invoice: "sub_buy:month:USDT"
        // The trailing amount of old keyboards is ignored: prices are computed server-side.
        ["sub_buy", duration, currency] | ["sub_buy", duration, currency, _] => {
            callbacks::payment::create_crypto_invoice(bot, query, state, duration, currency).await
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

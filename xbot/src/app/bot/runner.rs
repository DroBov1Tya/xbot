use std::sync::Arc;

use anyhow::Error;
use dptree::case;
use moka::future::Cache;
use teloxide::adaptors::throttle::{Limits, Throttle};
use teloxide::{
    dispatching::{
        UpdateHandler,
        dialogue::{Dialogue, InMemStorage},
    },
    filter_command,
    prelude::*,
    types::{CallbackQuery, Message, Update, UpdateKind},
    utils::command::BotCommands,
};
use tokio::time::Duration;
use tracing::{info, warn};

use super::callback::Callback;
use super::handlers::{callbacks, commands};
use crate::app::context::AppContext;
use crate::app::database::bot::TgBot;

pub type MyBot = Throttle<Bot>;
pub type HandlerResult = Result<(), Error>;
pub type MyDialogue = Dialogue<State, InMemStorage<State>>;

/// Minimum gap between two updates from one user; extra updates are dropped.
const USER_UPDATE_GAP: Duration = Duration::from_millis(300);

/// Outgoing message limits per bot (Telegram allows more; this keeps a margin).
const LIMITS: Limits = Limits {
    messages_per_sec_chat: 3,
    messages_per_sec_overall: 3,
    messages_per_min_chat: 40,
    messages_per_min_channel_or_supergroup: 40,
};

#[derive(Clone, Debug, Default)]
pub enum State {
    #[default]
    Idle,
    WaitingForVoucher,
    AwaitingBotLogo,
    AwaitingBotStartText,
    AwaitingBotBroadcast,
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

/// Per-bot state shared by its handlers.
pub struct AppState {
    pub ctx: Arc<AppContext>,
    pub bot_info: TgBot,
    rate_limit_cache: Cache<i64, ()>,
}

impl AppState {
    pub fn new(ctx: Arc<AppContext>, bot_info: TgBot) -> Self {
        Self {
            ctx,
            bot_info,
            rate_limit_cache: Cache::builder().time_to_live(USER_UPDATE_GAP).build(),
        }
    }
}

async fn check_global_rate_limit(update: Update, state: Arc<AppState>) -> bool {
    let tg_id = match &update.kind {
        // Payments are never dropped.
        UpdateKind::PreCheckoutQuery(_) => return true,
        UpdateKind::Message(msg) if msg.successful_payment().is_some() => return true,
        UpdateKind::Message(msg) | UpdateKind::EditedMessage(msg) => match &msg.from {
            Some(user) => user.id.0 as i64,
            None => return true,
        },
        UpdateKind::CallbackQuery(query) => query.from.id.0 as i64,
        _ => return true,
    };

    if state.rate_limit_cache.contains_key(&tg_id) {
        return false;
    }
    state.rate_limit_cache.insert(tg_id, ()).await;
    true
}

pub async fn start_bot(ctx: Arc<AppContext>, bot_info: TgBot) {
    let bot = ctx.telegram_bot(&bot_info.bot_token).throttle(LIMITS);
    let state = Arc::new(AppState::new(ctx, bot_info.clone()));

    if let Err(e) = commands::idle::set_commands(&bot).await {
        warn!("set_commands failed bot={}: {}", bot_info.bot_name, e);
    }

    info!("🤖 Bot {} is running", bot_info.bot_name);

    Dispatcher::builder(bot, schema())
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
            filter_command::<Command, _>().branch(
                case![State::Idle]
                    .branch(case![Command::Start].endpoint(commands::idle::handle_start))
                    .branch(case![Command::Menu].endpoint(commands::idle::handle_menu))
                    .branch(case![Command::Help].endpoint(commands::idle::handle_help))
                    .branch(case![Command::Voucher].endpoint(commands::idle::handle_voucher))
                    .branch(case![Command::Admin].endpoint(commands::idle::handle_admin))
                    .branch(case![Command::Createbot].endpoint(commands::idle::create_bot)),
            ),
        )
        .branch(case![State::WaitingForVoucher].endpoint(commands::voucher::receive_voucher))
        .branch(
            case![State::AwaitingBotLogo].endpoint(commands::bot_management::handle_awaiting_logo),
        )
        .branch(
            case![State::AwaitingBotStartText]
                .endpoint(commands::bot_management::handle_awaiting_start_text),
        )
        .branch(
            case![State::AwaitingBotBroadcast]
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
    let Some(data) = query.data.as_deref() else {
        return Ok(());
    };

    let Ok(callback) = data.parse::<Callback>() else {
        warn!("unknown callback from tg_id={}: {:?}", query.from.id, data);
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    };

    use Callback::*;
    use callbacks::{admin, bot_menu, menu, payment, rw_controller};

    match callback {
        // ── Navigation ────────────────────────────────────────────────────────
        Menu => menu::open(bot, query, state).await,
        BackToMenu => menu::back(bot, query, state).await,
        Account => menu::account(bot, query, state).await,
        AcceptTos => menu::accept_tos(bot, query, state).await,
        Help => menu::help(bot, query, state).await,
        HelpPlatform(platform) => menu::help_platform(bot, query, state, platform).await,
        CreateBotInfo => menu::create_bot_info(bot, query, state).await,
        Delete => menu::delete(bot, query, state).await,
        Language(lang) => menu::set_language(bot, query, state, lang).await,

        // ── Trial & Subscription ──────────────────────────────────────────────
        Trial => rw_controller::handle_trial(bot, query, state).await,
        SubLink => rw_controller::handle_get_sub_link(bot, query, state).await,

        // ── Referrals ─────────────────────────────────────────────────────────
        Referrals | WithdrawFunds => menu::referrals(bot, query, state).await,

        // ── Payment ───────────────────────────────────────────────────────────
        PaymentMethods => payment::select_method(bot, query, state).await,
        PayWithStars => payment::select_stars(bot, query, state).await,
        PayWithCrypto => payment::select_crypto(bot, query, state).await,
        StarsBuy(plan) => payment::create_stars_invoice(bot, query, state, plan).await,
        CryptoPlans(asset) => payment::select_crypto_plan(bot, query, state, asset).await,
        CryptoBuy(plan, asset) => {
            payment::create_crypto_invoice(bot, query, state, plan, asset).await
        }

        // ── Bot Manage Center ─────────────────────────────────────────────────
        ManageBot => bot_menu::manage_my_bot(bot, query, state).await,
        ToggleMultiBot => bot_menu::toggle_multi_bot(bot, query, state).await,
        ManagePrices => bot_menu::manage_bot_prices(bot, query, state).await,
        ManageStats => bot_menu::manage_bot_stats(bot, query, state).await,
        EditTariff(plan_id) => bot_menu::edit_bot_tariffs(bot, query, state, plan_id).await,
        AdjustPrice { plan_id, cents } => {
            bot_menu::adjust_bot_price(bot, query, state, plan_id, cents).await
        }
        ManageLogo => bot_menu::request_bot_logo(bot, query, dialogue, state).await,
        ManageText => bot_menu::request_bot_start_text(bot, query, dialogue, state).await,
        ManageBroadcast => bot_menu::request_bot_broadcast(bot, query, dialogue, state).await,

        // ── Admin ─────────────────────────────────────────────────────────────
        AdminMenu => admin::menu(bot, query, state).await,
        AdminVoucherCreate => admin::voucher_duration(bot, query, state).await,
        AdminVoucherNew(days) => admin::create_voucher(bot, query, state, days).await,
    }
}

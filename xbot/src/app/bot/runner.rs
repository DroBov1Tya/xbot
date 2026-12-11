use std::sync::Arc;

use anyhow::Error;
use dptree::case;
use moka::future::Cache;
use std::sync::atomic::{AtomicBool, Ordering};
use teloxide::adaptors::throttle::{Limits, Throttle};
use teloxide::{ApiError, RequestError};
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
use tokio::sync::{Notify, watch};
use tokio::time::Duration;
use tracing::{error, info, warn};

use super::callback::Callback;
use super::handlers::{callbacks, commands};
use super::utils::text;
use crate::app::context::AppContext;
use crate::app::database::bot::TgBot;
use crate::app::database::{bot as db_bot, user};
use crate::app::domain::Lang;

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
    /// Users who asked for a withdrawal recently; admins get one request per hour.
    pub withdraw_cooldown: Cache<i64, ()>,
}

impl AppState {
    pub fn new(ctx: Arc<AppContext>, bot_info: TgBot) -> Self {
        Self {
            ctx,
            bot_info,
            rate_limit_cache: Cache::builder().time_to_live(USER_UPDATE_GAP).build(),
            withdraw_cooldown: Cache::builder()
                .time_to_live(Duration::from_secs(3600))
                .build(),
        }
    }

    /// The Mini App link for this bot (`?b=<bot_uuid>` tells the app which bot signs requests).
    pub fn webapp_url(&self) -> Option<url::Url> {
        if !self.bot_info.trusted {
            return None;
        }
        let mut url = self.ctx.config.webapp_url.clone()?;
        url.query_pairs_mut()
            .clear()
            .append_pair("b", &self.bot_info.bot_uuid.to_string());
        Some(url)
    }

    async fn user_lang(&self, tg_id: i64) -> Lang {
        user::get_language(tg_id, &self.ctx.pool)
            .await
            .unwrap_or_default()
    }
}

/// Drops floods from one user. A dropped button press is still answered, so the
/// client's loading spinner never hangs.
async fn check_global_rate_limit(update: Update, state: Arc<AppState>, bot: MyBot) -> bool {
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
        if let UpdateKind::CallbackQuery(query) = &update.kind {
            let _ = bot.answer_callback_query(query.id.clone()).await;
        }
        return false;
    }
    state.rate_limit_cache.insert(tg_id, ()).await;
    true
}

/// Why a bot stopped.
#[derive(Debug, PartialEq, Eq)]
pub enum BotExit {
    /// Asked to stop (shutdown, bot removed or banned).
    Stopped,
    /// Telegram rejects the token: the bot was deleted or the token revoked.
    InvalidToken,
    /// Telegram was unreachable at start; worth retrying later.
    Unavailable,
}

fn is_invalid_token(e: &RequestError) -> bool {
    matches!(e, RequestError::Api(ApiError::InvalidToken))
}

/// Runs one bot until `stop` fires or Telegram rejects its token.
pub async fn start_bot(
    ctx: Arc<AppContext>,
    bot_info: TgBot,
    mut stop: watch::Receiver<bool>,
) -> BotExit {
    let bot = ctx.telegram_bot(&bot_info.bot_token).throttle(LIMITS);

    let me = match bot.get_me().await {
        Ok(me) => me,
        Err(e) if is_invalid_token(&e) => return BotExit::InvalidToken,
        Err(e) => {
            warn!("⚠️ Bot {} is unreachable: {}", bot_info.bot_name, e);
            return BotExit::Unavailable;
        }
    };

    // Links like t.me/<name>?start=ref_… need the real username, which can change.
    let mut bot_info = bot_info;
    if let Some(username) = me.user.username.as_deref()
        && username != bot_info.bot_name
    {
        info!("✏️ Bot {} is now @{}", bot_info.bot_name, username);
        if let Err(e) = db_bot::rename(bot_info.bot_uuid, username, &ctx.pool).await {
            warn!("rename bot_uuid={} err={:#}", bot_info.bot_uuid, e);
        }
        bot_info.bot_name = username.to_string();
    }

    if let Err(e) = commands::idle::set_commands(&bot).await {
        warn!("set_commands failed bot={}: {}", bot_info.bot_name, e);
    }

    let state = Arc::new(AppState::new(ctx, bot_info.clone()));
    let mut dispatcher = Dispatcher::builder(bot.clone(), schema())
        .dependencies(dptree::deps![InMemStorage::<State>::new(), state])
        // Updates nobody handles (e.g. the user blocked the bot) are expected, not warnings.
        .default_handler(|_| async {})
        .error_handler(Arc::new(|e: Error| async move {
            error!("❌ Handler failed: {:#}", e);
        }))
        .build();

    // Stops this dispatcher on shutdown, or when polling reports a revoked token.
    let token = dispatcher.shutdown_token();
    let revoked = Arc::new(Notify::new());
    let revoked_flag = Arc::new(AtomicBool::new(false));
    {
        let revoked = revoked.clone();
        tokio::spawn(async move {
            tokio::select! {
                _ = stop.wait_for(|stop| *stop) => {}
                _ = revoked.notified() => {}
            }
            if let Ok(done) = token.shutdown() {
                done.await;
            }
        });
    }

    let name = bot_info.bot_name.clone();
    let listener_errors = {
        let revoked = revoked.clone();
        let revoked_flag = revoked_flag.clone();
        move |e: RequestError| {
            let revoked = revoked.clone();
            let revoked_flag = revoked_flag.clone();
            let name = name.clone();
            async move {
                if is_invalid_token(&e) {
                    if !revoked_flag.swap(true, Ordering::SeqCst) {
                        error!(
                            "🛑 Telegram rejected the token of bot {}, stopping it",
                            name
                        );
                        revoked.notify_one();
                    }
                } else {
                    // Network blips are retried by the listener itself.
                    warn!("⚠️ Polling error bot={}: {}", name, e);
                }
            }
        }
    };

    info!("🤖 Bot {} is running", bot_info.bot_name);
    let listener = teloxide::update_listeners::polling_default(bot).await;
    dispatcher
        .dispatch_with_listener(listener, Arc::new(listener_errors))
        .await;
    info!("🔌 Bot {} stopped", bot_info.bot_name);

    if revoked_flag.load(Ordering::SeqCst) {
        BotExit::InvalidToken
    } else {
        BotExit::Stopped
    }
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
        // Commands work in any state and cancel a pending dialogue, so a user who
        // changed their mind is never stuck in "waiting for a voucher code".
        .branch(filter_command::<Command, _>().endpoint(route_command))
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

async fn route_command(
    bot: MyBot,
    msg: Message,
    cmd: Command,
    dialogue: MyDialogue,
    state: Arc<AppState>,
) -> HandlerResult {
    dialogue.update(State::Idle).await?;

    use commands::idle;
    match cmd {
        Command::Start => idle::handle_start(bot, msg, state).await,
        Command::Menu => idle::handle_menu(bot, msg, state).await,
        Command::Help => idle::handle_help(bot, msg, state).await,
        Command::Voucher => idle::handle_voucher(bot, msg, state, dialogue).await,
        Command::Admin => idle::handle_admin(bot, msg, state).await,
        Command::Createbot => idle::create_bot(bot, msg, state).await,
    }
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
    let Some(data) = query.data.clone() else {
        return Ok(());
    };

    let Ok(callback) = data.parse::<Callback>() else {
        warn!("unknown callback from tg_id={}: {:?}", query.from.id, data);
        bot.answer_callback_query(query.id).await?;
        return Ok(());
    };

    let query_id = query.id.clone();
    let lang = state.user_lang(query.from.id.0 as i64).await;
    let result = dispatch_callback(bot.clone(), query, dialogue, state, callback).await;

    // A failed handler must still answer the button, or the client spins forever.
    if let Err(e) = &result {
        error!("❌ Callback {:?} failed: {:#}", data, e);
        let _ = bot
            .answer_callback_query(query_id)
            .text(text::generic_error(lang))
            .show_alert(true)
            .await;
    }
    Ok(())
}

async fn dispatch_callback(
    bot: MyBot,
    query: CallbackQuery,
    dialogue: MyDialogue,
    state: Arc<AppState>,
    callback: Callback,
) -> HandlerResult {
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
        Referrals => menu::referrals(bot, query, state).await,
        WithdrawFunds => menu::withdraw(bot, query, state).await,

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

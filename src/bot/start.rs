use dptree::{case, prelude::*};
use teloxide::dispatching::Dispatcher;
use teloxide::{
    dispatching::UpdateHandler,
    filter_command,
    prelude::*,
    types::{CallbackQuery, Message},
    utils::command::BotCommands,
};
use tracing::info;

use crate::bot::handlers::{callbacks, commands};

#[derive(BotCommands, Clone)]
#[command(
    rename_rule = "lowercase",
    description = "These commands are supported:"
)]
enum Command {
    #[command(description = "Display help.")]
    Help,
    #[command(description = "Start interaction.")]
    Start,
    #[command(description = "Main bot menu.")]
    Menu,
}

#[derive(Clone, Debug)]
enum CallbackData {
    Menu,
    MenuRu,
    LearnMore,
    LearnMoreRu,
    AccountMenu,
    AccountMenuRu,
    TopUpBallance,
    TopUpBallanceRu,
    PayWithCrypto,
    PayWithCryptoRu,
    PayWithUsdt,
    PayWithUsdtRu,
    PayWithBtc,
    PayWithBtcRu,
    PayWithLtc,
    PayWithLtcRu,
    PayWithTon,
    PayWithTonRu,
    Help,
    HelpRu,
    BackToMenu,
    BackToMenuRu,
    LanguageRu,
    LanguageEn,
    Delete,
}

fn schema(bot: Bot) -> UpdateHandler<Box<dyn std::error::Error + Send + Sync>> {
    let command_handler = Update::filter_message().branch(
        filter_command::<Command, _>()
            .branch(
                case![Command::Start].endpoint(|msg: Message, bot: Bot| async move {
                    commands::handle_start(bot, msg).await
                }),
            )
            .branch(
                case![Command::Help].endpoint(|msg: Message, bot: Bot| async move {
                    commands::handle_help(bot, msg).await
                }),
            )
            .branch(
                case![Command::Menu].endpoint(|msg: Message, bot: Bot| async move {
                    commands::handle_menu(bot, msg).await
                }),
            ),
    );

    let callback_query_handler =
        Update::filter_callback_query().endpoint(|bot: Bot, query: CallbackQuery| async move {
            // info!("📥 Получен Update: {:?}", query);
            if let Some(data) = &query.data {
                info!("🔘 Callback data: {}", data);
                match data.as_str() {
                    "menu" => {
                        callbacks::callback_menu(bot, query).await?;
                    }
                    "menu_ru" => {
                        callbacks::callback_menu_ru(bot, query).await?;
                    }
                    "learn_more" => {
                        callbacks::callback_learn_more(bot, query).await?;
                    }
                    "learn_more_ru" => {
                        callbacks::callback_learn_more_ru(bot, query).await?;
                    }
                    "account_menu" => {
                        callbacks::callback_account_menu(bot, query).await?;
                    }
                    "account_menu_ru" => {
                        callbacks::callback_account_menu_ru(bot, query).await?;
                    }
                    "top_up_balance" => {
                        callbacks::callback_top_up_balance(bot, query).await?;
                    }
                    "top_up_balance_ru" => {
                        callbacks::callback_top_up_balance_ru(bot, query).await?;
                    }
                    "pay_with_crypto" => {
                        callbacks::callback_pay_with_crypto(bot, query).await?;
                    }
                    "pay_with_crypto_ru" => {
                        callbacks::callback_pay_with_crypto_ru(bot, query).await?;
                    }
                    "pay_with_usdt" => {
                        callbacks::callback_pay_with_usdt(bot, query).await?;
                    }
                    "pay_with_usdt_ru" => {
                        callbacks::callback_pay_with_usdt_ru(bot, query).await?;
                    }
                    "pay_with_btc" => {
                        callbacks::callback_pay_with_btc(bot, query).await?;
                    }
                    "pay_with_btc_ru" => {
                        callbacks::callback_pay_with_btc_ru(bot, query).await?;
                    }
                    "pay_with_ltc" => {
                        callbacks::callback_pay_with_ltc(bot, query).await?;
                    }
                    "pay_with_ltc_ru" => {
                        callbacks::callback_pay_with_ltc_ru(bot, query).await?;
                    }
                    "pay_with_ton" => {
                        callbacks::callback_pay_with_ton(bot, query).await?;
                    }
                    "pay_with_ton_ru" => {
                        callbacks::callback_pay_with_ton_ru(bot, query).await?;
                    }
                    "help" => {
                        callbacks::callback_help(bot, query).await?;
                    }
                    "help_ru" => {
                        callbacks::callback_help_ru(bot, query).await?;
                    }
                    "back_to_menu" => {
                        callbacks::callback_back_to_menu(bot, query).await?;
                    }
                    "back_to_menu_ru" => {
                        callbacks::callback_back_to_menu_ru(bot, query).await?;
                    }
                    "language_en" => {
                        callbacks::callback_language_en(bot, query).await?;
                    }
                    "language_ru" => {
                        callbacks::callback_language_ru(bot, query).await?;
                    }
                    _ => {
                        info!("⚠️ Неизвестный callback: {}", data);
                    }
                }
            } else {
                info!("⚠️ Callback data отсутствует");
            }
            Ok(())
        });

    dptree::entry()
        .branch(command_handler)
        .branch(callback_query_handler)
}

pub async fn start_bot(bot_token: String) {
    let bot = Bot::new(bot_token);
    info!("📦 Передаем бот в Dispatcher...");

    Dispatcher::builder(bot.clone(), schema(bot.clone()))
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

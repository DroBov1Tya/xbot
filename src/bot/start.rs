use dptree::case;
use teloxide::dispatching::Dispatcher;
use teloxide::{
    dispatching::{
        dialogue::{Dialogue, InMemStorage},
        UpdateHandler,
    },
    filter_command,
    prelude::*,
    types::{CallbackQuery, Message},
    utils::command::BotCommands,
};
use tracing::info;

use crate::api::bridge::is_admin;
use crate::bot::handlers::{callbacks, commands};

#[derive(Clone, Debug, Default)]
pub enum State {
    #[default] // ⬅️ Указывает, что Start — это значение по умолчанию
    Start,
    WaitingForVoucher,
}

pub type MyDialogue = Dialogue<State, InMemStorage<State>>;
pub type HandlerResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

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
    #[command(description = "Main bot menu.")]
    Voucher,
    #[command(description = "Admin bot menu.")]
    Admin,
}

#[derive(Clone, Debug)]
enum _CallbackData {
    Menu,
    ConfigMenu,
    CreateConfig,
    LearnMore,
    AccountMenu,
    TopUpBallance,
    PayWithCrypto,
    PayWithUsdt,
    PayWithBtc,
    PayWithLtc,
    PayWithTon,
    PayWithMonero,
    OneMonthSubscription,
    SixMonthSubscription,
    YearSubscription,
    MoneroSubscription,
    MoneroRefresh,
    CryptoPay,
    Help,
    BackToMenu,
    LanguageRu,
    LanguageEn,
    Delete,
    AdminVoucherMenu,
    AdminCreateVoucher,
}

fn schema(_bot: Bot) -> UpdateHandler<Box<dyn std::error::Error + Send + Sync>> {
    let command_handler = Update::filter_message()
        .enter_dialogue::<Message, InMemStorage<State>, State>()
        .branch(
            filter_command::<Command, _>()
                .branch(case![State::Start].branch(case![Command::Start].endpoint(
                    |msg: Message, bot: Bot| async move { commands::handle_start(bot, msg).await },
                )))
                .branch(case![State::Start].branch(case![Command::Help].endpoint(
                    |msg: Message, bot: Bot| async move { commands::handle_help(bot, msg).await },
                )))
                .branch(case![State::Start].branch(case![Command::Menu].endpoint(
                    |msg: Message, bot: Bot| async move { commands::handle_menu(bot, msg).await },
                )))
                .branch(case![State::Start].branch(case![Command::Voucher].endpoint(
                    |bot: Bot, dialogue: MyDialogue, msg: Message| async move {
                        commands::command_handler(bot, dialogue, msg).await
                    },
                )))
                .branch(case![State::Start].branch(case![Command::Admin].endpoint(
                    |msg: Message, bot: Bot| async move {
                        match is_admin(msg.chat.id.0 as i64).await {
                            Ok(true) => commands::handle_admin_menu(bot, msg).await,
                            Ok(false) => Ok(()),
                            _ => Ok(()),
                        }
                    },
                ))),
        )
        .branch(case![State::WaitingForVoucher].endpoint(commands::receive_voucher));

    let callback_query_handler =
        Update::filter_callback_query().endpoint(|bot: Bot, query: CallbackQuery| async move {
            if let Some(data) = &query.data {
                info!("🔘 Callback data: {}", data);
                let parts: Vec<&str> = data.split_whitespace().collect();

                match parts.len() {
                    1 => match data.as_str() {
                        "menu" => {
                            callbacks::callback_menu(bot, query).await?;
                        }
                        "config_menu" => {
                            callbacks::callback_config_menu(bot, query).await?;
                        }
                        "learn_more" => {
                            callbacks::callback_learn_more(bot, query).await?;
                        }
                        "account_menu" => {
                            callbacks::callback_account_menu(bot, query).await?;
                        }
                        "top_up_balance" => {
                            callbacks::callback_top_up_balance(bot, query).await?;
                        }
                        "pay_with_crypto" => {
                            callbacks::callback_pay_with_crypto(bot, query).await?;
                        }
                        "pay_with_monero" => {
                            callbacks::callback_pay_with_monero(bot, query).await?;
                        }
                        "pay_with_usdt" => {
                            callbacks::callback_pay_with_usdt(bot, query).await?;
                        }
                        "pay_with_btc" => {
                            callbacks::callback_pay_with_btc(bot, query).await?;
                        }
                        "pay_with_ltc" => {
                            callbacks::callback_pay_with_ltc(bot, query).await?;
                        }
                        "pay_with_ton" => {
                            callbacks::callback_pay_with_ton(bot, query).await?;
                        }
                        "help" => {
                            callbacks::callback_help(bot, query).await?;
                        }
                        "back_to_menu" => {
                            callbacks::callback_back_to_menu(bot, query).await?;
                        }
                        "language_en" => {
                            callbacks::callback_language_en(bot, query).await?;
                        }
                        "language_ru" => {
                            callbacks::callback_language_ru(bot, query).await?;
                        }
                        "delete" => {
                            callbacks::callback_delete(bot, query).await?;
                        }
                        "admin_voucher_menu" => {
                            callbacks::callback_admin_voucher_menu(bot, query).await?;
                        }
                        _ => {
                            info!("⚠️ Неизвестный callback: {}", data);
                        }
                    },
                    2 => {
                        let callback = parts[0];
                        let other = parts[1].to_string();

                        match callback {
                            "create_config" => {
                                callbacks::create_config(bot, query, other).await?;
                            }
                            "admin_create_voucher" => {
                                callbacks::callback_admin_create_voucher(bot, query, other).await?;
                            }
                            _ => {
                                info!("Неизвестный callback: {}", callback);
                            }
                        }
                    }
                    3.. => {
                        let callback = parts[0];
                        let other = parts[1].to_string();
                        let other_two = parts[2].to_string();

                        match callback {
                            "one_month_subscription" => {
                                callbacks::create_invoice_one(bot, query, other, other_two).await?;
                            }
                            "six_month_subscription" => {
                                callbacks::create_invoice_six(bot, query, other, other_two).await?;
                            }
                            "year_subscription" => {
                                callbacks::create_invoice_year(bot, query, other, other_two)
                                    .await?;
                            }
                            "monero_subscription" => {
                                callbacks::create_invoice_monero(bot, query, other, other_two)
                                    .await?;
                            }
                            "monero_refresh" => {
                                callbacks::monero_refresh(bot, query, other, other_two).await?;
                            }
                            _ => {
                                info!("Неизвестный callback: {}", callback);
                            }
                        }
                    }
                    0 => {
                        info!("Ошибка: пустой callback data");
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
    if let Err(e) = commands::set_bot_commands(&bot).await {
        eprintln!("Failed to set bot commands: {:?}", e);
    }
    info!("📦 Передаем бот в Dispatcher...");

    Dispatcher::builder(bot.clone(), schema(bot.clone()))
        .dependencies(dptree::deps![InMemStorage::<State>::new()])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

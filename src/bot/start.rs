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
    ConfigMenu,
    ConfigMenuRu,
    CreateConfig,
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
    UsdtOneMonthSubscription,
    UsdtOneMonthSubscriptionRu,
    UsdtSixMonthSubscription,
    UsdtSixMonthSubscriptionRu,
    UsdtYearSubscription,
    UsdtYearSubscriptionRu,
    BtcOneMonthSubscriptionRu,
    BtcSixMonthSubscription,
    BtcSixMonthSubscriptionRu,
    BtcYearSubscription,
    BtcYearSubscriptionRu,
    LtcOneMonthSubscription,
    LtcOneMonthSubscriptionRu,
    LtcSixMonthSubscription,
    LtcSixMonthSubscriptionRu,
    LtcYearSubscription,
    LtcYearSubscriptionRu,
    TonOneMonthSubscription,
    TonOneMonthSubscriptionRu,
    TonSixMonthSubscription,
    TonSixMonthSubscriptionRu,
    TonYearSubscription,
    TonYearSubscriptionRu,
    CryptoPayEn,
    CryptoPayRu,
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
            if let Some(data) = &query.data {
                info!("🔘 Callback data: {}", data);
                let parts: Vec<&str> = data.split_whitespace().collect();

                match parts.len() {
                    1 => match data.as_str() {
                        "menu" => {
                            callbacks::callback_menu(bot, query).await?;
                        }
                        "menu_ru" => {
                            callbacks::callback_menu_ru(bot, query).await?;
                        }
                        "config_menu" => {
                            callbacks::callback_config_menu(bot, query).await?;
                        }
                        "config_menu_ru" => {
                            callbacks::callback_config_menu_ru(bot, query).await?;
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
                        "delete" => {
                            callbacks::callback_delete(bot, query).await?;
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
                            "usdt_one_month_subscription" => {
                                callbacks::create_invoice_usdt_one(bot, query, other).await?;
                            }
                            "usdt_six_month_subscription" => {
                                callbacks::create_invoice_usdt_six(bot, query, other).await?;
                            }
                            "usdt_year_subscription" => {
                                callbacks::create_invoice_usdt_year(bot, query, other).await?;
                            }
                            "usdt_one_month_subscription_ru" => {
                                callbacks::create_invoice_usdt_one_ru(bot, query, other).await?;
                            }
                            "usdt_six_month_subscription_ru" => {
                                callbacks::create_invoice_usdt_six_ru(bot, query, other).await?;
                            }
                            "usdt_year_subscription_ru" => {
                                callbacks::create_invoice_usdt_year_ru(bot, query, other).await?;
                            }
                            "btc_six_month_subscription" => {
                                callbacks::create_invoice_btc_six(bot, query, other).await?;
                            }
                            "btc_year_subscription" => {
                                callbacks::create_invoice_btc_year(bot, query, other).await?;
                            }
                            "btc_six_month_subscription_ru" => {
                                callbacks::create_invoice_btc_six_ru(bot, query, other).await?;
                            }
                            "btc_year_subscription_ru" => {
                                callbacks::create_invoice_btc_year_ru(bot, query, other).await?;
                            }
                            "ltc_one_month_subscription" => {
                                callbacks::create_invoice_ltc_one(bot, query, other).await?;
                            }
                            "ltc_six_month_subscription" => {
                                callbacks::create_invoice_ltc_six(bot, query, other).await?;
                            }
                            "ltc_year_subscription" => {
                                callbacks::create_invoice_ltc_year(bot, query, other).await?;
                            }
                            "ltc_one_month_subscription_ru" => {
                                callbacks::create_invoice_ltc_one_ru(bot, query, other).await?;
                            }
                            "ltc_six_month_subscription_ru" => {
                                callbacks::create_invoice_ltc_six_ru(bot, query, other).await?;
                            }
                            "ltc_year_subscription_ru" => {
                                callbacks::create_invoice_ltc_year_ru(bot, query, other).await?;
                            }
                            "ton_one_month_subscription" => {
                                callbacks::create_invoice_ton_one(bot, query, other).await?;
                            }
                            "ton_six_month_subscription" => {
                                callbacks::create_invoice_ton_six(bot, query, other).await?;
                            }
                            "ton_year_subscription" => {
                                callbacks::create_invoice_ton_year(bot, query, other).await?;
                            }
                            "ton_one_month_subscription_ru" => {
                                callbacks::create_invoice_ton_one_ru(bot, query, other).await?;
                            }
                            "ton_six_month_subscription_ru" => {
                                callbacks::create_invoice_ton_six_ru(bot, query, other).await?;
                            }
                            "ton_year_subscription_ru" => {
                                callbacks::create_invoice_ton_year_ru(bot, query, other).await?;
                            }
                            _ => {
                                info!("Неизвестный callback: {}", callback);
                            }
                        }
                    }
                    3.. => {
                        info!("Ошибка: слишком много параметров в callback data");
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
    info!("📦 Передаем бот в Dispatcher...");

    Dispatcher::builder(bot.clone(), schema(bot.clone()))
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;
}

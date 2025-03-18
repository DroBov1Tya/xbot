use teloxide::{dispatching::UpdateHandler, filter_command, prelude::*, types::{CallbackQuery, Message}, utils::command::BotCommands};
use teloxide::dispatching::{Dispatcher};
use dptree::{case, prelude::*};
use tracing::{info};

use crate::bot::handlers::{commands, callbacks};

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "These commands are supported:")]
enum Command {
    #[command(description = "Display help.")]
    Help,
    #[command(description = "Start interaction.")]
    Start,
}

#[derive(Clone, Debug)]
enum CallbackData {
    ButtonPressed,
}

fn schema(bot: Bot) -> UpdateHandler<Box<dyn std::error::Error + Send + Sync>> {
    let command_handler = Update::filter_message().branch(
        filter_command::<Command, _>()
            .branch(case![Command::Start].endpoint(|msg: Message, bot: Bot| async move {
                commands::handle_start(bot, msg).await
            }))
            .branch(case![Command::Help].endpoint(|msg: Message, bot: Bot| async move {
                commands::handle_help(bot, msg).await
            })),
    );

    let callback_query_handler = Update::filter_callback_query().endpoint(
        |bot: Bot, query: CallbackQuery| async move {
            // info!("📥 Получен Update: {:?}", query);
            if let Some(data) = &query.data {
                info!("🔘 Callback data: {}", data);
                match data.as_str() {
                    "button_pressed" => {
                        callbacks::handle_callback_query(bot, query).await?;
                    }
                    _ => {
                        info!("⚠️ Неизвестный callback: {}", data);
                    }
                }
            } else {
                info!("⚠️ Callback data отсутствует");
            }
            Ok(())
        },
    );
    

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

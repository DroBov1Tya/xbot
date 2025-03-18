use teloxide::{prelude::*, types::InlineKeyboardMarkup};
use teloxide::types::ParseMode;
use tracing::{info};

use crate::bot::handlers::buttons;
use crate::bot::dependenties::text;

pub async fn handle_start(bot: Bot, message: Message) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // info!("📩 Команда /start получена");

    bot.send_message(message.chat.id, text::MENU_RU)
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::menu(message.chat.id.0 as i64))
        .await?;

    Ok(())
}

pub async fn handle_help(bot: Bot, message: Message) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    bot.send_message(message.chat.id, "Доступные команды:\n/start - Начать\n/help - Помощь").await?;
    Ok(())
}


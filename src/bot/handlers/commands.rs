use base64::{engine::general_purpose, Engine};
use teloxide::types::{InputFile, ParseMode};
use teloxide::{prelude::*, types::InlineKeyboardMarkup};
use tracing::info;

use crate::api::bridge;
use crate::bot::dependenties::text;
use crate::bot::handlers::buttons;

pub async fn handle_start(
    bot: Bot,
    message: Message,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let tgid = message.chat.id.0 as i64;

    let checking: bool = bridge::get_user_info(tgid)
        .await
        .unwrap();

    info!("{}", checking);

    if !checking {
        let _ = bridge::create_user(tgid).await;
    }

    let image_bytes = general_purpose::STANDARD.decode(text::KOLIBRI_LOGO)?;
    let photo = InputFile::memory(image_bytes);

    bot.send_photo(message.chat.id, photo)
        .caption("For the best expirience, please select your preferred language for the bot. 🏆") // Текст к фото
        .parse_mode(ParseMode::Html) // Формат текста
        .reply_markup(buttons::choose_language(tgid)) // Клавиатура
        .await?;

    Ok(())
}

pub async fn handle_help(
    bot: Bot,
    message: Message,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let chat_id = message.chat.id;
    bot.send_message(chat_id, text::HELP_CMD_EN)
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::help(chat_id.0 as i64))
        .await?;
    Ok(())
}

pub async fn handle_menu(
    bot: Bot,
    message: Message,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let chat_id = message.chat.id;
    let image_bytes = general_purpose::STANDARD.decode(text::KOLIBRI_LOGO)?;
    let photo = InputFile::memory(image_bytes);

    bot.send_photo(chat_id, photo)
        .caption(text::MENU_EN)
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::menu(chat_id.0 as i64))
        .await?;
    Ok(())
}

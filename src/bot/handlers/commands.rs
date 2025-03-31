use std::error::Error;
use std::sync::Arc;

use base64::{engine::general_purpose, Engine};
use teloxide::{prelude::*, dispatching::dialogue::InMemStorage};
use teloxide::types::{BotCommand, BotCommandScope, InputFile, ParseMode, UpdateKind};
use tokio::sync::Mutex;
use tracing::{error, info};

use crate::api::bridge;
use crate::bot::dependenties::text;
use crate::bot::handlers::buttons;

#[derive(Debug, Clone)]
pub enum State {
    WaitingForVoucher,
    VoucherReceived,
}

#[derive(Debug, Clone)]
pub struct VoucherState {
    pub voucher: Option<String>,
    pub state: State,
}

impl VoucherState {
    pub fn new() -> Self {
        VoucherState {
            voucher: None,
            state: State::WaitingForVoucher,
        }
    }

    pub fn set_voucher(&mut self, voucher: String) {
        self.voucher = Some(voucher);
        self.state = State::VoucherReceived;
    }
}

type DialogueStorage = InMemStorage<VoucherState>;



pub async fn handle_start(
    bot: Bot,
    message: Message,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let tgid = message.chat.id.0 as i64;

    let checking: bool = bridge::get_user_info(tgid).await.unwrap();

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
    let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

    if !checking {
        let _ = bridge::create_user(chat_id.0 as i64).await;
    }

    let language = match bridge::get_user_language(chat_id.0 as i64).await {
        Ok(lang) => lang,
        Err(err) => {
            error!("❌ Ошибка при получении языка пользователя: {:?}", err);
            return Ok(());
        }
    };

    match language.as_str() {
        "en" => {
            bot.send_message(chat_id, text::HELP_CMD_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::help(chat_id.0 as i64))
            .await?;
        }
        "ru" => {
            bot.send_message(chat_id, text::HELP_CMD_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::help_ru(chat_id.0 as i64))
            .await?;
        },
        _ => {}
    }
    Ok(())
}

pub async fn handle_menu(
    bot: Bot,
    message: Message,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let chat_id = message.chat.id;
    let image_bytes = general_purpose::STANDARD.decode(text::KOLIBRI_LOGO)?;
    let photo = InputFile::memory(image_bytes);
    let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

    if !checking {
        let _ = bridge::create_user(chat_id.0 as i64).await;
    }
    
    let language = match bridge::get_user_language(chat_id.0 as i64).await {
        Ok(lang) => lang,
        Err(err) => {
            error!("❌ Ошибка при получении языка пользователя: {:?}", err);
            return Ok(());
        }
    };

    match language.as_str() {
        "en" => {
            bot.send_photo(chat_id, photo)
                .caption(text::MENU_EN)
                .parse_mode(ParseMode::Html)
                .reply_markup(buttons::menu(chat_id.0 as i64))
                .await?;
        },
        "ru" => {
            bot.send_photo(chat_id, photo)
                .caption(text::MENU_RU)
                .parse_mode(ParseMode::Html)
                .reply_markup(buttons::menu_ru(chat_id.0 as i64))
                .await?;
        },
        _ => {}
    }
    Ok(())
}

pub async fn set_bot_commands(bot: &Bot) -> anyhow::Result<()> {
    let commands = vec![
        BotCommand::new("start", "Start interacting with the bot"),
        BotCommand::new("menu", "Display the menu"),
        // BotCommand::new("voucher", "Activate a voucher"),
        BotCommand::new("help", "Get help on using the bot"),
    ];

    bot.set_my_commands(commands)
        .scope(BotCommandScope::Default)
        .await?;

    Ok(())
}

pub async fn handle_voucher_command(bot: Bot, msg: Message) -> Result<(), Box<dyn Error + Send + Sync>> {
    bot.send_message(msg.chat.id, "Введите ваш ваучер:").await?;
    Ok(())
}

pub async fn receive_voucher(bot: Bot, msg: Message, text: &str) -> Result<(), Box<dyn Error + Send + Sync>> {
    if let Some(voucher) = msg.text() {
        bot.send_message(msg.chat.id, format!("Ваш ваучер: {}", voucher)).await?;
    } else {
        bot.send_message(msg.chat.id, "Пожалуйста, отправьте ваучер в виде текста.").await?;
    }
    Ok(())
}
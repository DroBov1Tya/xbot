use base64::{engine::general_purpose, Engine};
use chrono::{DateTime, Utc};
use teloxide::prelude::*;
use teloxide::types::{BotCommand, BotCommandScope, InputFile, ParseMode};
use tracing::error;

use crate::api::bridge;
use crate::bot::dependenties::text;
use crate::bot::handlers::buttons;
use crate::bot::start::{self, HandlerResult, MyDialogue, State};

pub async fn handle_start(
    bot: Bot,
    message: Message,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let tgid = message.chat.id.0 as i64;

    let checking: bool = bridge::get_user_info(tgid).await.unwrap();

    if !checking {
        let _ = bridge::create_user(tgid).await;
        bot.send_message(message.chat.id, text::FIRST_DAY_SUB)
            .parse_mode(ParseMode::Html)
            .await?;
    }

    let image_bytes = general_purpose::STANDARD.decode(text::KOLIBRI_LOGO)?;
    let photo = InputFile::memory(image_bytes);

    bot.send_photo(message.chat.id, photo)
        .caption(text::LANGUAGE)
        .parse_mode(ParseMode::Html)
        .reply_markup(buttons::choose_language(tgid))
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
        }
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
        }
        "ru" => {
            bot.send_photo(chat_id, photo)
                .caption(text::MENU_RU)
                .parse_mode(ParseMode::Html)
                .reply_markup(buttons::menu_ru(chat_id.0 as i64))
                .await?;
        }
        _ => {}
    }
    Ok(())
}

pub async fn handle_admin_menu(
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
                .caption(text::ADMIN_CREATE_VOUCHER)
                .parse_mode(ParseMode::Html)
                .reply_markup(buttons::admin(chat_id.0 as i64))
                .await?;
        }
        "ru" => {
            bot.send_photo(chat_id, photo)
                .caption(text::ADMIN_CREATE_VOUCHER)
                .parse_mode(ParseMode::Html)
                .reply_markup(buttons::admin(chat_id.0 as i64))
                .await?;
        }
        _ => {}
    }
    Ok(())
}

pub async fn set_bot_commands(bot: &Bot) -> anyhow::Result<()> {
    let commands = vec![
        BotCommand::new("start", "Start interacting with the bot"),
        BotCommand::new("menu", "Display the menu"),
        BotCommand::new("voucher", "Activate a voucher"),
        BotCommand::new("help", "Get help on using the bot"),
    ];

    bot.set_my_commands(commands)
        .scope(BotCommandScope::Default)
        .await?;

    Ok(())
}

pub async fn command_handler(bot: Bot, dialogue: MyDialogue, msg: Message) -> HandlerResult {
    let chat_id = msg.chat.id.0 as i64;
    let checking: bool = bridge::get_user_info(chat_id).await.unwrap();
    if !checking {
        let _ = bridge::create_user(chat_id).await;
    }
    let language = match bridge::get_user_language(chat_id).await {
        Ok(lang) => lang,
        Err(err) => {
            error!("❌ Ошибка при получении языка пользователя: {:?}", err);
            return Ok(());
        }
    };

    match language.as_str() {
        "en" => {
            bot.send_message(msg.chat.id, "<b>Enter voucher code to continue: 🚀</b>")
                .parse_mode(ParseMode::Html)
                .await?;
        }
        "ru" => {
            bot.send_message(msg.chat.id, "<b>Введите ваучер для продолжения: 🚀</b>")
                .parse_mode(ParseMode::Html)
                .await?;
        }
        _ => {}
    }

    dialogue.update(State::WaitingForVoucher).await?;
    Ok(())
}

pub async fn receive_voucher(
    bot: Bot,
    dialogue: start::MyDialogue,
    message: Message,
) -> start::HandlerResult {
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
    let image_bytes = general_purpose::STANDARD.decode(text::KOLIBRI_LOGO)?;
    let photo = InputFile::memory(image_bytes);

    match language.as_str() {
        "en" => {
            if let Some(text) = message.text() {
                match bridge::check_voucher_status(text.to_string()).await {
                    Ok(Some(false)) => {
                        let _ =
                            bridge::activate_voucher(message.chat.id.0 as i64, text.to_string())
                                .await;
                        let subscription_time =
                            match bridge::get_user_subscription_info(chat_id.0 as i64).await {
                                Ok(info) => info,
                                Err(err) => {
                                    error!(
                                        "❌ Ошибка при получении информации о подписке: {:?}",
                                        err
                                    );
                                    return Ok(());
                                }
                            };
                        let datetime: DateTime<Utc> =
                            DateTime::from_timestamp(subscription_time, 0)
                                .expect("Invalid timestamp");

                        let formatted_date = datetime.format("%d.%m.%Y").to_string();

                        bot.send_message(
                            message.chat.id,
                            text::activate_voucher_en(formatted_date),
                        )
                        .await?;
                        bot.send_photo(chat_id, photo)
                            .caption(text::HELP_CMD_EN)
                            .parse_mode(ParseMode::Html)
                            .reply_markup(buttons::help(chat_id.0 as i64))
                            .await?;
                    }
                    Ok(Some(true)) => {
                        bot.send_message(message.chat.id, text::EXPIRED_VOUCHER)
                            .await?;
                    }
                    Ok(None) => {
                        bot.send_message(message.chat.id, text::INVALID_VOUCHER)
                            .await?;
                    }
                    _ => {}
                }
            } else {
                bot.send_message(message.chat.id, text::INVALID_VOUCHER)
                    .await?;
            }
        }
        "ru" => {
            if let Some(text) = message.text() {
                match bridge::check_voucher_status(text.to_string()).await {
                    Ok(Some(false)) => {
                        let _ =
                            bridge::activate_voucher(message.chat.id.0 as i64, text.to_string())
                                .await;
                        let subscription_time =
                            match bridge::get_user_subscription_info(chat_id.0 as i64).await {
                                Ok(info) => info,
                                Err(err) => {
                                    error!(
                                        "❌ Ошибка при получении информации о подписке: {:?}",
                                        err
                                    );
                                    return Ok(());
                                }
                            };
                        let datetime: DateTime<Utc> =
                            DateTime::from_timestamp(subscription_time, 0)
                                .expect("Invalid timestamp");

                        let formatted_date = datetime.format("%d.%m.%Y").to_string();

                        bot.send_message(
                            message.chat.id,
                            text::activate_voucher_ru(formatted_date),
                        )
                        .await?;
                        bot.send_photo(chat_id, photo)
                            .caption(text::HELP_CMD_RU)
                            .parse_mode(ParseMode::Html)
                            .reply_markup(buttons::help_ru(chat_id.0 as i64))
                            .await?;
                    }
                    Ok(Some(true)) => {
                        bot.send_message(message.chat.id, text::EXPIRED_VOUCHER_RU)
                            .await?;
                    }
                    Ok(None) => {
                        bot.send_message(message.chat.id, text::INVALID_VOUCHER_RU)
                            .await?;
                    }
                    _ => {}
                }
            } else {
                bot.send_message(message.chat.id, text::INVALID_VOUCHER_RU)
                    .await?;
            }
        }
        _ => {}
    }

    dialogue.update(start::State::Start).await?;
    Ok(())
}

use base64::{engine::general_purpose, Engine};
use chrono::{DateTime, Utc};
use std::time::{SystemTime, UNIX_EPOCH};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InputFile, ParseMode},
};
use tracing::error;
use anyhow::{Result, Error};
use std::sync::Arc;

use crate::app::bot::dependencies::text;
use crate::app::bot::handlers::buttons::menu;
use crate::app::service::user;
use crate::app::bot::runner::AppState;


pub async fn open(
    bot: Bot,
    query: CallbackQuery,
    pool: Arc<AppState>,
) -> Result<(), Error> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = user::get_user_info(chat_id.0).await.unwrap();

        if !checking {
            let _ = user::create_user(chat_id.0).await;
        }

        let language = match user::get_user_language(chat_id.0).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };
        let image_bytes = general_purpose::STANDARD.decode(text::XENORAT_LOGO)?;
        let photo = InputFile::memory(image_bytes);

        match language.as_str() {
            "en" => {
                bot.send_photo(chat_id, photo)
                    .caption(text::MENU_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(menu::menu(chat_id.0))
                    .await?;
            }
            "ru" => {
                bot.send_photo(chat_id, photo)
                    .caption(text::MENU_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(menu::menu_ru(chat_id.0))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn learn_more(
    bot: Bot,
    query: CallbackQuery,
    pool: Arc<AppState>,
) -> Result<(), Error> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = user::get_user_info(chat_id.0).await.unwrap();

        if !checking {
            let _ = user::create_user(chat_id.0).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match user::get_user_language(chat_id.0).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::LEARN_MORE_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(menu::back(chat_id.0))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::LEARN_MORE_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(menu::back_ru(chat_id.0))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn help(
    bot: Bot,
    query: CallbackQuery,
    pool: Arc<AppState>,
) -> Result<(), Error> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = user::get_user_info(chat_id.0).await.unwrap();

        if !checking {
            let _ = user::create_user(chat_id.0).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match user::get_user_language(chat_id.0).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::HELP_CMD_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(menu::help(chat_id.0))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::HELP_CMD_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(menu::help_ru(chat_id.0))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn account(
    bot: Bot,
    query: CallbackQuery,
    pool: Arc<AppState>,
) -> Result<(), Error> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = user::get_user_info(chat_id.0).await.unwrap();

        if !checking {
            let _ = user::create_user(chat_id.0).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match user::get_user_language(chat_id.0).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };
        let subscription_time = match user::get_user_subscription_info(chat_id.0).await {
            Ok(info) => info,
            Err(err) => {
                error!("❌ Ошибка при получении информации о подписке: {:?}", err);
                return Ok(());
            }
        };
        let datetime: DateTime<Utc> =
            DateTime::from_timestamp(subscription_time, 0).expect("Invalid timestamp");

        let formatted_date = datetime.format("%d.%m.%Y").to_string();
        let current_time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

        match language.as_str() {
            "en" => {
                if subscription_time > 0 || subscription_time < current_time as i64 {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::account_menu(formatted_date))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(menu::account_menu(chat_id.0))
                        .await?;
                } else {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::account_menu("No subscription".to_string()))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(menu::account_menu(chat_id.0))
                        .await?;
                }
            }
            "ru" => {
                if subscription_time > 0 || subscription_time > current_time as i64 {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::account_menu_ru(formatted_date))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(menu::account_menu_ru(chat_id.0))
                        .await?;
                } else {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::account_menu_ru("Подписка не активна".to_string()))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(menu::account_menu_ru(chat_id.0))
                        .await?;
                }
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn set_language(
    bot: Bot,
    query: CallbackQuery,
    pool: Arc<AppState>,
    lang: &str,
) -> Result<(), Error> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = user::get_user_info(chat_id.0).await.unwrap();

        if !checking {
            let _ = user::create_user(chat_id.0).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let tgid = chat_id.0;
        let _ = user::choose_language(tgid, lang.to_string()).await;

        if lang == "ru" {
        bot.edit_message_caption(chat_id, message_id)
            .caption(text::MENU_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(menu::menu_ru(chat_id.0))
            .await?;
        } else {
            bot.edit_message_caption(chat_id, message_id)
                .caption(text::MENU_EN)
                .parse_mode(ParseMode::Html)
                .reply_markup(menu::menu(chat_id.0))
                .await?;
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn back(
    bot: Bot,
    query: CallbackQuery,
    pool: Arc<AppState>,
) -> Result<(), Error> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = user::get_user_info(chat_id.0).await.unwrap();

        if !checking {
            let _ = user::create_user(chat_id.0).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };

        let language = match user::get_user_language(chat_id.0).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::MENU_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(menu::menu(chat_id.0))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::MENU_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(menu::menu_ru(chat_id.0))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}


pub async fn delete(
    bot: Bot,
    query: CallbackQuery,
    pool: Arc<AppState>,
) -> Result<(), Error> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = user::get_user_info(chat_id.0).await.unwrap();

        if !checking {
            let _ = user::create_user(chat_id.0).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };

        bot.delete_message(chat_id, message_id).await?;
    }

    Ok(())
}

fn format_seconds_to_hms(seconds: i64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    format!("{:02}:{:02}:{:02}", hours, minutes, secs)
}
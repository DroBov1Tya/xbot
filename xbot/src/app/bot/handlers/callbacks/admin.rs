use teloxide::{
    prelude::*,
    types::{CallbackQuery, ParseMode},
};
use tracing::error;
use anyhow::{Result, Error};
use std::sync::Arc;

use crate::{app::bot::handlers::buttons::admin::admin, constants};
use crate::app::bot::runner::AppState;
use crate::app::bot::dependencies::text;
use crate::app::bot::handlers::buttons::admin;
use crate::app::service::{user, voucher};

pub async fn callback_admin_voucher_menu(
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
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let checking: bool = user::get_user_info(chat_id.0).await.unwrap();

        if !checking {
            let _ = user::create_user(chat_id.0).await;
        }

        let is_admin = user::is_admin(chat_id.0).await;

        match is_admin {
            Ok(true) => {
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
                            .caption(text::ADMIN_CREATE_VOUCHER)
                            .parse_mode(ParseMode::Html)
                            .reply_markup(admin::admin_create_voucher(chat_id.0))
                            .await?;
                    }
                    "ru" => {
                        bot.edit_message_caption(chat_id, message_id)
                            .caption(text::ADMIN_CREATE_VOUCHER)
                            .parse_mode(ParseMode::Html)
                            .reply_markup(admin::admin_create_voucher(chat_id.0))
                            .await?;
                    }
                    _ => {}
                }
            }
            Ok(false) => {}
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_admin_create_voucher(
    bot: Bot,
    query: CallbackQuery,
    pool: Arc<AppState>,
    duration: String,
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

        let is_admin = user::is_admin(chat_id.0).await;

        match is_admin {
            Ok(true) => {
                let language = match user::get_user_language(chat_id.0).await {
                    Ok(lang) => lang,
                    Err(err) => {
                        error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                        return Ok(());
                    }
                };

                let time = match duration.as_str() {
                    "oneday" => "1 Day",
                    "week" => "1 Week",
                    "month" => "1 Month",
                    "six" => "6 Months",
                    "year" => "1 Year",
                    _ => {
                        return Err(anyhow::anyhow!("❌ Invalid duration passed"));
                    }
                }
                .to_string();

                let voucher_code = voucher::create_voucher(duration.clone()).await.unwrap();

                match language.as_str() {
                    "en" => {
                        bot.send_message(chat_id, text::voucher_text(time, voucher_code))
                            .parse_mode(ParseMode::Html)
                            .await?;
                    }
                    "ru" => {
                        bot.send_message(chat_id, text::voucher_text(time, voucher_code))
                            .parse_mode(ParseMode::Html)
                            .await?;
                    }
                    _ => {}
                }
            }
            Ok(false) => {}
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}
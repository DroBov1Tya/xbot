use base64::{engine::general_purpose, Engine};
use chrono::{DateTime, Utc};
use std::time::{SystemTime, UNIX_EPOCH};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InputFile, ParseMode},
};
use tracing::error;

use crate::bot::handlers::buttons;
use crate::config;
use crate::{api::bridge, bot::dependenties::text};

pub async fn callback_menu(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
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

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_config_menu(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let servers = match bridge::grep_servers().await {
            Ok(result) => result,
            Err(e) => {
                error!(
                    "❌ Ошибка при получении серверов в callback config_menu: {}",
                    e
                );
                return Ok(());
            }
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::CONFIG_MENU_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::config_menu(chat_id.0 as i64, servers))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::CONFIG_MENU_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::config_menu_ru(chat_id.0 as i64, servers))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_learn_more(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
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
                    .reply_markup(buttons::back(chat_id.0 as i64))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::LEARN_MORE_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::back_ru(chat_id.0 as i64))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_help(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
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
                    .reply_markup(buttons::help(chat_id.0 as i64))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::HELP_CMD_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::help_ru(chat_id.0 as i64))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_account_menu(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };
        let subscription_time = match bridge::get_user_subscription_info(chat_id.0 as i64).await {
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
                        .reply_markup(buttons::account_menu(chat_id.0 as i64))
                        .await?;
                } else {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::account_menu("No subscription".to_string()))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(buttons::account_menu(chat_id.0 as i64))
                        .await?;
                }
            }
            "ru" => {
                if subscription_time > 0 || subscription_time > current_time as i64 {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::account_menu_ru(formatted_date))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(buttons::account_menu_ru(chat_id.0 as i64))
                        .await?;
                } else {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::account_menu_ru("Подписка не активна".to_string()))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(buttons::account_menu_ru(chat_id.0 as i64))
                        .await?;
                }
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_top_up_balance(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::TOP_UP_BALANCE_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::top_up_balance(chat_id.0 as i64))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::TOP_UP_BALANCE_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::top_up_balance_ru(chat_id.0 as i64))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_crypto(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::PAY_WITH_CRYPTO_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_crypto(chat_id.0 as i64))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::PAY_WITH_CRYPTO_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_crypto_ru(chat_id.0 as i64))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_monero(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };

        let result = bridge::process_subscription_prices("monero").await;

        let one_month_price = match result.get("one_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: one_month_crypto not found in result");
                return Ok(());
            }
        };

        let six_month_price = match result.get("six_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: six_month_crypto not found in result");
                return Ok(());
            }
        };

        let twelve_month_price = match result.get("twelve_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: twelve_month_crypto not found in result");
                return Ok(());
            }
        };

        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::monero_sub(
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_monero(
                        chat_id.0 as i64,
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::monero_sub_ru(
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_monero_ru(
                        chat_id.0 as i64,
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_usdt(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };

        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::usdt_sub_en(
                        config::ONE_MONTH_PRICE,
                        config::SIX_MONTH_PRICE,
                        config::YEAR_PRICE,
                    ))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_usdt(
                        chat_id.0 as i64,
                        config::ONE_MONTH_PRICE,
                        config::SIX_MONTH_PRICE,
                        config::YEAR_PRICE,
                    ))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::usdt_sub_ru(
                        config::ONE_MONTH_PRICE,
                        config::SIX_MONTH_PRICE,
                        config::YEAR_PRICE,
                    ))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_usdt_ru(
                        chat_id.0 as i64,
                        config::ONE_MONTH_PRICE,
                        config::SIX_MONTH_PRICE,
                        config::YEAR_PRICE,
                    ))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_btc(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        let result = bridge::process_subscription_prices("bitcoin").await;

        let six_month_price = match result.get("six_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: six_month_crypto not found in result");
                return Ok(());
            }
        };

        let twelve_month_price = match result.get("twelve_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: twelve_month_crypto not found in result");
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::btc_sub_en(six_month_price, twelve_month_price))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_btc(
                        chat_id.0 as i64,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::btc_sub_ru(six_month_price, twelve_month_price))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_btc_ru(
                        chat_id.0 as i64,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_ltc(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        let result = bridge::process_subscription_prices("litecoin").await;

        let one_month_price = match result.get("one_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: one_month_crypto not found in result");
                return Ok(());
            }
        };

        let six_month_price = match result.get("six_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: six_month_crypto not found in result");
                return Ok(());
            }
        };

        let twelve_month_price = match result.get("twelve_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: twelve_month_crypto not found in result");
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::ltc_sub_en(
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_ltc(
                        chat_id.0 as i64,
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::ltc_sub_ru(
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_ltc_ru(
                        chat_id.0 as i64,
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_ton(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        let result = bridge::process_subscription_prices("the-open-network").await;

        let one_month_price = match result.get("one_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: one_month_crypto not found in result");
                return Ok(());
            }
        };

        let six_month_price = match result.get("six_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: six_month_crypto not found in result");
                return Ok(());
            }
        };

        let twelve_month_price = match result.get("twelve_month_crypto") {
            Some(price) => *price,
            None => {
                eprintln!("Error: twelve_month_crypto not found in result");
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::ton_sub_en(
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_ton(
                        chat_id.0 as i64,
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::ton_sub_ru(
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::pay_with_ton_ru(
                        chat_id.0 as i64,
                        one_month_price,
                        six_month_price,
                        twelve_month_price,
                    ))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_monero(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
    subscription_time: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let chat_id = if let Some(msg) = query.message.clone() {
        msg.chat().id
    } else {
        return Ok(());
    };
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

    let (subaddress, subaddress_index, qr_data) =
        bridge::create_monero_order(chat_id.0 as i64, amount.parse()?, subscription_time)
            .await
            .unwrap();
    let order_ttl = bridge::get_monero_order_ttl(subaddress.clone())
        .await
        .unwrap();

    let time = format_seconds_to_hms(order_ttl);

    let image_bytes = general_purpose::STANDARD.decode(qr_data)?;
    let photo = InputFile::memory(image_bytes);

    match language.as_str() {
        "en" => {
            bot.send_photo(chat_id, photo)
                .caption(text::monero_order_en(
                    subaddress.clone(),
                    amount.parse()?,
                    time,
                ))
                .parse_mode(ParseMode::Html)
                .reply_markup(buttons::monero_refresh_en(
                    chat_id.0 as i64,
                    subaddress_index,
                    amount,
                ))
                .await?;
        }
        "ru" => {
            bot.send_photo(chat_id, photo)
                .caption(text::monero_order_ru(
                    subaddress.clone(),
                    amount.parse()?,
                    time,
                ))
                .parse_mode(ParseMode::Html)
                .reply_markup(buttons::monero_refresh_ru(
                    chat_id.0 as i64,
                    subaddress_index,
                    amount,
                ))
                .await?;
        }
        _ => {}
    }

    Ok(())
}

pub async fn monero_refresh(
    bot: Bot,
    query: CallbackQuery,
    subaddress_index: String,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let chat_id = if let Some(msg) = query.message.clone() {
        msg.chat().id
    } else {
        return Ok(());
    };
    let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

    if !checking {
        let _ = bridge::create_user(chat_id.0 as i64).await;
    }
    let message_id = if let Some(msg) = query.message.clone() {
        msg.id()
    } else {
        error!("❌ Нет message в CallbackQuery");
        return Ok(());
    };
    let language = match bridge::get_user_language(chat_id.0 as i64).await {
        Ok(lang) => lang,
        Err(err) => {
            error!("❌ Ошибка при получении языка пользователя: {:?}", err);
            return Ok(());
        }
    };

    let subaddress = bridge::get_monero_order_subaddress(subaddress_index.clone().parse().unwrap())
        .await
        .unwrap()
        .unwrap();
    let order_ttl = bridge::get_monero_order_ttl(subaddress.clone())
        .await
        .unwrap();
    let time = format_seconds_to_hms(order_ttl.clone());
    let order_status = match bridge::get_monero_order_status(subaddress.clone()).await {
        Ok(status) => status,
        Err(err) => {
            error!(
                "❌ Ошибка при получении языка статуса ордера Monero: {:?}",
                err
            );
            return Ok(());
        }
    };

    match language.as_str() {
        "en" => {
            if order_ttl >= 10 {
                if order_status == "paid".to_string() {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::monero_order_processed_en(subaddress.clone(), amount))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(buttons::monero_processed())
                        .await?;
                } else {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::monero_order_en(
                            subaddress.clone(),
                            amount.parse()?,
                            time,
                        ))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(buttons::monero_refresh_en(
                            chat_id.0 as i64,
                            subaddress_index,
                            amount,
                        ))
                        .await?;
                }
            } else {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::monero_order_expired_en(subaddress))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::account_menu(chat_id.0 as i64))
                    .await?;
            }
        }
        "ru" => {
            if order_ttl >= 10 {
                if order_status == "paid".to_string() {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::monero_order_processed_ru(subaddress.clone(), amount))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(buttons::monero_processed_ru())
                        .await?;
                } else {
                    bot.edit_message_caption(chat_id, message_id)
                        .caption(text::monero_order_ru(
                            subaddress.clone(),
                            amount.parse()?,
                            time,
                        ))
                        .parse_mode(ParseMode::Html)
                        .reply_markup(buttons::monero_refresh_ru(
                            chat_id.0 as i64,
                            subaddress_index,
                            amount,
                        ))
                        .await?;
                }
            } else {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::monero_order_expired_ru(subaddress))
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::account_menu_ru(chat_id.0 as i64))
                    .await?;
            }
        }
        _ => {}
    }

    Ok(())
}

pub async fn create_invoice_one(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
    crypto_type: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                let description = "⏳ 1 Month subscription".to_string();
                let invoice_info = match bridge::create_invoice_directly(
                    chat_id.0 as i64,
                    crypto_type,
                    amount,
                    description,
                )
                .await
                {
                    Some(info) => info,
                    None => {
                        error!("❌ Не удалось создать инвойс, получили None");
                        return Ok(());
                    }
                };

                let link = match invoice_info.get("pay_url") {
                    Some(url) => url,
                    None => {
                        error!("❌ В ответе отсутствует поле pay_url");
                        return Ok(());
                    }
                };

                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::CREATE_INVOICE_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
                    .await?;
            }
            "ru" => {
                let description = "⏳ 1 Месяц подписки".to_string();
                let invoice_info = match bridge::create_invoice_directly(
                    chat_id.0 as i64,
                    crypto_type,
                    amount,
                    description,
                )
                .await
                {
                    Some(info) => info,
                    None => {
                        error!("❌ Не удалось создать инвойс, получили None");
                        return Ok(());
                    }
                };

                let link = match invoice_info.get("pay_url") {
                    Some(url) => url,
                    None => {
                        error!("❌ В ответе отсутствует поле pay_url");
                        return Ok(());
                    }
                };

                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::CREATE_INVOICE_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_six(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
    crypto_type: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                let description = "🕰️ 6 Months subscription".to_string();
                let invoice_info = match bridge::create_invoice_directly(
                    chat_id.0 as i64,
                    crypto_type,
                    amount,
                    description,
                )
                .await
                {
                    Some(info) => info,
                    None => {
                        error!("❌ Не удалось создать инвойс, получили None");
                        return Ok(());
                    }
                };

                let link = match invoice_info.get("pay_url") {
                    Some(url) => url,
                    None => {
                        error!("❌ В ответе отсутствует поле pay_url");
                        return Ok(());
                    }
                };

                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::CREATE_INVOICE_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
                    .await?;
            }
            "ru" => {
                let description = "🕰️ 6 Месяцев подписки".to_string();
                let invoice_info = match bridge::create_invoice_directly(
                    chat_id.0 as i64,
                    crypto_type,
                    amount,
                    description,
                )
                .await
                {
                    Some(info) => info,
                    None => {
                        error!("❌ Не удалось создать инвойс, получили None");
                        return Ok(());
                    }
                };

                let link = match invoice_info.get("pay_url") {
                    Some(url) => url,
                    None => {
                        error!("❌ В ответе отсутствует поле pay_url");
                        return Ok(());
                    }
                };

                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::CREATE_INVOICE_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_year(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
    crypto_type: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let language = match bridge::get_user_language(chat_id.0 as i64).await {
            Ok(lang) => lang,
            Err(err) => {
                error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                return Ok(());
            }
        };

        match language.as_str() {
            "en" => {
                let description = "🌍 1 Year subscription".to_string();
                let invoice_info = match bridge::create_invoice_directly(
                    chat_id.0 as i64,
                    crypto_type,
                    amount,
                    description,
                )
                .await
                {
                    Some(info) => info,
                    None => {
                        error!("❌ Не удалось создать инвойс, получили None");
                        return Ok(());
                    }
                };

                let link = match invoice_info.get("pay_url") {
                    Some(url) => url,
                    None => {
                        error!("❌ В ответе отсутствует поле pay_url");
                        return Ok(());
                    }
                };

                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::CREATE_INVOICE_EN)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
                    .await?;
            }
            "ru" => {
                let description = "🌍 1 Год подписки".to_string();
                let invoice_info = match bridge::create_invoice_directly(
                    chat_id.0 as i64,
                    crypto_type,
                    amount,
                    description,
                )
                .await
                {
                    Some(info) => info,
                    None => {
                        error!("❌ Не удалось создать инвойс, получили None");
                        return Ok(());
                    }
                };

                let link = match invoice_info.get("pay_url") {
                    Some(url) => url,
                    None => {
                        error!("❌ В ответе отсутствует поле pay_url");
                        return Ok(());
                    }
                };

                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::CREATE_INVOICE_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_language_en(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let tgid = chat_id.0 as i64;
        let _ = bridge::choose_language(tgid, "en".to_string()).await;

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::MENU_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::menu(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}
pub async fn callback_language_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let tgid = chat_id.0 as i64;
        let _ = bridge::choose_language(tgid, "ru".to_string()).await;

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::MENU_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::menu_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_back_to_menu(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };

        let language = match bridge::get_user_language(chat_id.0 as i64).await {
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
                    .reply_markup(buttons::menu(chat_id.0 as i64))
                    .await?;
            }
            "ru" => {
                bot.edit_message_caption(chat_id, message_id)
                    .caption(text::MENU_RU)
                    .parse_mode(ParseMode::Html)
                    .reply_markup(buttons::menu_ru(chat_id.0 as i64))
                    .await?;
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_config(
    bot: Bot,
    query: CallbackQuery,
    server: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }
        let message_id = if let Some(msg) = query.message.clone() {
            msg.id()
        } else {
            error!("❌ Нет message в CallbackQuery");
            return Ok(());
        };
        let limit = bridge::reduce_config_limit(chat_id.0 as i64).await;

        match limit {
            Ok(true) => {
                let current_time: i64 = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("Time went backwards")
                    .as_secs() as i64;
                let subscription_time =
                    match bridge::get_user_subscription_info(chat_id.0 as i64).await {
                        Ok(info) => info,
                        Err(err) => {
                            error!("❌ Ошибка при получении информации о подписке: {:?}", err);
                            return Ok(());
                        }
                    };
                let config_ttl = subscription_time * 1000;
                let language = match bridge::get_user_language(chat_id.0 as i64).await {
                    Ok(lang) => lang,
                    Err(err) => {
                        error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                        return Ok(());
                    }
                };

                let (config, qr_data) =
                    match bridge::create_config(chat_id.0 as i64, server, config_ttl).await {
                        Ok(result) => result,
                        Err(err) => {
                            error!("❌ Ошибка при создании конфигурации: {:?}", err);
                            return Ok(());
                        }
                    };

                match language.as_str() {
                    "en" => {
                        if subscription_time < current_time {
                            bot.edit_message_caption(chat_id, message_id)
                                .caption(text::CONFIG_MENU_WITHOUT_EN)
                                .parse_mode(ParseMode::Html)
                                .reply_markup(buttons::pay_with_crypto(chat_id.0 as i64))
                                .await?;
                        } else if subscription_time > current_time {
                            let image_bytes = general_purpose::STANDARD.decode(qr_data)?;
                            let photo = InputFile::memory(image_bytes);

                            bot.send_photo(chat_id, photo)
                                .caption(format!("<code>{}</code>", config))
                                .parse_mode(ParseMode::Html)
                                .reply_markup(buttons::delete_message(chat_id.0 as i64))
                                .await?;
                        }
                    }
                    "ru" => {
                        if subscription_time < current_time {
                            bot.edit_message_caption(chat_id, message_id)
                                .caption(text::CONFIG_MENU_WITHOUT_RU)
                                .parse_mode(ParseMode::Html)
                                .reply_markup(buttons::pay_with_crypto(chat_id.0 as i64))
                                .await?;
                        } else if subscription_time > current_time {
                            let image_bytes = general_purpose::STANDARD.decode(qr_data)?;
                            let photo = InputFile::memory(image_bytes);

                            bot.send_photo(chat_id, photo)
                                .caption(format!("<code>{}</code>", config))
                                .parse_mode(ParseMode::Html)
                                .reply_markup(buttons::delete_message_ru(chat_id.0 as i64))
                                .await?;
                        }
                    }
                    _ => {}
                }
            }
            Ok(false) => {
                let language = match bridge::get_user_language(chat_id.0 as i64).await {
                    Ok(lang) => lang,
                    Err(err) => {
                        error!("❌ Ошибка при получении языка пользователя: {:?}", err);
                        return Ok(());
                    }
                };

                match language.as_str() {
                    "en" => {
                        bot.edit_message_caption(chat_id, message_id)
                            .caption(text::CONFIG_LIMIT_EXCEEDED_EN)
                            .parse_mode(ParseMode::Html)
                            .reply_markup(buttons::back(chat_id.0 as i64))
                            .await?;
                    }
                    "ru" => {
                        bot.edit_message_caption(chat_id, message_id)
                            .caption(text::CONFIG_LIMIT_EXCEEDED_RU)
                            .parse_mode(ParseMode::Html)
                            .reply_markup(buttons::back_ru(chat_id.0 as i64))
                            .await?;
                    }
                    _ => {}
                }
            }
            _ => {}
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_delete(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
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

pub async fn callback_admin_voucher_menu(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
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
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }

        let is_admin = bridge::is_admin(chat_id.0 as i64).await;

        match is_admin {
            Ok(true) => {
                let language = match bridge::get_user_language(chat_id.0 as i64).await {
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
                            .reply_markup(buttons::admin_create_voucher(chat_id.0 as i64))
                            .await?;
                    }
                    "ru" => {
                        bot.edit_message_caption(chat_id, message_id)
                            .caption(text::ADMIN_CREATE_VOUCHER)
                            .parse_mode(ParseMode::Html)
                            .reply_markup(buttons::admin_create_voucher(chat_id.0 as i64))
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
    duration: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(_data) = &query.data {
        let chat_id = if let Some(msg) = query.message.clone() {
            msg.chat().id
        } else {
            return Ok(());
        };
        let checking: bool = bridge::get_user_info(chat_id.0 as i64).await.unwrap();

        if !checking {
            let _ = bridge::create_user(chat_id.0 as i64).await;
        }

        let is_admin = bridge::is_admin(chat_id.0 as i64).await;

        match is_admin {
            Ok(true) => {
                let language = match bridge::get_user_language(chat_id.0 as i64).await {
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
                        return Err("❌ Invalid duration passed".into());
                    }
                }
                .to_string();

                let voucher_code = bridge::create_voucher(duration.clone()).await.unwrap();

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

fn format_seconds_to_hms(seconds: i64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    format!("{:02}:{:02}:{:02}", hours, minutes, secs)
}

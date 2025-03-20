use std::time::{SystemTime, UNIX_EPOCH};

use base64::{engine::general_purpose, Engine};
use teloxide::{
    prelude::*,
    types::{CallbackQuery, InlineKeyboardMarkup, InputFile, ParseMode},
};
use tracing::info;

use crate::bot::{dependenties::text::KOLIBRI_LOGO, handlers::buttons};
use crate::config;
use crate::{api::bridge, bot::dependenties::text};

pub async fn callback_menu(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let image_bytes = general_purpose::STANDARD.decode(text::KOLIBRI_LOGO)?;
        let photo = InputFile::memory(image_bytes);

        bot.send_photo(chat_id, photo)
            .caption(text::MENU_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::menu(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_menu_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let image_bytes = general_purpose::STANDARD.decode(text::KOLIBRI_LOGO)?;
        let photo = InputFile::memory(image_bytes);

        bot.send_photo(chat_id, photo)
            .caption(text::MENU_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::menu_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_config_menu(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let servers = bridge::grep_servers().await.unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CONFIG_MENU_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::config_menu(chat_id.0 as i64, servers))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_config_menu_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let servers = bridge::grep_servers().await.unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CONFIG_MENU_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::config_menu_ru(chat_id.0 as i64, servers))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_learn_more(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::LEARN_MORE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::back(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_learn_more_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::LEARN_MORE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::back_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_help(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::HELP_CMD_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::help(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_help_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::HELP_CMD_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::help_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_account_menu(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        let subscription_status: String = "ACTIVE".to_string();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::account_menu(subscription_status))
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::account_menu(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_account_menu_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        let subscription_status: String = "ACTIVE".to_string();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::account_menu_ru(subscription_status))
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::account_menu_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_top_up_balance(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::TOP_UP_BALANCE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::top_up_balance(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_top_up_balance_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::TOP_UP_BALANCE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::top_up_balance_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_crypto(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::PAY_WITH_CRYPTO_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::pay_with_crypto(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_crypto_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::PAY_WITH_CRYPTO_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::pay_with_crypto_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_usdt(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_usdt_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::usdt_sub_en(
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

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_btc(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::btc_sub_en(six_month_price, twelve_month_price))
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::pay_with_btc(
                chat_id.0 as i64,
                six_month_price,
                twelve_month_price,
            ))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_btc_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::btc_sub_en(config::SIX_MONTH_PRICE, config::YEAR_PRICE))
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::pay_with_btc_ru(
                chat_id.0 as i64,
                six_month_price,
                twelve_month_price,
            ))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_ltc(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_ltc_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_ton(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_pay_with_ton_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_usdt_one(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "USDT".to_string();
        let description = "⏳ 1 Month subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_usdt_six(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "USDT".to_string();
        let description = "🕰️ 6 Months subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_usdt_year(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "USDT".to_string();
        let description = "🌍 1 Year subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_usdt_one_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "USDT".to_string();
        let description = "⏳ 1 Месяц подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_usdt_six_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "USDT".to_string();
        let description = "🕰️ 6 Месяцев подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_usdt_year_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "USDT".to_string();
        let description = "🌍 1 Год подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_btc_six(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "BTC".to_string();
        let description = "🕰️ 6 Months subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_btc_year(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "BTC".to_string();
        let description = "🌍 1 Year subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_btc_six_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "BTC".to_string();
        let description = "🕰️ 6 Месяцев подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_btc_year_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "BTC".to_string();
        let description = "🌍 1 Год подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ltc_one(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "LTC".to_string();
        let description = "⏳ 1 Month subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ltc_six(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "LTC".to_string();
        let description = "🕰️ 6 Months subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ltc_year(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "LTC".to_string();
        let description = "🌍 1 Year subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ltc_one_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "LTC".to_string();
        let description = "⏳ 1 Месяц подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ltc_six_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "LTC".to_string();
        let description = "🕰️ 6 Месяцев подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ltc_year_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "LTC".to_string();
        let description = "🌍 1 Год подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ton_one(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "TON".to_string();
        let description = "⏳ 1 Month subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ton_six(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "TON".to_string();
        let description = "🕰️ 6 Months subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ton_year(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "TON".to_string();
        let description = "🌍 1 Year subscription".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_en(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ton_one_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "TON".to_string();
        let description = "⏳ 1 Месяц подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ton_six_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "TON".to_string();
        let description = "🕰️ 6 Месяцев подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_invoice_ton_year_ru(
    bot: Bot,
    query: CallbackQuery,
    amount: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();
        let crypto_type = "TON".to_string();
        let description = "🌍 1 Год подписки".to_string();

        let invoice_info =
            bridge::create_invoice_directly(chat_id.0 as i64, crypto_type, amount, description)
                .await
                .unwrap();
        let link = invoice_info.get("pay_url").unwrap();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::CREATE_INVOICE_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::cryptopay_ru(chat_id.0 as i64, link))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_language_en(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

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
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::MENU_EN)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::menu(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_back_to_menu_ru(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::MENU_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::menu_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_config(
    bot: Bot,
    query: CallbackQuery,
    server: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {

    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let current_time: i64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs() as i64;
        let subscription_time = bridge::get_user_subscription_info(chat_id.0 as i64)
            .await
            .unwrap();
        let config_ttl = subscription_time * 1000;

        let message_id = query.message.unwrap().id();

        let (config, qr_data) = bridge::create_config(chat_id.0 as i64, server, config_ttl).await.unwrap();

        if subscription_time < current_time {
            bot.edit_message_caption(chat_id, message_id)
                .caption(text::CONFIG_MENU_WITHOUT_EN)
                .parse_mode(ParseMode::Html)
                .reply_markup(buttons::pay_with_crypto(chat_id.0 as i64))
                .await?;
        } else if subscription_time > current_time{
            let image_bytes = general_purpose::STANDARD.decode(qr_data)?;
            let photo = InputFile::memory(image_bytes);

            bot.send_photo(chat_id, photo)
            .caption(format!("<code>{}</code>", config))
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::delete_message(chat_id.0 as i64))
            .await?;
        }

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn create_config_ru(
    bot: Bot,
    query: CallbackQuery,
    server: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let server_info = bridge::get_server_info(server).await.unwrap();

    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.edit_message_caption(chat_id, message_id)
            .caption(text::MENU_RU)
            .parse_mode(ParseMode::Html)
            .reply_markup(buttons::menu_ru(chat_id.0 as i64))
            .await?;

        bot.answer_callback_query(query.id).await?;
    }

    Ok(())
}

pub async fn callback_delete(
    bot: Bot,
    query: CallbackQuery,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if let Some(data) = &query.data {
        let chat_id = query.message.clone().unwrap().chat().id;
        let message_id = query.message.unwrap().id();

        bot.delete_message(chat_id, message_id).await?;
    }

    Ok(())
}

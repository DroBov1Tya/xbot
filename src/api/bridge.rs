use base64::{engine::general_purpose, Engine};
use image::Luma;
use qrcode::QrCode;
use std::{
    collections::HashMap,
    error::Error,
    io::Cursor,
    time::{SystemTime, UNIX_EPOCH},
};
use tracing::{error, info, warn};

use crate::config;

mod database;
mod inbound_generator;
mod monero;
pub mod network;
pub mod security;

pub async fn create_user(tgid: i64) -> Result<(), Box<(dyn std::error::Error)>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");
    let current_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs() as i64
        + 86_400;

    let _ = database::user_create(crypt_id, current_time, pg_conn.get_conn()).await?;

    Ok(())
}

pub async fn get_user_info(tgid: i64) -> Result<bool, Box<(dyn std::error::Error)>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::get_user_info(crypt_id, pg_conn.get_conn()).await?;

    Ok(result)
}

pub async fn choose_language(
    tgid: i64,
    language: String,
) -> Result<(), Box<(dyn std::error::Error)>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let _ = database::choose_language(crypt_id, language, pg_conn.get_conn()).await?;

    Ok(())
}

pub async fn get_user_language(tgid: i64) -> Result<String, Box<dyn Error>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let language = database::get_user_language(crypt_id, pg_conn.get_conn()).await?;

    Ok(language)
}

pub async fn get_user_subscription_info(tgid: i64) -> Result<i64, Box<(dyn std::error::Error)>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::get_user_subscription(crypt_id, pg_conn.get_conn()).await?;

    Ok(result)
}

pub async fn is_admin(tgid: i64) -> Result<bool, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::is_admin(crypt_id, pg_conn.get_conn())
        .await
        .unwrap_or(false);

    Ok(result)
}

pub async fn create_voucher(duration: String) -> Result<String, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let voucher_code = inbound_generator::voucher_generator()
        .await
        .unwrap_or_else(|_| "error_code".to_string());

    let time = match duration.as_str() {
        "oneday" => 86_400,
        "week" => 604_800,
        "month" => 2_592_000,
        "six" => 15_552_000,
        "year" => 31_536_000,
        _ => {
            return Err("❌ Invalid duration passed".into());
        }
    };

    let _ = database::create_voucher(voucher_code.clone(), time, pg_conn.get_conn()).await;
    Ok(voucher_code)
}

pub async fn check_voucher_status(
    voucher_code: String,
) -> Result<Option<bool>, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;

    let result = database::check_voucher_status(voucher_code, pg_conn.get_conn())
        .await
        .unwrap();
    Ok(result)
}

pub async fn activate_voucher(
    tgid: i64,
    voucher_code: String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");
    let current_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs() as i64;
    let current_sub_time = database::get_user_subscription(crypt_id.clone(), pg_conn.get_conn())
        .await
        .unwrap_or(current_time);
    let voucher_time = database::get_voucher_duration(voucher_code.clone(), pg_conn.get_conn())
        .await
        .unwrap_or(0);

    if current_sub_time < current_time {
        let duration = current_time + voucher_time;
        let _ = database::activate_voucher(crypt_id, duration, pg_conn.get_conn()).await;
        let _ = database::deactivate_voucher(voucher_code.clone(), pg_conn.get_conn()).await;
    } else if current_sub_time > current_time {
        let duration = current_sub_time + voucher_time;
        let _ = database::activate_voucher(crypt_id, duration, pg_conn.get_conn()).await;
        let _ = database::deactivate_voucher(voucher_code.clone(), pg_conn.get_conn()).await;
    }

    Ok(())
}

pub async fn reduce_config_limit(tgid: i64) -> Result<bool, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::reduce_config_limit(crypt_id, pg_conn.get_conn()).await;

    match result {
        Ok(true) => Ok(true),
        Ok(false) => Ok(false),
        Err(_e) => Ok(false),
    }
}

pub async fn set_global_config_limit() -> Result<(), Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;

    let result = database::set_global_config_limit(pg_conn.get_conn()).await;

    match result {
        Ok(_) => {
            info!("✅ Лимиты успешно сброшены!");
            Ok(())
        }
        Err(e) => {
            error!("❌ Ошибка при сбросе лимита: {}", e);
            Ok(())
        }
    }
}

pub async fn grep_servers(
) -> Result<Option<HashMap<String, HashMap<String, String>>>, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;

    let result = database::grep_servers(pg_conn.get_conn()).await.unwrap();

    Ok(result)
}

pub async fn kill_server(hostname: String) -> Result<(), Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;

    let _ = database::kill_server(hostname, pg_conn.get_conn()).await;
    Ok(())
}

pub async fn get_server_info(
    server_ip: String,
) -> Result<Option<HashMap<String, String>>, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;

    let result = database::get_server_info(server_ip, pg_conn.get_conn())
        .await
        .unwrap();

    Ok(result)
}

pub async fn create_config(
    _tgid: i64,
    server: String,
    config_ttl: i64,
) -> Result<(String, String), Box<(dyn Error + Send + Sync)>> {
    // let pg_conn = database::DatabaseConnector::new().await?;

    let server_info = match get_server_info(server.clone()).await {
        Ok(Some(info)) => info,
        Ok(None) => {
            error!("Ошибка: get_server_info вернул None для сервера {}", server);
            return Err("Серверная информация отсутствует".into());
        }
        Err(e) => {
            error!("Ошибка: get_server_info вернул ошибку: {}", e);
            return Err(e);
        }
    };
    let hostname = server_info.get("hostname").cloned().unwrap_or_default();
    let country = server_info.get("country").cloned().unwrap_or_default();
    // let port = server_info.get("port").cloned().unwrap_or_default();
    let web_user = server_info.get("web_user").cloned().unwrap_or_default();
    let web_pass = server_info.get("web_pass").cloned().unwrap_or_default();
    let web_path = server_info.get("web_path").cloned().unwrap_or_default();

    // let encrypt_tgid = security::encrypt_tgid(tgid).unwrap();

    let result = inbound_generator::create_config(
        hostname, country, config_ttl, web_path, web_user, web_pass,
    )
    .await;

    match result {
        Ok((config, qr_data)) => Ok((config, qr_data)),
        Err(_) => Ok(("".to_string(), "".to_string())), // Игнорирование ошибки и возврат значений по умолчанию
    }
}

pub async fn process_subscription_prices(crypto_type: &str) -> HashMap<String, f64> {
    let one_month_usd: f64 = config::ONE_MONTH_PRICE;
    let six_month_usd: f64 = config::SIX_MONTH_PRICE;
    let twelve_month_usd: f64 = config::YEAR_PRICE;

    let mut prices = HashMap::new();

    match network::get_crypto_price(crypto_type).await {
        Ok(_crypto_price) => {
            match network::calculate_subscription_prices(
                crypto_type,
                one_month_usd,
                six_month_usd,
                twelve_month_usd,
            )
            .await
            {
                Ok(result) => {
                    prices.extend(result);
                }
                Err(e) => {
                    error!("❌ Ошибка при расчёте цен: {}", e);
                }
            }
        }
        Err(e) => {
            error!("❌ Ошибка при получении курса {}: {}", crypto_type, e);
        }
    }

    prices
}

pub async fn create_invoice_directly(
    tgid: i64,
    crypto_type: String,
    amount: String,
    description: String,
) -> Option<HashMap<String, String>> {
    let pg_conn = database::DatabaseConnector::new().await.unwrap();

    match network::cryptobot_create_invoice(crypto_type, amount, description).await {
        Some(invoice_result) => {
            let _ = database::cryptobot_create_invoice(
                tgid,
                invoice_result.clone(),
                pg_conn.get_conn(),
            )
            .await;
            info!("✅ Счёт успешно создан");
            Some(invoice_result)
        }
        None => {
            error!("⚠️ Не удалось создать счёт.");
            None
        }
    }
}

pub async fn get_cryptobot_invoices(invoice_id: String) -> Option<HashMap<String, String>> {
    match network::get_invoices(invoice_id).await {
        Some(invoices) => {
            info!("✅ Успешно получены счета: {:?}", invoices);
            Some(invoices)
        }
        None => {
            error!("❌ Ошибка при получении счетов: Нет данных");
            None
        }
    }
}

pub async fn process_invoices() -> Result<HashMap<String, Vec<String>>, Box<dyn Error + Send + Sync>>
{
    let pg_conn = database::DatabaseConnector::new().await.unwrap();
    let invoices = database::get_cryptobot_invoices(pg_conn.get_conn())
        .await
        .unwrap();
    // info!("{:?}", invoices);

    for item in invoices["expired"].clone() {
        match database::expired_cryptobot_invoices(pg_conn.get_conn(), &item).await {
            Ok(_result) => info!("Инвойс {} обновлен как expired", item),
            Err(e) => error!("Ошибка при обновлении инвойса {}: {}", item, e),
        }
    }

    for item in invoices["paid"].clone() {
        match database::paid_cryptobot_invoices(pg_conn.get_conn(), &item).await {
            Ok(_result) => {
                info!("Инвойс {} обновлен как paid", item);
                let _ = database::update_subscription(pg_conn.get_conn(), &item).await;
            }
            Err(e) => error!("Ошибка при обновлении инвойса {}: {}", item, e),
        }
    }

    Ok(invoices)
}

pub async fn create_monero_order(
    tgid: i64,
    amount: f64,
    order_description: String,
) -> Result<(String, String, String), Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await.unwrap();
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");
    let filename = config::MONERO_WALLET.to_string();
    let password = config::MONERO_PASS.to_string();

    let (subaddress_index, subaddress) = monero::create_monero_order(filename, password).await?;

    let _ = database::create_monero_order(
        crypt_id,
        amount,
        subaddress_index as i32,
        subaddress.clone(),
        order_description,
        pg_conn.get_conn(),
    )
    .await;

    let qr_data = format!("monero:{}?tx_amount={}", subaddress, amount);

    let code = QrCode::new(qr_data.clone().as_bytes())?;
    let image = code.render::<Luma<u8>>().build();
    let mut buf = Vec::new();
    image.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)?;

    let qr_data = general_purpose::STANDARD.encode(&buf);

    Ok((subaddress, subaddress_index.to_string(), qr_data))
}

pub async fn get_transfers_for_subaddresses(
    subaddress_indices: u32,
) -> Result<f64, Box<dyn Error + Send + Sync>> {
    let filename = config::MONERO_WALLET.to_string();
    let password = config::MONERO_PASS.to_string();

    let total_recieved = match monero::get_transfers_for_subaddresses(
        subaddress_indices,
        filename,
        password,
    )
    .await
    {
        Ok(Some(amount_received)) => {
            info!("🔹 Получено: {:.12} XMR", amount_received);
            amount_received
        }
        Ok(None) => {
            warn!("⚠️ Нет входящих транзакций.");
            0.0
        }
        Err(e) => {
            error!("❌ Ошибка при получении транзакций: {}", e);
            0.0
        }
    };

    Ok(total_recieved)
}

pub async fn get_monero_orders(
) -> Result<Option<HashMap<String, HashMap<String, String>>>, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await.unwrap();

    let result = database::get_monero_orders(pg_conn.get_conn())
        .await
        .unwrap();

    Ok(result)
}

pub async fn get_monero_order_ttl(
    order_subwallet_address: String,
) -> Result<i64, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await.unwrap();

    let result = database::get_monero_order_ttl(order_subwallet_address, pg_conn.get_conn())
        .await
        .unwrap();

    Ok(result)
}

pub async fn update_monero_order_ttl(
    time: i64,
    order_subwallet_address: String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await.unwrap();
    let _ =
        database::update_monero_order_ttl(time, order_subwallet_address, pg_conn.get_conn()).await;

    Ok(())
}

pub async fn get_monero_order_status(
    order_subwallet_address: String,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await.unwrap();

    let result = database::get_monero_order_status(order_subwallet_address, pg_conn.get_conn())
        .await
        .unwrap();

    Ok(result)
}

pub async fn update_monero_order_status(
    order_status: String,
    order_subwallet_address: String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await.unwrap();

    let _ = database::update_monero_order_status(
        order_status,
        order_subwallet_address,
        pg_conn.get_conn(),
    )
    .await;

    Ok(())
}

pub async fn get_monero_order_subaddress(
    order_subwallet_index: i32,
) -> Result<Option<String>, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;

    let result = database::get_monero_order_subwallet(order_subwallet_index, pg_conn.get_conn())
        .await
        .unwrap();

    Ok(result)
}

pub async fn update_monero_order(
    tgid: String,
    order_subscription_time: String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await.unwrap();
    let current_time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;
    let current_subscription = database::get_subscription_time(tgid.clone(), pg_conn.get_conn())
        .await
        .unwrap_or(Some(current_time as i64))
        .unwrap();

    let subscription_time: i64 = match order_subscription_time.as_str() {
        "month" => {
            if current_subscription == 0 || current_subscription < current_time {
                current_time + 30 * 24 * 60 * 60 // 30 дней
            } else {
                current_subscription + 30 * 24 * 60 * 60
            }
        }
        "six" => {
            if current_subscription == 0 || current_subscription < current_time {
                current_time + 180 * 24 * 60 * 60 // 180 дней
            } else {
                current_subscription + 180 * 24 * 60 * 60
            }
        }
        "year" => {
            if current_subscription == 0 || current_subscription < current_time {
                current_time + 365 * 24 * 60 * 60 // 365 дней
            } else {
                current_subscription + 365 * 24 * 60 * 60
            }
        }
        _ => current_time,
    };

    let _update_subscription =
        database::update_subscription_monero(tgid, subscription_time, pg_conn.get_conn()).await;

    Ok(())
}

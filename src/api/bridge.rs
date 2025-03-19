use std::{collections::HashMap, error::Error};

use tracing::{info,  error};

use crate::config::CONFIG;

mod database;
mod inbound_generator;
pub mod security;
pub mod network;

pub async fn create_user(tgid: i64) -> Result<(), Box<(dyn std::error::Error)>> {
    let conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let _ = database::user_create(crypt_id, conn.get_conn()).await?;

    Ok(())
}

pub async fn get_user_info(tgid: i64) -> Result<(bool), Box<(dyn std::error::Error)>> {
    let conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::get_user_info(crypt_id, conn.get_conn()).await?;

    Ok(result)
}

// pub async fn choose_language(
//     tgid: i64,
//     language: String,
// ) -> Result<(), Box<(dyn std::error::Error)>> {
//     let conn = database::DatabaseConnector::new().await?;
//     let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

//     // let _ = database::choose_language(crypt_id, language, conn.get_conn()).await?;

//     Ok(())
// }

pub async fn grep_servers(
) -> Result<Option<HashMap<String, HashMap<String, String>>>, Box<dyn Error>> {
    let conn = database::DatabaseConnector::new().await?;

    let result = database::grep_servers(conn.get_conn()).await.unwrap();

    Ok(result)
}

pub async fn get_server_info(
    server_ip: String
) -> Result<Option<HashMap<String, String>>, Box<dyn Error>> {
    let conn = database::DatabaseConnector::new().await?;

    let result = database::grep_servers(conn.get_conn()).await?;

    let server_info = result.and_then(|hashmap| hashmap.get(&server_ip).cloned());

    Ok(server_info)
}



pub async fn process_subscription_prices(crypto_type: &str) -> HashMap<String, f64> {
    info!("🟢 process_subscription_prices запущена для: {}", crypto_type);

    let one_month_usd: f64 = CONFIG.one_month_price;
    let six_month_usd: f64 = CONFIG.six_month_price;
    let twelve_month_usd: f64 = CONFIG.year_price;

    let mut prices = HashMap::new();

    match network::get_crypto_price(crypto_type).await {
        Ok(crypto_price) => {
            match network::calculate_subscription_prices(crypto_type, one_month_usd, six_month_usd, twelve_month_usd).await {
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


pub async fn create_invoice_directly(tgid: i64, crypto_type: String, amount: String, description: String) -> Option<HashMap<String, String>> {
    let conn = database::DatabaseConnector::new().await.unwrap();

    match network::cryptobot_create_invoice(crypto_type, amount, description).await {
        Some(invoice_result) => {
            let _ = database::cryptobot_create_invoice(tgid, invoice_result.clone(), conn.get_conn()).await;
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

pub async fn process_invoices() -> Result<HashMap<String, Vec<String>>, Box<dyn Error + Send + Sync>> {
    let conn = database::DatabaseConnector::new().await.unwrap();
    let invoices = database::get_invoices(conn.get_conn()).await.unwrap();
    info!("{:?}", invoices);

    for item in invoices["expired"].clone() {
        match database::expired_invoices(conn.get_conn(), &item).await {
            Ok(result) => info!("Инвойс {} обновлен как expired", item),
            Err(e) => error!("Ошибка при обновлении инвойса {}: {}", item, e),
        }
    }

    for item in invoices["paid"].clone() {
        match database::paid_invoices(conn.get_conn(), &item).await {
            Ok(result) => {
                info!("Инвойс {} обновлен как paid", item);
                let _ = database::update_subscription(conn.get_conn(), &item).await;
            }    
            Err(e) => error!("Ошибка при обновлении инвойса {}: {}", item, e),
        }
    }

    Ok(invoices)
}
use std::{
    collections::HashMap,
    error::Error,
};
use tracing::{error, info, warn};

use crate::constants;
use crate::app::gateway::cryptobot;
use crate::app::database::{invoices};

pub async fn process_subscription_prices(crypto_type: &str) -> HashMap<String, f64> {
    let one_month_usd: f64 = constants::ONE_MONTH_PRICE;
    let six_month_usd: f64 = constants::SIX_MONTH_PRICE;
    let twelve_month_usd: f64 = constants::YEAR_PRICE;

    let mut prices = HashMap::new();

    match cryptobot::get_crypto_price(crypto_type).await {
        Ok(_crypto_price) => {
            match cryptobot::calculate_subscription_prices(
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
    match cryptobot::cryptobot_create_invoice(crypto_type, amount, description).await {
        Some(invoice_result) => {
            let _ = invoices::cryptobot_create_invoice(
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
use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;
use tracing::error;

use crate::constants;

pub async fn cryptobot_create_invoice(
    asset: String,
    amount: String,
    description: String,
) -> Option<HashMap<String, String>> {
    let cryptobot_token = constants::CRYPTOBOT_TOKEN;
    let client = Client::new();
    let url = "https://pay.crypt.bot/api/createInvoice".to_string(); //https://pay.crypt.bot/api | test: https://testnet-pay.crypt.bot/api/createInvoice

    let mut params = HashMap::new();
    params.insert("asset", asset);
    params.insert("amount", amount);
    params.insert("description", description);
    params.insert("expires_in", "300".to_string());

    match client
        .post(&url)
        .header("Content-Type", "application/json")
        .header("Crypto-Pay-API-Token", cryptobot_token)
        .query(&params)
        .send()
        .await
    {
        Ok(response) => match response.json::<Value>().await {
            Ok(json) => {
                if let Some(invoice) = json.get("result") {
                    let mut invoice_result = HashMap::new();
                    if let Some(invoice_id) = invoice.get("invoice_id").and_then(Value::as_i64) {
                        invoice_result.insert("invoice_id".to_string(), invoice_id.to_string());
                    } else {
                        invoice_result.insert("invoice_id".to_string(), "".to_string());
                    }
                    invoice_result.insert(
                        "hash".to_string(),
                        invoice
                            .get("hash")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    invoice_result.insert(
                        "currency_type".to_string(),
                        invoice
                            .get("currency_type")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    invoice_result.insert(
                        "asset".to_string(),
                        invoice
                            .get("asset")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    invoice_result.insert(
                        "amount".to_string(),
                        invoice
                            .get("amount")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    invoice_result.insert(
                        "description".to_string(),
                        invoice
                            .get("description")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    invoice_result.insert(
                        "status".to_string(),
                        invoice
                            .get("status")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    invoice_result.insert(
                        "created_at".to_string(),
                        invoice
                            .get("created_at")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    invoice_result.insert(
                        "expiration_date".to_string(),
                        invoice
                            .get("expiration_date")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    invoice_result.insert(
                        "pay_url".to_string(),
                        invoice
                            .get("pay_url")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    );
                    Some(invoice_result)
                } else {
                    error!("⚠️ Ошибка: отсутствует ключ 'result' в ответе");
                    error!("Full JSON Response: {:?}", json);
                    None
                }
            }
            Err(e) => {
                error!("Ошибка парсинга JSON ответа: {}", e);
                None
            }
        },
        Err(e) => {
            error!("Ошибка при запросе к CryptoBot API: {}", e);

            if let Some(status_code) = e.status() {
                error!("Error status code: {}", status_code);
            } else {
                error!("Error: {}", e);
            }
            None
        }
    }
}

pub async fn get_invoices(invoice_id: String) -> Option<HashMap<String, String>> {
    let client = Client::new();
    let url = "https://pay.crypt.bot/api/getInvoices".to_string(); //https://pay.crypt.bot/api | test: https://testnet-pay.crypt.bot/api/createInvoice
    let mut params = HashMap::new();
    params.insert("invoice_ids", invoice_id.clone());

    match client
        .get(&url)
        .header("Crypto-Pay-API-Token", constants::CRYPTOBOT_TOKEN)
        .query(&params)
        .send()
        .await
    {
        Ok(response) => match response.json::<Value>().await {
            Ok(json) => {
                // info!("Полученный JSON: {:?}", json);
                let mut invoice_result = HashMap::new();

                if let Some(result) = json.get("result") {
                    if let Some(items) = result.get("items").and_then(Value::as_array) {
                        for item in items {
                            if let Some(status) = item.get("status").and_then(Value::as_str) {
                                invoice_result.insert("status".to_string(), status.to_string());
                            }
                            if let Some(status) = item.get("invoice_id").and_then(Value::as_str) {
                                invoice_result.insert("invoice_id".to_string(), status.to_string());
                            }
                        }
                    }
                }

                if !invoice_result.is_empty() {
                    Some(invoice_result)
                } else {
                    None
                }
            }
            Err(e) => {
                error!("Ошибка парсинга JSON ответа: {}", e);
                None
            }
        },
        Err(e) => {
            error!("Ошибка при запросе к API: {}", e);
            None
        }
    }
}

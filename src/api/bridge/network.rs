use reqwest::cookie::Jar;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::{Client, Error};
use serde_json::Value;
use std::collections::HashMap;
use tracing::{error, info};

use crate::config::CONFIG;

pub async fn xray_login(
    server_info: Option<HashMap<String, String>>,
) -> Option<HashMap<String, String>> {
    let server_info_unpacked = server_info?;

    let client = Client::new();
    let webpath = server_info_unpacked.get("web_path")?.clone();
    let endpoint = server_info_unpacked.get("web_path")?.clone();
    let username = server_info_unpacked.get("web_user")?.clone();
    let password = server_info_unpacked.get("web_pass")?.clone();

    let mut auth_data = HashMap::new();
    auth_data.insert("username", username.to_string());
    auth_data.insert("password", password.to_string());

    let url = format!("{}{}", webpath, endpoint);

    match client.post(&url).json(&auth_data).send().await {
        Ok(response) => {
            info!("Логин запрос завершён с кодом: {}", response.status());

            if response.status().is_success() {
                if let Some(cookie) = response.headers().get("set-cookie") {
                    let session_cookie = cookie.to_str().ok()?;

                    let mut headers = HashMap::new();
                    headers.insert("Accept".to_string(), "application/json".to_string());
                    headers.insert("Content-Type".to_string(), "application/json".to_string());
                    headers.insert("Cookie".to_string(), session_cookie.to_string());

                    info!("Логин успешен для пользователя: {}", username);
                    return Some(headers);
                } else {
                    error!("Куки '3x-ui' не найдены в ответе");
                    return None;
                }
            } else {
                error!("Запрос не успешен, статус: {}", response.status());
                return None;
            }
        }
        Err(e) => {
            error!("Ошибка при логине для пользователя {}: {}", username, e);
            return None;
        }
    }
}

pub async fn get_crypto_price(crypto: &str) -> Result<f64, String> {
    let url = "https://api.coingecko.com/api/v3/simple/price?ids=bitcoin,litecoin,the-open-network&vs_currencies=usd";
    let client = Client::new();

    match client.get(url).send().await {
        Ok(response) => match response.json::<Value>().await {
            Ok(json) => {
                if let Some(crypto_data) = json.get(crypto) {
                    if let Some(price) = crypto_data.get("usd").and_then(|usd| usd.as_f64()) {
                        return Ok(price);
                    } else {
                        Err(format!("No 'usd' field found for {}", crypto))
                    }
                } else {
                    Err(format!("No data found for {}", crypto))
                }
            }
            Err(_) => Err("Failed to parse JSON response".to_string()),
        },
        Err(_) => Err("Failed to fetch data".to_string()),
    }
}

fn round_to_precision(value: f64, precision: usize) -> f64 {
    let factor = 10f64.powi(precision as i32);
    (value * factor).round() / factor
}

pub async fn calculate_subscription_prices(crypto_type: &str, one_month_usd: f64, six_month_usd: f64, twelve_month_usd: f64) -> Result<HashMap<String, f64>, String> {

    match get_crypto_price(crypto_type).await {
        Ok(crypto_price) => {
            let mut prices = HashMap::new();

            if crypto_type == "bitcoin" {
                prices.insert("one_month_crypto".to_string(),round_to_precision(one_month_usd / crypto_price, 5));
                prices.insert("six_month_crypto".to_string(), round_to_precision(six_month_usd / crypto_price, 5));
                prices.insert("twelve_month_crypto".to_string(), round_to_precision(twelve_month_usd / crypto_price, 5));
            } else if crypto_type == "litecoin" {
                prices.insert("one_month_crypto".to_string(),round_to_precision(one_month_usd / crypto_price, 5));
                prices.insert("six_month_crypto".to_string(), round_to_precision(six_month_usd / crypto_price, 5));
                prices.insert("twelve_month_crypto".to_string(), round_to_precision(twelve_month_usd / crypto_price, 5));
            } else if crypto_type == "the-open-network" {
                prices.insert("one_month_crypto".to_string(),round_to_precision(one_month_usd / crypto_price, 5));
                prices.insert("six_month_crypto".to_string(), round_to_precision(six_month_usd / crypto_price, 5));
                prices.insert("twelve_month_crypto".to_string(), round_to_precision(twelve_month_usd / crypto_price, 5));
            }

            Ok(prices)
        }
        Err(e) => Err(e),
    }
}

pub async fn cryptobot_create_invoice(
    asset: String,
    amount: String,
    description: String,
) -> Option<HashMap<String, String>> {
    let cryptobot_token = CONFIG.cryptobot_token.clone();
    let client = Client::new();
    let url = "https://testnet-pay.crypt.bot/api/createInvoice".to_string(); //https://pay.crypt.bot/api

    let mut params = HashMap::new();
    params.insert("asset", asset);
    params.insert("amount", amount);
    params.insert("description", description);
    params.insert("expires_in", "300".to_string()); // 5 минут

    match client
        .post(&url)
        .header("Content-Type", "application/json")  // Добавляем заголовок Content-Type
        .header("Crypto-Pay-API-Token", cryptobot_token)
        .query(&params)
        .send()
        .await
    {
        Ok(response) => {
            match response.json::<Value>().await {
                Ok(json) => {
                    if let Some(invoice) = json.get("result") {
                        let mut invoice_result = HashMap::new();
                        if let Some(invoice_id) = invoice.get("invoice_id").and_then(Value::as_i64) {
                            invoice_result.insert(
                                "invoice_id".to_string(),
                                invoice_id.to_string(),
                            );
                        } else {
                            invoice_result.insert(
                                "invoice_id".to_string(),
                                "".to_string(),
                            );
                        }
                        invoice_result.insert(
                            "hash".to_string(),
                            invoice.get("hash").and_then(Value::as_str).unwrap_or("").to_string(),
                        );
                        invoice_result.insert(
                            "currency_type".to_string(),
                            invoice.get("currency_type").and_then(Value::as_str).unwrap_or("").to_string(),
                        );
                        invoice_result.insert(
                            "asset".to_string(),
                            invoice.get("asset").and_then(Value::as_str).unwrap_or("").to_string(),
                        );
                        invoice_result.insert(
                            "amount".to_string(),
                            invoice.get("amount").and_then(Value::as_str).unwrap_or("").to_string(),
                        );
                        invoice_result.insert(
                            "description".to_string(),
                            invoice.get("description").and_then(Value::as_str).unwrap_or("").to_string(),
                        );
                        invoice_result.insert(
                            "status".to_string(),
                            invoice.get("status").and_then(Value::as_str).unwrap_or("").to_string(),
                        );
                        invoice_result.insert(
                            "created_at".to_string(),
                            invoice.get("created_at").and_then(Value::as_str).unwrap_or("").to_string(),
                        );
                        invoice_result.insert(
                            "expiration_date".to_string(),
                            invoice.get("expiration_date").and_then(Value::as_str).unwrap_or("").to_string(),
                        );
                        invoice_result.insert(
                            "pay_url".to_string(),
                            invoice.get("pay_url").and_then(Value::as_str).unwrap_or("").to_string(),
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
            }
        }
        Err(e) => {
            error!("Ошибка при запросе к CryptoBot API: {}", e);
            // Выводим текст ошибки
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
    let url = "https://testnet-pay.crypt.bot/api/getInvoices".to_string();
    let mut params = HashMap::new();
    params.insert("invoice_ids", invoice_id.clone());

    match client
        .get(&url)
        .header("Crypto-Pay-API-Token", CONFIG.cryptobot_token.clone())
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
                            // Здесь можно добавить другие ключи, если нужно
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
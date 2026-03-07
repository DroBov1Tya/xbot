use anyhow::{Error, Result, anyhow};
use reqwest::Client;
use serde_json::Value;
use std::collections::HashMap;
use tracing::error;

use crate::constants;

#[derive(Debug)]
pub struct Invoice {
    pub invoice_id: String,
    pub hash: String,
    pub currency_type: String,
    pub asset: String,
    pub amount: String,
    pub description: String,
    pub status: String,
    pub created_at: String,
    pub expiration_date: String,
    pub pay_url: String,
}

pub async fn create_invoice(asset: String, amount: String, description: String) -> Result<Invoice> {
    let client = Client::new();
    let url = format!("{}/api/createInvoice", constants::CRYPTOBOT_URL).to_string();

    let mut params = HashMap::new();
    params.insert("asset", asset);
    params.insert("amount", amount);
    params.insert("description", description);
    params.insert("expires_in", "300".to_string());

    let json: Value = client
        .post(url)
        .header("Content-Type", "application/json")
        .header("Crypto-Pay-API-Token", constants::CRYPTOBOT_TOKEN)
        .query(&params)
        .send()
        .await?
        .json()
        .await?;

    let result = json
        .get("result")
        .ok_or_else(|| anyhow!("Missing 'result' in CryptoBot response: {:?}", json))?;

    Ok(Invoice {
        invoice_id: extract_str(result, "invoice_id"),
        hash: extract_str(result, "hash"),
        currency_type: extract_str(result, "currency_type"),
        asset: extract_str(result, "asset"),
        amount: extract_str(result, "amount"),
        description: extract_str(result, "description"),
        status: extract_str(result, "status"),
        created_at: extract_str(result, "created_at"),
        expiration_date: extract_str(result, "expiration_date"),
        pay_url: extract_str(result, "pay_url"),
    })
}

pub async fn get_invoice_status(invoice_id: &str) -> Result<String> {
    let client = Client::new();
    let url = "https://pay.crypt.bot/api/getInvoices";

    let json: Value = client
        .get(url)
        .header("Crypto-Pay-API-Token", constants::CRYPTOBOT_TOKEN)
        .query(&[("invoice_ids", invoice_id)])
        .send()
        .await?
        .json()
        .await?;

    let status = json
        .pointer("/result/items/0/status")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("Missing status in getInvoices response"))?
        .to_string();

    Ok(status)
}

fn extract_str(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

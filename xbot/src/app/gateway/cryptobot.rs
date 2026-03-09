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
    let url = format!("{}/api/createInvoice", constants::cfg().cryptobot_token);

    let payload = serde_json::json!({
        "asset":       asset,
        "amount":      amount,
        "description": description,
        "expires_in":  300,
    });

    let resp = client
        .post(&url)
        .header(
            "Crypto-Pay-API-Token",
            constants::cfg().cryptobot_token.clone(),
        )
        .json(&payload)
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;

    tracing::debug!("CryptoBot response: status={}, body={}", status, body);

    let json: Value = serde_json::from_str(&body)
        .map_err(|e| anyhow!("Failed to parse CryptoBot response: {}\nBody: {}", e, body))?;

    let ok = json.get("ok").and_then(Value::as_bool).unwrap_or(false);
    if !ok {
        let error_msg = json
            .get("error")
            .and_then(|e| e.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("unknown error");
        return Err(anyhow!(
            "CryptoBot API error (HTTP {}): {}",
            status,
            error_msg
        ));
    }

    let result = json
        .get("result")
        .ok_or_else(|| anyhow!("Missing 'result' in CryptoBot response: {}", body))?;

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
    let url = format!("{}/api/getInvoices", constants::cfg().cryptobot_token);

    let json: Value = client
        .get(url)
        .header(
            "Crypto-Pay-API-Token",
            constants::cfg().cryptobot_token.clone(),
        )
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
    match value.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        Some(v) => v.to_string().trim_matches('"').to_string(),
        None => String::new(),
    }
}

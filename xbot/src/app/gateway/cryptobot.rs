use anyhow::{Context, Result, anyhow, bail};
use reqwest::Client;
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::json;

use crate::config::Secret;

/// Invoices expire after this many seconds if unpaid.
const INVOICE_TTL_SECS: u32 = 300;

/// getInvoices accepts at most this many ids per call.
const MAX_IDS_PER_CALL: usize = 100;

// ─── DTOs ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
struct Envelope<T> {
    ok: bool,
    result: Option<T>,
    error: Option<ApiError>,
}

#[derive(Debug, Deserialize)]
struct ApiError {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Invoice {
    pub invoice_id: i64,
    pub status: String,
    #[serde(default)]
    pub pay_url: Option<String>,
    #[serde(default)]
    pub bot_invoice_url: Option<String>,
    #[serde(default)]
    pub expiration_date: Option<String>,
}

impl Invoice {
    /// `pay_url` is deprecated in favour of `bot_invoice_url`; accept either.
    pub fn payment_url(&self) -> Option<&str> {
        self.bot_invoice_url.as_deref().or(self.pay_url.as_deref())
    }
}

#[derive(Debug, Deserialize)]
struct ExchangeRate {
    is_valid: bool,
    source: String,
    target: String,
    rate: String,
}

#[derive(Debug, Deserialize)]
struct InvoiceList {
    items: Vec<Invoice>,
}

// ─── Client ───────────────────────────────────────────────────────────────────

pub struct CryptoBotClient {
    http: Client,
    base_url: String,
    token: Secret,
}

impl CryptoBotClient {
    pub fn new(http: Client, base_url: &url::Url, token: Secret) -> Self {
        Self {
            http,
            base_url: base_url.as_str().trim_end_matches('/').to_string(),
            token,
        }
    }

    async fn call<T: for<'de> Deserialize<'de>>(
        &self,
        request: reqwest::RequestBuilder,
        method: &'static str,
    ) -> Result<T> {
        let resp = request
            .header("Crypto-Pay-API-Token", self.token.expose())
            .send()
            .await
            .with_context(|| format!("cryptobot: {method}"))?;

        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        let envelope: Envelope<T> = serde_json::from_str(&body)
            .with_context(|| format!("cryptobot: {method} [{status}] unexpected body"))?;

        if !envelope.ok {
            let name = envelope
                .error
                .and_then(|e| e.name)
                .unwrap_or_else(|| "unknown error".into());
            bail!("cryptobot: {method} [{status}] {name}");
        }

        envelope
            .result
            .ok_or_else(|| anyhow!("cryptobot: {method} returned no result"))
    }

    pub async fn create_invoice(
        &self,
        asset: &str,
        amount: Decimal,
        description: &str,
    ) -> Result<Invoice> {
        let payload = json!({
            "asset": asset,
            "amount": amount.to_string(),
            "description": description,
            "expires_in": INVOICE_TTL_SECS,
        });

        let request = self
            .http
            .post(format!("{}/api/createInvoice", self.base_url))
            .json(&payload);

        self.call(request, "createInvoice").await
    }

    /// Statuses of the given invoices, fetched in batches.
    pub async fn invoice_statuses(&self, ids: &[i64]) -> Result<Vec<(i64, String)>> {
        let mut statuses = Vec::with_capacity(ids.len());

        for chunk in ids.chunks(MAX_IDS_PER_CALL) {
            let joined = chunk
                .iter()
                .map(i64::to_string)
                .collect::<Vec<_>>()
                .join(",");
            let request = self
                .http
                .get(format!("{}/api/getInvoices", self.base_url))
                .query(&[("invoice_ids", joined.as_str()), ("count", "1000")]);

            let list: InvoiceList = self.call(request, "getInvoices").await?;
            statuses.extend(list.items.into_iter().map(|i| (i.invoice_id, i.status)));
        }

        Ok(statuses)
    }

    /// USD price of each asset, as CryptoBot itself prices it.
    pub async fn usd_rates(&self) -> Result<Vec<(String, Decimal)>> {
        let request = self
            .http
            .get(format!("{}/api/getExchangeRates", self.base_url));
        let rates: Vec<ExchangeRate> = self.call(request, "getExchangeRates").await?;

        Ok(rates
            .into_iter()
            .filter(|r| r.is_valid && r.target == "USD")
            .filter_map(|r| {
                let rate: Decimal = r.rate.parse().ok()?;
                (rate > Decimal::ZERO).then_some((r.source, rate))
            })
            .collect())
    }
}

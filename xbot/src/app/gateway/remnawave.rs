use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};

/// Remnawave error code for "User username already exists".
const USERNAME_EXISTS: &str = "A019";

// ─── DTOs ─────────────────────────────────────────────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserPayload {
    pub username: String,
    pub expire_at: DateTime<Utc>,
    pub traffic_limit_bytes: i64,
    pub hwid_device_limit: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_user_inbounds: Option<Vec<String>>,
    #[serde(
        rename = "activeInternalSquads",
        skip_serializing_if = "Option::is_none"
    )]
    pub internal_squad_uuids: Option<Vec<String>>,
}

/// The panel identifies the user by exactly one field; `username` is stable (`tg_<id>`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserPayload {
    pub username: String,
    pub expire_at: DateTime<Utc>,
    /// `None` keeps the current limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traffic_limit_bytes: Option<i64>,
    pub status: String,
    #[serde(
        rename = "activeInternalSquads",
        skip_serializing_if = "Option::is_none"
    )]
    pub active_internal_squads: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemnaUser {
    pub id: i64,
    pub short_uuid: String,
    pub username: String,
    pub expire_at: DateTime<Utc>,
    pub subscription_url: String,
}

#[derive(Deserialize)]
struct RemnaResponse<T> {
    response: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RemnaError {
    error_code: Option<String>,
}

// ─── Client ───────────────────────────────────────────────────────────────────

pub struct RemnaClient {
    http: Client,
    base_url: String,
    token: String,
}

impl RemnaClient {
    pub fn new(base_url: impl Into<String>, token: impl Into<String>) -> Result<Self> {
        Ok(Self {
            http: Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .build()
                .context("remnawave: build http client")?,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token: token.into(),
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn auth(&self) -> String {
        format!("Bearer {}", self.token)
    }

    async fn parse<T: for<'de> Deserialize<'de>>(
        resp: reqwest::Response,
        ctx: &'static str,
    ) -> Result<T> {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();

        if !status.is_success() {
            bail!("{ctx} failed [{status}]: {body}");
        }

        Ok(serde_json::from_str::<RemnaResponse<T>>(&body)
            .with_context(|| format!("{ctx} deserialize failed, body={body}"))?
            .response)
    }

    /// Creates a panel user. Returns `None` when the username is already taken.
    pub async fn create_user(&self, payload: CreateUserPayload) -> Result<Option<RemnaUser>> {
        let resp = self
            .http
            .post(self.url("/api/users"))
            .header("Authorization", self.auth())
            .json(&payload)
            .send()
            .await
            .context("remnawave: create_user")?;

        if resp.status() == reqwest::StatusCode::BAD_REQUEST {
            let body = resp.text().await.unwrap_or_default();
            let code = serde_json::from_str::<RemnaError>(&body)
                .ok()
                .and_then(|e| e.error_code);
            if code.as_deref() == Some(USERNAME_EXISTS)
                || body.contains("User username already exists")
            {
                return Ok(None);
            }
            bail!("remnawave: create_user failed [400]: {body}");
        }

        Self::parse(resp, "remnawave: create_user").await.map(Some)
    }

    pub async fn update_user(&self, payload: UpdateUserPayload) -> Result<RemnaUser> {
        let resp = self
            .http
            .patch(self.url("/api/users"))
            .header("Authorization", self.auth())
            .json(&payload)
            .send()
            .await
            .context("remnawave: update_user")?;

        Self::parse(resp, "remnawave: update_user").await
    }

    pub async fn reset_user_traffic(&self, user_id: i64) -> Result<()> {
        let resp = self
            .http
            .post(self.url(&format!("/api/users/{user_id}/actions/reset-traffic")))
            .header("Authorization", self.auth())
            .send()
            .await
            .context("remnawave: reset_user_traffic")?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            bail!("reset_user_traffic failed [{status}]: {body}");
        }
        Ok(())
    }
}

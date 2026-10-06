use anyhow::{Context, Result, bail};
use chrono::{DateTime, Utc};
use reqwest::Client;
use serde::{Deserialize, Serialize};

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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserPayload {
    pub uuid: String,
    pub username: String,
    pub expire_at: DateTime<Utc>,
    pub traffic_limit_bytes: i64,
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
    pub status: String,
    pub traffic_limit_bytes: i64,
    pub traffic_limit_strategy: String,
    pub expire_at: DateTime<Utc>,
    pub subscription_url: String,
    #[serde(rename = "userTraffic")]
    pub user_traffic: RemnaUserTraffic,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemnaUserTraffic {
    pub used_traffic_bytes: i64,
    pub lifetime_used_traffic_bytes: i64,
}

#[derive(Deserialize)]
struct RemnaResponse<T> {
    response: T,
}

// ─── Client ───────────────────────────────────────────────────────────────────

pub struct RemnaClient {
    http: Client,
    base_url: String,
    token: String,
}

impl RemnaClient {
    pub fn new(base_url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            http: Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .build()
                .unwrap(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            token: token.into(),
        }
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

    pub async fn create_user(&self, payload: CreateUserPayload) -> Result<RemnaUser> {
        let resp = self
            .http
            .post(self.url("/api/users"))
            .header("Authorization", self.auth())
            .json(&payload)
            .send()
            .await
            .context("remnawave: create_user")?;

        Self::parse(resp, "remnawave: create_user").await
    }

    pub async fn update_user(
        &self,
        uuid: &str,
        payload: UpdateUserPayload,
        reset_traffic: bool,
    ) -> Result<RemnaUser> {
        let resp = self
            .http
            .patch(self.url("/api/users"))
            .header("Authorization", self.auth())
            .json(&payload)
            .send()
            .await
            .context("remnawave: update_user")?;

        let user = Self::parse(resp, "remnawave: update_user").await?;

        if reset_traffic {
            if let Err(e) = self.reset_user_traffic(uuid).await {
                tracing::error!("Failed to reset traffic for user {}: {:?}", uuid, e);
            }
        }

        Ok(user)
    }

    pub async fn get_user_by_username(&self, username: &str) -> Result<RemnaUser> {
        let resp = self
            .http
            .get(self.url(&format!("/api/users/by-username/{username}")))
            .header("Authorization", self.auth())
            .send()
            .await
            .context("remnawave: get_user_by_username")?;

        Self::parse(resp, "remnawave: get_user_by_username").await
    }

    pub async fn delete_user(&self, uuid: &str) -> Result<()> {
        let resp = self
            .http
            .delete(self.url(&format!("/api/users/{uuid}")))
            .header("Authorization", self.auth())
            .send()
            .await
            .context("remnawave: delete_user")?;

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            bail!("delete_user failed [{status}]: {body}");
        }

        Ok(())
    }

    pub async fn reset_user_traffic(&self, uuid: &str) -> Result<()> {
        let resp = self
            .http
            .post(self.url(&format!("/api/users/{uuid}/reset-traffic")))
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

use anyhow::{Result, bail};
use chrono::{DateTime, Duration, Utc};
use sqlx::PgPool;
use tracing::info;

use crate::app::database::user as db;
use crate::app::gateway::remnawave::{CreateUserPayload, RemnaClient, UpdateUserPayload};
use crate::constants;

pub struct ActivationResult {
    pub subscription_url: String,
    pub rw_uuid: String,
    pub rw_username: String,
    pub expire_at: DateTime<Utc>,
}

fn remna() -> RemnaClient {
    RemnaClient::new(
        constants::cfg().remnawave_url.clone(),
        constants::cfg().remnawave_token.clone(),
    )
}

fn squads() -> Option<Vec<String>> {
    let raw = constants::cfg().remnawave_squad_uuids.trim();
    if raw.is_empty() {
        None
    } else {
        Some(raw.split(',').map(|s| s.trim().to_string()).collect())
    }
}

pub async fn activate_trial(tg_id: i64, pool: &PgPool) -> Result<ActivationResult> {
    if db::get_trial_used(tg_id, pool).await? {
        bail!("trial_already_used");
    }

    let remna = remna();
    let rw_username = format!("tg_{}", tg_id);
    let expire_at = Utc::now() + Duration::days(constants::cfg().trial_days);

    let rw_user = match remna
        .create_user(CreateUserPayload {
            username: rw_username,
            expire_at,
            traffic_limit_bytes: constants::cfg().remnawave_trial_traffic_limit,
            hwid_device_limit: 3,
            active_user_inbounds: None,
            internal_squad_uuids: squads(),
        })
        .await
    {
        Ok(u) => u,
        Err(e) => {
            if e.to_string().contains("User username already exists") {
                bail!("trial_already_used");
            }
            return Err(e);
        }
    };

    db::upsert_subscription(
        tg_id,
        &rw_user.uuid,
        &rw_user.username,
        &rw_user.subscription_url,
        None,
        expire_at,
        pool,
    )
    .await?;
    db::set_trial_used(tg_id, pool).await?;

    Ok(ActivationResult {
        subscription_url: rw_user.subscription_url,
        rw_uuid: rw_user.uuid,
        rw_username: rw_user.username,
        expire_at,
    })
}

pub async fn activate_paid(
    tg_id: i64,
    duration_days: i64,
    plan_id: Option<i32>,
    pool: &PgPool,
) -> Result<ActivationResult> {
    let remna = remna();
    let rw_username = format!("tg_{}", tg_id);
    let now = Utc::now();

    let current_sub = db::get_sub_for_update(tg_id, pool).await?;

    let expire_at = match current_sub {
        Some((_, current_expire)) if current_expire > now => {
            current_expire + Duration::days(duration_days)
        }
        _ => now + Duration::days(duration_days),
    };

    let rw_user = match remna
        .create_user(CreateUserPayload {
            username: rw_username.clone(),
            expire_at,
            traffic_limit_bytes: constants::cfg().remnawave_traffic_limit,
            hwid_device_limit: 3,
            active_user_inbounds: None,
            internal_squad_uuids: squads(),
        })
        .await
    {
        Ok(u) => u,
        Err(e) => {
            if e.to_string().contains("User username already exists") {
                if let Some((uuid, _)) = current_sub {
                    remna
                        .update_user(
                            &uuid.to_string(),
                            UpdateUserPayload {
                                uuid: uuid.to_string(),
                                expire_at,
                                status: "ACTIVE".into(),
                                traffic_limit_bytes: constants::cfg().remnawave_traffic_limit,
                                active_internal_squads: squads(),
                            },
                        )
                        .await?
                } else {
                    bail!("User exists in panel but rw_uuid is missing in database");
                }
            } else {
                return Err(e);
            }
        }
    };

    db::upsert_subscription(
        tg_id,
        &rw_user.uuid,
        &rw_user.username,
        &rw_user.subscription_url,
        plan_id,
        expire_at,
        pool,
    )
    .await?;

    info!(
        "subscription activated tg_id={} days={} expire={}",
        tg_id,
        duration_days,
        expire_at.format("%d.%m.%Y")
    );

    Ok(ActivationResult {
        subscription_url: rw_user.subscription_url,
        rw_uuid: rw_user.uuid,
        rw_username: rw_user.username,
        expire_at,
    })
}

use anyhow::{Context, Result, bail};
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use sqlx::PgPool;
use tracing::{error, info};

use crate::app::database::{bot as db_bot, referrals, user as db};
use crate::app::gateway::remnawave::{CreateUserPayload, RemnaClient, UpdateUserPayload};
use crate::config;
use crate::config::cfg;

pub struct ActivationResult {
    pub subscription_url: String,
    pub rw_uuid: String,
    pub rw_username: String,
    pub expire_at: DateTime<Utc>,
    pub referrer_tg_id: Option<i64>,
}

fn remna() -> RemnaClient {
    RemnaClient::new(
        config::cfg().remnawave_url.clone(),
        config::cfg().remnawave_token.clone(),
    )
}

fn squads() -> Option<Vec<String>> {
    let raw = config::cfg().remnawave_squad_uuids.trim();
    if raw.is_empty() {
        None
    } else {
        Some(raw.split(',').map(|s| s.trim().to_string()).collect())
    }
}

// ─── Trial ────────────────────────────────────────────────────────────────────

pub async fn activate_trial(tg_id: i64, pool: &PgPool) -> Result<ActivationResult> {
    if db::get_trial_used(tg_id, pool).await? {
        bail!("trial_already_used");
    }

    let remna = remna();
    let rw_username = format!("tg_{}", tg_id);
    let expire_at = Utc::now() + Duration::days(config::cfg().trial_days);

    let rw_user = match remna
        .create_user(CreateUserPayload {
            username: rw_username,
            expire_at,
            traffic_limit_bytes: config::cfg().remnawave_trial_traffic_limit,
            hwid_device_limit: config::cfg().device_limit,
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
        &rw_user.short_uuid,
        &rw_user.username,
        &rw_user.subscription_url,
        None,
        expire_at,
        pool,
    )
    .await?;

    db::set_trial_used(tg_id, pool).await?;

    info!("✅ Триал активирован, tg_id={}", tg_id);

    Ok(ActivationResult {
        subscription_url: rw_user.subscription_url,
        rw_uuid: rw_user.short_uuid,
        rw_username: rw_user.username,
        expire_at,
        referrer_tg_id: None,
    })
}

// ─── Paid ─────────────────────────────────────────────────────────────────────

pub async fn activate_paid(
    tg_id: i64,
    duration_days: i64,
    traffic_bytes: i64,
    plan_id: Option<i32>,
    bot_uuid: String,
    payment_amount: Decimal,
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
            traffic_limit_bytes: traffic_bytes,
            hwid_device_limit: config::cfg().device_limit,
            active_user_inbounds: None,
            internal_squad_uuids: squads(),
        })
        .await
    {
        Ok(u) => u,
        Err(e) if e.to_string().contains("User username already exists") => {
            let uuid = match current_sub {
                Some((uuid, _)) => uuid.to_string(),
                None => {
                    remna
                        .get_user_by_username(&rw_username)
                        .await
                        .context("Пользователь есть в панели, но не найден по username")?
                        .short_uuid
                }
            };

            remna
                .update_user(
                    &uuid,
                    UpdateUserPayload {
                        uuid: uuid.clone(),
                        username: rw_username.clone(),
                        expire_at,
                        status: "ACTIVE".into(),
                        traffic_limit_bytes: config::cfg().remnawave_traffic_limit,
                        active_internal_squads: squads(),
                    },
                    true,
                )
                .await?
        }
        Err(e) => return Err(e),
    };

    db::upsert_subscription(
        tg_id,
        &rw_user.short_uuid,
        &rw_user.username,
        &rw_user.subscription_url,
        plan_id,
        expire_at,
        pool,
    )
    .await?;

    info!(
        "✅ Подписка активирована, tg_id={} дней={} до={}",
        tg_id,
        duration_days,
        expire_at.format("%d.%m.%Y")
    );

    let referrer_tg_id = if plan_id.is_some() {
        apply_referral_bonus(tg_id, pool).await
    } else {
        None
    };

    if plan_id.is_some() {
        if let Some(ref_uuid) = referrals::get_referrer_uuid(tg_id, pool).await {
            let ref_bonus =
                payment_amount * Decimal::from(cfg().referal_pct) / Decimal::from(100u32);

            if let Err(e) = db::add_balance(&ref_uuid, ref_bonus, pool).await {
                error!(
                    "❌ referral balance tg_id={} ref_uuid={} err={}",
                    tg_id, ref_uuid, e
                );
            } else {
                info!("💸 Реферальный бонус uuid={} +{}", ref_uuid, ref_bonus);
            }
        }

        if let Some(owner) = db_bot::get_owner_info(bot_uuid.as_str(), pool).await {
            let owner_bonus =
                payment_amount * Decimal::from(owner.owner_pct as u32) / Decimal::from(100u32);

            if let Err(e) = db::add_balance(&owner.owner_uuid, owner_bonus, pool).await {
                error!(
                    "❌ owner balance bot_uuid={} owner_uuid={} err={}",
                    bot_uuid, owner.owner_uuid, e
                );
            } else {
                info!(
                    "💸 Баланс владельца бота uuid={} +{} ({}%)",
                    owner.owner_uuid, owner_bonus, owner.owner_pct
                );
            }
        }
    }

    Ok(ActivationResult {
        subscription_url: rw_user.subscription_url,
        rw_uuid: rw_user.short_uuid,
        rw_username: rw_user.username,
        expire_at,
        referrer_tg_id,
    })
}

pub async fn activate_free(
    tg_id: i64,
    duration_days: i64,
    traffic_bytes: i64,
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
            traffic_limit_bytes: traffic_bytes,
            hwid_device_limit: config::cfg().device_limit,
            active_user_inbounds: None,
            internal_squad_uuids: squads(),
        })
        .await
    {
        Ok(u) => u,
        Err(e) if e.to_string().contains("User username already exists") => {
            let uuid = match current_sub {
                Some((uuid, _)) => uuid.to_string(),
                None => {
                    remna
                        .get_user_by_username(&rw_username)
                        .await
                        .context("Пользователь есть в панели, но не найден по username")?
                        .short_uuid
                }
            };

            remna
                .update_user(
                    &uuid,
                    UpdateUserPayload {
                        uuid: uuid.clone(),
                        username: rw_username.clone(),
                        expire_at,
                        status: "ACTIVE".into(),
                        traffic_limit_bytes: config::cfg().remnawave_traffic_limit,
                        active_internal_squads: squads(),
                    },
                    true,
                )
                .await?
        }
        Err(e) => return Err(e),
    };

    db::upsert_subscription(
        tg_id,
        &rw_user.short_uuid,
        &rw_user.username,
        &rw_user.subscription_url,
        plan_id,
        expire_at,
        pool,
    )
    .await?;

    info!(
        "✅ Подписка активирована (free), tg_id={} дней={} до={}",
        tg_id,
        duration_days,
        expire_at.format("%d.%m.%Y")
    );

    Ok(ActivationResult {
        subscription_url: rw_user.subscription_url,
        rw_uuid: rw_user.short_uuid,
        rw_username: rw_user.username,
        expire_at,
        referrer_tg_id: None,
    })
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

async fn apply_referral_bonus(tg_id: i64, pool: &PgPool) -> Option<i64> {
    let referrer_tg_id = match referrals::activate_referral(tg_id, pool).await {
        Ok(Some(id)) => id,
        Ok(None) => return None,
        Err(e) => {
            error!("❌ activate_referral tg_id={} err={}", tg_id, e);
            return None;
        }
    };

    let bonus = config::cfg().referral_bonus_days as i64;
    let remna = remna();
    let now = Utc::now();

    let current_sub = match db::get_sub_for_update(referrer_tg_id, pool).await {
        Ok(s) => s,
        Err(e) => {
            error!(
                "❌ get_sub_for_update referrer={} err={}",
                referrer_tg_id, e
            );
            return Some(referrer_tg_id);
        }
    };

    let expire_at = match current_sub {
        Some((_, current_expire)) if current_expire > now => current_expire + Duration::days(bonus),
        _ => now + Duration::days(bonus),
    };

    if let Some((uuid, _)) = db::get_sub_for_update(referrer_tg_id, pool)
        .await
        .ok()
        .flatten()
    {
        let _ = remna
            .update_user(
                &uuid.to_string(),
                UpdateUserPayload {
                    uuid: uuid.to_string(),
                    username: format!("tg_{}", referrer_tg_id),
                    expire_at,
                    status: "ACTIVE".into(),
                    traffic_limit_bytes: config::cfg().remnawave_traffic_limit,
                    active_internal_squads: squads(),
                },
                true,
            )
            .await
            .map_err(|e| {
                error!(
                    "❌ Обновление панели рефереру tg_id={} err={}",
                    referrer_tg_id, e
                )
            });

        let rw_username = format!("tg_{}", referrer_tg_id);
        let sub_url = format!("{}/sub/{}", config::cfg().remnawave_url, rw_username);

        let _ = db::upsert_subscription(
            referrer_tg_id,
            &uuid.to_string(),
            &rw_username,
            &sub_url,
            None,
            expire_at,
            pool,
        )
        .await
        .map_err(|e| {
            error!(
                "❌ upsert_subscription referrer={} err={}",
                referrer_tg_id, e
            )
        });
    }

    info!(
        "🤝 Бонус начислен рефереру tg_id={} дней={}",
        referrer_tg_id, bonus
    );

    Some(referrer_tg_id)
}

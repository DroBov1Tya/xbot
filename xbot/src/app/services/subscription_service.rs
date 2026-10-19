use anyhow::{Result, bail};
use chrono::{DateTime, Duration, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use tracing::{error, info};

use crate::app::database::{bot as db_bot, invoices, referrals, user as db};
use crate::app::gateway::remnawave::{CreateUserPayload, RemnaClient, UpdateUserPayload};
use crate::config::cfg;

pub struct ActivationResult {
    pub subscription_url: String,
    pub expire_at: DateTime<Utc>,
    pub referrer_tg_id: Option<i64>,
}

fn remna() -> Result<RemnaClient> {
    RemnaClient::new(cfg().remnawave_url.clone(), cfg().remnawave_token.clone())
}

fn squads() -> Option<Vec<String>> {
    let raw = cfg().remnawave_squad_uuids.trim();
    if raw.is_empty() {
        None
    } else {
        Some(raw.split(',').map(|s| s.trim().to_string()).collect())
    }
}

fn panel_username(tg_id: i64) -> String {
    format!("tg_{}", tg_id)
}

/// New expiry: extends an active subscription, or starts from now for an expired one.
fn extended_expiry(current: Option<DateTime<Utc>>, now: DateTime<Utc>, days: i64) -> DateTime<Utc> {
    match current {
        Some(expire) if expire > now => expire + Duration::days(days),
        _ => now + Duration::days(days),
    }
}

// ─── Core ─────────────────────────────────────────────────────────────────────

/// Creates the panel user or extends the existing one by `days`, then stores the subscription.
/// Every paid, free and bonus activation goes through here.
///
/// `traffic_bytes = Some(..)` starts a new traffic period with that limit (a purchase);
/// `None` only adds days and leaves the current limit and usage alone (vouchers, bonuses).
async fn extend(
    tg_id: i64,
    days: i64,
    traffic_bytes: Option<i64>,
    plan_id: Option<i32>,
    pool: &PgPool,
) -> Result<ActivationResult> {
    let remna = remna()?;
    let username = panel_username(tg_id);

    let current = db::get_subscription_expiry(tg_id, pool).await?;
    let expire_at = extended_expiry(current, Utc::now(), days);

    let created = remna
        .create_user(CreateUserPayload {
            username: username.clone(),
            expire_at,
            traffic_limit_bytes: traffic_bytes.unwrap_or(cfg().remnawave_traffic_limit),
            hwid_device_limit: cfg().device_limit,
            active_user_inbounds: None,
            internal_squad_uuids: squads(),
        })
        .await?;

    let rw_user = match created {
        Some(user) => user,
        None => {
            let user = remna
                .update_user(UpdateUserPayload {
                    username,
                    expire_at,
                    traffic_limit_bytes: traffic_bytes,
                    status: "ACTIVE".into(),
                    active_internal_squads: squads(),
                })
                .await?;

            // A purchase starts a fresh traffic period; a failed reset must not lose the payment.
            if traffic_bytes.is_some()
                && let Err(e) = remna.reset_user_traffic(user.id).await
            {
                error!("❌ reset_user_traffic tg_id={} err={:#}", tg_id, e);
            }
            user
        }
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

    Ok(ActivationResult {
        subscription_url: rw_user.subscription_url,
        expire_at,
        referrer_tg_id: None,
    })
}

// ─── Trial ────────────────────────────────────────────────────────────────────

pub async fn activate_trial(tg_id: i64, pool: &PgPool) -> Result<ActivationResult> {
    if db::get_trial_used(tg_id, pool).await? {
        bail!("trial_already_used");
    }

    let remna = remna()?;
    let expire_at = Utc::now() + Duration::days(cfg().trial_days);

    let Some(rw_user) = remna
        .create_user(CreateUserPayload {
            username: panel_username(tg_id),
            expire_at,
            traffic_limit_bytes: cfg().remnawave_trial_traffic_limit,
            hwid_device_limit: cfg().device_limit,
            active_user_inbounds: None,
            internal_squad_uuids: squads(),
        })
        .await?
    else {
        // The panel already knows this user: a trial would overwrite a paid subscription.
        db::set_trial_used(tg_id, pool).await?;
        bail!("trial_already_used");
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
        expire_at,
        referrer_tg_id: None,
    })
}

// ─── Paid ─────────────────────────────────────────────────────────────────────

/// Activates a paid plan and pays out the referral and bot owner shares of `amount_usd`.
pub async fn activate_paid(
    tg_id: i64,
    duration_days: i64,
    traffic_bytes: i64,
    plan_id: i32,
    bot_uuid: &str,
    amount_usd: Decimal,
    pool: &PgPool,
) -> Result<ActivationResult> {
    let mut result = extend(
        tg_id,
        duration_days,
        Some(traffic_bytes),
        Some(plan_id),
        pool,
    )
    .await?;

    info!(
        "✅ Подписка активирована, tg_id={} дней={} до={}",
        tg_id,
        duration_days,
        result.expire_at.format("%d.%m.%Y")
    );

    result.referrer_tg_id = apply_referral_bonus(tg_id, pool).await;

    if let Err(e) = credit_shares(tg_id, bot_uuid, amount_usd, pool).await {
        error!(
            "❌ credit_shares tg_id={} bot_uuid={} err={:#}",
            tg_id, bot_uuid, e
        );
    }

    Ok(result)
}

/// Free days (vouchers) extend the subscription without touching its traffic.
pub async fn activate_free(
    tg_id: i64,
    duration_days: i64,
    pool: &PgPool,
) -> Result<ActivationResult> {
    let result = extend(tg_id, duration_days, None, None, pool).await?;

    info!(
        "✅ Подписка активирована (free), tg_id={} дней={} до={}",
        tg_id,
        duration_days,
        result.expire_at.format("%d.%m.%Y")
    );

    Ok(result)
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

/// Credits the referrer and the bot owner in one database transaction.
async fn credit_shares(
    tg_id: i64,
    bot_uuid: &str,
    amount_usd: Decimal,
    pool: &PgPool,
) -> Result<()> {
    let referrer = referrals::get_referrer(tg_id, pool).await?;
    let owner = db_bot::get_owner_info(bot_uuid, pool).await;

    let mut tx = pool.begin().await?;

    if let Some(referrer) = referrer {
        let share = amount_usd * Decimal::from(cfg().referal_pct) / Decimal::from(100);
        invoices::credit_balance(
            &mut tx,
            &referrer.uuid,
            bot_uuid,
            share,
            "referral_share",
            &format!("referee tg_id={}", tg_id),
        )
        .await?;
        info!("💸 Реферальный бонус uuid={} +{}", referrer.uuid, share);
    }

    if let Some(owner) = owner {
        let share = amount_usd * Decimal::from(owner.owner_pct) / Decimal::from(100);
        invoices::credit_balance(
            &mut tx,
            &owner.owner_uuid,
            bot_uuid,
            share,
            "owner_share",
            &format!("buyer tg_id={}", tg_id),
        )
        .await?;
        info!(
            "💸 Баланс владельца бота uuid={} +{} ({}%)",
            owner.owner_uuid, share, owner.owner_pct
        );
    }

    tx.commit().await?;
    Ok(())
}

/// Grants the referrer bonus days on the referee's first payment.
async fn apply_referral_bonus(tg_id: i64, pool: &PgPool) -> Option<i64> {
    let referrer_tg_id = match referrals::activate_referral(tg_id, pool).await {
        Ok(Some(id)) => id,
        Ok(None) => return None,
        Err(e) => {
            error!("❌ activate_referral tg_id={} err={}", tg_id, e);
            return None;
        }
    };

    let bonus = cfg().referral_bonus_days as i64;

    match extend(referrer_tg_id, bonus, None, None, pool).await {
        Ok(_) => {
            info!(
                "🤝 Бонус начислен рефереру tg_id={} дней={}",
                referrer_tg_id, bonus
            );
            Some(referrer_tg_id)
        }
        Err(e) => {
            error!(
                "❌ Бонус рефереру tg_id={} не начислен: {:#}",
                referrer_tg_id, e
            );
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn extends_active_subscription_from_its_expiry() {
        let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let current = now + Duration::days(5);
        assert_eq!(
            extended_expiry(Some(current), now, 30),
            current + Duration::days(30)
        );
    }

    #[test]
    fn expired_subscription_restarts_from_now() {
        let now = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let current = now - Duration::days(5);
        assert_eq!(
            extended_expiry(Some(current), now, 30),
            now + Duration::days(30)
        );
        assert_eq!(extended_expiry(None, now, 7), now + Duration::days(7));
    }
}

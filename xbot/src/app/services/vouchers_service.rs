use anyhow::{Context, Result};
use rand::Rng;
use rand::distr::Alphanumeric;
use tracing::info;

use super::subscription_service;
use crate::app::context::AppContext;
use crate::app::database::voucher;

const CODE_LEN: usize = 10;

/// 10 alphanumeric characters from the OS-seeded CSPRNG: ~59 bits, not guessable.
fn voucher_code() -> String {
    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(CODE_LEN)
        .map(char::from)
        .collect()
}

pub async fn create_voucher(ctx: &AppContext, days: i32) -> Result<String> {
    let code = voucher_code();
    voucher::create(&code, days, &ctx.pool)
        .await
        .with_context(|| format!("❌ Сохранение ваучера в БД, дней: {}", days))?;

    info!("✅ Ваучер создан, дней: {}", days);
    Ok(code)
}

pub enum Redeem {
    Activated(chrono::DateTime<chrono::Utc>),
    /// Unknown code.
    Invalid,
    /// Used up, expired, or already redeemed by this user.
    Unavailable,
}

/// Redeems a voucher atomically: the use is committed only together with the
/// extended subscription, and concurrent redemptions cannot exceed `max_uses`.
pub async fn redeem(ctx: &AppContext, tg_id: i64, code: &str) -> Result<Redeem> {
    let _guard = ctx.lock_user(tg_id).await;
    let mut tx = ctx.pool.begin().await?;

    let Some(days) = voucher::claim(code, tg_id, &mut tx).await? else {
        tx.rollback().await?;
        return Ok(if voucher::exists(code, &ctx.pool).await? {
            Redeem::Unavailable
        } else {
            Redeem::Invalid
        });
    };

    let ext = subscription_service::extend_on_panel(ctx, tg_id, days as i64, None)
        .await
        .with_context(|| format!("❌ Активация ваучера, tg_id: {}", tg_id))?;
    subscription_service::save(&ext, None, &mut *tx).await?;

    tx.commit().await?;

    info!("✅ Ваучер активирован, tg_id={} дней={}", tg_id, days);
    Ok(Redeem::Activated(ext.expire_at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voucher_codes_are_alphanumeric_and_distinct() {
        let a = voucher_code();
        assert_eq!(a.len(), CODE_LEN);
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(a, voucher_code());
    }
}

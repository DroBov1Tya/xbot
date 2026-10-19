use anyhow::{Context, Result};
use rand::Rng;
use rand::distr::Alphanumeric;
use sqlx::PgPool;
use tracing::info;

use super::subscription_service::{self, ActivationResult};
use crate::app::database::voucher;

const CODE_LEN: usize = 10;

// ─── Generators ───────────────────────────────────────────────────────────────

/// 10 alphanumeric characters from the OS-seeded CSPRNG: ~59 bits, not guessable.
fn voucher_code() -> String {
    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(CODE_LEN)
        .map(char::from)
        .collect()
}

// ─── Voucher Service ──────────────────────────────────────────────────────────

pub async fn create_voucher(days: i32, pool: &PgPool) -> Result<String> {
    let code = voucher_code();

    voucher::create_voucher(code.clone(), days, pool)
        .await
        .with_context(|| format!("❌ Сохранение ваучера в БД, Код: {}", code))?;

    info!("✅ Ваучер создан, Код: {}, Дней: {}", code, days);
    Ok(code)
}

pub enum Redeem {
    Activated(ActivationResult),
    /// Unknown code.
    Invalid,
    /// Used up, expired, or already redeemed by this user.
    Unavailable,
}

/// Redeems a voucher atomically: the use is committed only if the subscription was
/// extended, and two concurrent redemptions cannot both pass the `max_uses` check.
pub async fn redeem(tg_id: i64, code: &str, pool: &PgPool) -> Result<Redeem> {
    let mut tx = pool.begin().await?;

    let Some(days) = voucher::claim(&mut tx, code, tg_id).await? else {
        tx.rollback().await?;
        return Ok(
            match voucher::check_voucher_status(code.to_string(), pool).await? {
                None => Redeem::Invalid,
                Some(_) => Redeem::Unavailable,
            },
        );
    };

    let result = subscription_service::activate_free(tg_id, days as i64, pool)
        .await
        .with_context(|| format!("❌ Активация ваучера, tg_id: {}", tg_id))?;

    tx.commit().await?;

    info!(
        "✅ Ваучер активирован, tg_id={} код={} дней={}",
        tg_id, code, days
    );

    Ok(Redeem::Activated(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voucher_codes_are_alphanumeric_and_distinct() {
        let a = voucher_code();
        let b = voucher_code();
        assert_eq!(a.len(), CODE_LEN);
        assert!(a.chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(a, b);
    }
}

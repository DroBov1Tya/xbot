// service/voucher.rs

use std::sync::Arc;

use anyhow::{Context, Result, anyhow};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use sqlx::PgPool;
use tokio::sync::Mutex;
use tracing::info;

use crate::app::database::voucher;

// ─── Generators ───────────────────────────────────────────────────────────────

async fn string_generator(type_: &str, length: usize, rng: Arc<Mutex<StdRng>>) -> Option<String> {
    if length == 0 { return None; }

    let charset = match type_ {
        "letter"    => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ",
        "letdigest" => "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
        _           => return None,
    };

    let mut rng    = rng.lock().await;
    let charset: Vec<char> = charset.chars().collect();
    let result: String     = (0..length)
        .map(|_| *charset.choose(&mut *rng).unwrap())
        .collect();

    Some(result)
}

async fn voucher_generator() -> Result<String> {
    let rng = Arc::new(Mutex::new(StdRng::from_rng(&mut rand::rng())));

    string_generator("letdigest", 10, rng)
        .await
        .ok_or_else(|| anyhow!("❌ Генерация кода ваучера провалилась"))
}

// ─── Voucher Service ──────────────────────────────────────────────────────────

pub async fn create_voucher(duration: String, pool: &PgPool) -> Result<String> {
    let code = voucher_generator()
        .await
        .context("❌ Действие: Генерация кода ваучера")?;

    // ↓ дни вместо секунд — новая схема хранит value в днях
    let days: i32 = match duration.as_str() {
        "oneday" => 1,
        "week"   => 7,
        "month"  => 30,
        "six"    => 180,
        "year"   => 365,
        other    => return Err(anyhow!(
            "❌ Неизвестная длительность ваучера: {}",
            other
        )),
    };

    voucher::create_voucher(code.clone(), days, pool)
        .await
        .with_context(|| format!("❌ Сохранение ваучера в БД, Код: {}", code))?;

    info!("✅ Ваучер создан, Код: {}, Дней: {}", code, days);
    Ok(code)
}

pub async fn check_voucher_status(voucher_code: String, pool: &PgPool) -> Result<Option<bool>> {
    voucher::check_voucher_status(voucher_code.clone(), pool)
        .await
        .with_context(|| format!("❌ Проверка статуса ваучера, Код: {}", voucher_code))
}

pub async fn activate_voucher(tg_id: i64, voucher_code: String, pool: &PgPool) -> Result<()> {
    // ↓ вся логика продления подписки и инкремент used_count — внутри database::voucher
    voucher::activate_voucher(tg_id, &voucher_code, pool)
        .await
        .with_context(|| format!(
            "❌ Активация ваучера, TGID: {}, Код: {}",
            tg_id, voucher_code
        ))?;

    info!("✅ Ваучер активирован, TGID: {}, Код: {}", tg_id, voucher_code);
    Ok(())
}

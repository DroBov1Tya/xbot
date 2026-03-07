use sqlx::postgres::PgPool;
use sqlx::Row;
use std::error::Error;
use tracing::{error, info};

pub async fn create_voucher(
    voucher_code: String,
    duration: i32,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    INSERT INTO vouchers
    (code, discount_type, duration, is_used, expires_at)
    VALUES ($1, $2, $3, $4, $5)
    "#;

    match sqlx::query(sql)
        .bind(&voucher_code)
        .bind("Subscription")
        .bind(duration)
        .bind(false)
        .bind(2_147_483_647)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!(
                "✅ Действие: создание ваучера, Результат: Успешно, voucher: {}",
                voucher_code
            );
            Ok(())
        }
        Err(e) => {
            error!(
                "❌ Действие: создание ваучера, Результат: Провал. Ошибка: {}",
                e
            );
            Err(Box::new(e))
        }
    }
}

pub async fn deactivate_voucher(
    voucher_code: String,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    UPDATE vouchers
    SET is_used = $1
    WHERE code = $2
    "#;

    match sqlx::query(sql)
        .bind(true)
        .bind(voucher_code)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!("✅ Действие: Деактивация ваучера после использования, Результат: Успешно");
            Ok(())
        }
        Err(e) => {
            error!(
                "❌ Действие: Деактивация ваучера после использования, Результат: Провал, Ошибка: {}",
                e
            );
            Err(Box::new(e))
        }
    }
}

pub async fn check_voucher_status(
    voucher_code: String,
    pg_conn: &PgPool,
) -> Result<Option<bool>, Box<dyn Error>> {
    let sql = r#"
    SELECT is_used
    FROM vouchers
    WHERE code = $1
    "#;

    let row = sqlx::query(sql)
        .bind(&voucher_code)
        .fetch_optional(pg_conn)
        .await;

    match row {
        Ok(Some(row)) => {
            let is_used: bool = row.get("is_used");
            info!("✅ Действие: Проверка статуса ваучера, Результат: Успешно");
            Ok(Some(is_used))
        }
        Ok(None) => {
            info!("❌ Ваучер не найден.");
            Ok(None)
        }
        Err(e) => {
            error!("❌ Ошибка при проверке ваучера: {}", e);
            Err(Box::new(e))
        }
    }
}

pub async fn activate_voucher(
    tgid: String,
    duration: i64,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    UPDATE users
    SET subscription = $1
    WHERE tgid = $2
    "#;

    match sqlx::query(sql)
        .bind(duration)
        .bind(&tgid)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!("✅ Действие: Активация подписки через ваучер, Результат: Успешно");
            Ok(())
        }
        Err(e) => {
            error!("❌ Действие: Активация подписки через ваучер, Результат: Провал, Ошибка: {}, TGID: {}", e, tgid);
            Err(Box::new(e))
        }
    }
}

pub async fn get_voucher_duration(
    voucher_code: String,
    pg_conn: &PgPool,
) -> Result<i64, Box<dyn Error>> {
    let sql = r#"
    SELECT duration
    FROM vouchers
    WHERE code = $1
    "#;

    let row = sqlx::query(sql)
        .bind(&voucher_code)
        .fetch_one(pg_conn)
        .await;

    match row {
        Ok(row) => {
            let duration = row.get("duration");
            Ok(duration)
        }
        Err(e) => {
            eprintln!("❌ Ошибка при проверке на админа: {}", e);
            Ok(0)
        }
    }
}

use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::Row;
use std::collections::HashMap;
use std::error::Error;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, info, warn};

use crate::config;

use super::security::encrypt_tgid;

pub struct DatabaseConnector {
    pub conn: PgPool,
}

impl DatabaseConnector {
    pub async fn new() -> Result<Self, sqlx::Error> {
        let postgre_dsn = config::POSTGRES_DSN;

        match PgPoolOptions::new()
            .max_connections(50)
            .connect(postgre_dsn)
            .await
        {
            Ok(conn) => Ok(Self { conn }),
            Err(e) => {
                error!("Ошибка подключения к базе данных: {}", e);
                Err(e)
            }
        }
    }

    pub fn get_conn(&self) -> &PgPool {
        &self.conn
    }

    // pub fn take_conn(self) -> PgPool {
    //     self.conn
    // }
}

async fn sync_sequence(pg_conn: &PgPool) {
    let sql = r#"
    SELECT setval(
        'users_id_seq', 
        (SELECT COALESCE(MAX(id), 1) FROM users)
    );
    "#;

    match sqlx::query(sql).execute(pg_conn).await {
        Ok(_) => {
            info!("✅ Действие: Синхронизация id для users, Результат: Успешно")
        }
        Err(e) => {
            error!(
                "❌ ✅ Действие: Синхронизация id для users, Результат: Провал, Ошибка: {}",
                e
            )
        }
    }
}

pub async fn user_create(
    tgid: String,
    subscription: i64,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
        INSERT INTO users 
        (tgid, is_banned, subscription) 
        VALUES ($1, $2, $3)
        ON CONFLICT (id) DO NOTHING;
    "#;

    let _ = sync_sequence(pg_conn).await;

    match sqlx::query(sql)
        .bind(&tgid)
        .bind(false)
        .bind(subscription)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!(
                "✅ Действие: создание пользователя, Результат: Успешно, TGID: {}",
                tgid
            );
            Ok(())
        }
        Err(e) => {
            error!("❌ Действие: создание пользователя, Результат: Провал. Ошибка при создании пользователя {}: {}", tgid, e);
            Err(Box::new(e))
        }
    }
}

pub async fn get_user_info(tgid: String, pg_conn: &PgPool) -> Result<bool, Box<dyn Error>> {
    let sql = r#"
        SELECT * 
        FROM users 
        WHERE tgid = $1;
    "#;

    match sqlx::query(sql)
        .bind(&tgid)
        .bind(false)
        .bind(0)
        .fetch_optional(pg_conn)
        .await
    {
        Ok(Some(_)) => {
            info!(
                "✅ Действие: Получение информации о пользователе, Результат: Успешно, TGID: {}",
                tgid
            );
            Ok(true)
        }
        Ok(None) => {
            warn!(
                "⚠️ Действие: Получение информации о пользователе, Результат: Не найден, TGID: {}",
                tgid
            );
            Ok(false)
        }
        Err(e) => {
            eprintln!(
                "❌ Действие: Получение информации о пользователе, Результат: Ошибка: {}",
                e
            );
            Ok(false)
        }
    }
}

pub async fn is_admin(tgid: String, pg_conn: &PgPool) -> Result<bool, Box<dyn Error>> {
    let sql = r#"
    SELECT is_admin
    FROM users
    WHERE tgid = $1
    "#;

    let row = sqlx::query(sql).bind(&tgid).fetch_one(pg_conn).await;

    match row {
        Ok(row) => {
            let is_admin: bool = row.get("is_admin");
            Ok(is_admin)
        }
        Err(e) => {
            eprintln!("❌ Ошибка при проверке на админа: {}", e);
            Ok(false)
        }
    }
}

pub async fn get_user_subscription(tgid: String, pg_conn: &PgPool) -> Result<i64, Box<dyn Error>> {
    let sql = r#"
        SELECT subscription FROM users WHERE tgid = $1;
    "#;

    match sqlx::query(sql).bind(&tgid).fetch_one(pg_conn).await {
        Ok(row) => {
            let subscription_time: i64 = row.get("subscription");

            info!(
                "✅ Действие: Получение информации о времени подписки пользователя, Результат: Успешно, Подписка: {}",
                subscription_time
            );
            Ok(subscription_time)
        }
        Err(e) => {
            eprintln!(
                "❌ Действие: Получение информации о времени подписки пользователя, Результат: Ошибка: {}",
                e
            );
            Err(Box::new(e))
        }
    }
}

pub async fn choose_language(
    tgid: String,
    language: String,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    UPDATE users
    SET lang = $1
    WHERE tgid = $2
    "#;

    match sqlx::query(sql)
        .bind(language)
        .bind(tgid)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!("✅ Действие: Изменение языка пользователя, Результат: Успешно");
            Ok(())
        }
        Err(e) => {
            error!(
                "❌ Действие: Изменение языка пользователя, Результат: Провал, Ошибка: {}",
                e
            );
            Err(Box::new(e))
        }
    }
}

pub async fn get_user_language(tgid: String, pg_conn: &PgPool) -> Result<String, Box<dyn Error>> {
    let sql = r#"
    SELECT lang
    FROM users
    WHERE tgid = $1;
    "#;
    match sqlx::query(sql).bind(tgid).fetch_one(pg_conn).await {
        Ok(row) => {
            let language: String = row.try_get("lang")?;
            info!("✅ Действие: Получение языка пользователя, Результат: Успешно");
            Ok(language)
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение языка пользователя, Результат: Провал, Ошибка: {}",
                e
            );
            Err(Box::new(e))
        }
    }
}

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
            error!("❌ Действие: создание ваучера, Результат: Провал. Ошибка при создании ваучера {}: {}", voucher_code, e);
            Err(Box::new(e)) // Оборачиваем в Box<dyn Error>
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
            error!("❌ Действие: Деактивация ваучера после использования, Результат: Провал, Ошибка: {}", e);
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
            eprintln!("❌ Ошибка при проверке ваучера: {}", e);
            Err(Box::new(e))
        }
    }
}

pub async fn grep_servers(
    pg_conn: &PgPool,
) -> Result<Option<HashMap<String, HashMap<String, String>>>, Box<dyn Error>> {
    let sql = r#"
    SELECT * FROM servers
    WHERE is_alive = true;
    "#;

    match sqlx::query(sql).fetch_all(pg_conn).await {
        Ok(result) => {
            info!(
                "✅ Действие: получение списка серверов, Результат: Успешно, количество серверов: {}",
                    result.len(),
            );
            let mut result_map = HashMap::new();

            for row in result {
                let server_id: i32 = row.get("id");
                let hostname: String = row.get("hostname");
                let port: String = row.get("port");
                let username: String = row.get("username");
                let passwd: String = row.get("passwd");
                let country: String = row.get("country");
                let web_user: String = row.get("web_user");
                let web_pass: String = row.get("web_pass");
                let web_path: String = row.get("web_path");
                let is_alive: bool = row.get("is_alive");

                let mut server_info = HashMap::new();
                server_info.insert("id".to_string(), server_id.to_string());
                server_info.insert("hostname".to_string(), hostname);
                server_info.insert("port".to_string(), port);
                server_info.insert("username".to_string(), username);
                server_info.insert("passwd".to_string(), passwd);
                server_info.insert("country".to_string(), country);
                server_info.insert("web_user".to_string(), web_user);
                server_info.insert("web_pass".to_string(), web_pass);
                server_info.insert("web_path".to_string(), web_path);
                server_info.insert("is_alive".to_string(), is_alive.to_string());

                // Используем server_id как ключ в основной коллекции
                result_map.insert(server_id.to_string(), server_info);
            }

            Ok(Some(result_map))
        }
        Err(e) => {
            eprintln!("❌ Действие: Получение списка серверов, Результат: Провал");
            Err(Box::new(e))
        }
    }
}

pub async fn get_server_info(
    server_ip: String,
    pg_conn: &PgPool,
) -> Result<Option<HashMap<String, String>>, Box<dyn Error>> {
    let sql = r#"
    SELECT * FROM servers
    WHERE hostname = $1;
    "#;

    match sqlx::query(sql).bind(server_ip).fetch_all(pg_conn).await {
        Ok(result) => {
            info!("✅ Действие: Получение информации о сервере, Результат: Успешно");

            let mut result_map = HashMap::new();

            if let Some(row) = result.first() {
                let server_id: i32 = row.get("id");
                let hostname: String = row.get("hostname");
                let port: String = row.get("port");
                let username: String = row.get("username");
                let passwd: String = row.get("passwd");
                let country: String = row.get("country");
                let web_user: String = row.get("web_user");
                let web_pass: String = row.get("web_pass");
                let web_path: String = row.get("web_path");
                let is_alive: bool = row.get("is_alive");
                result_map.insert("id".to_string(), server_id.to_string());
                result_map.insert("hostname".to_string(), hostname);
                result_map.insert("port".to_string(), port);
                result_map.insert("username".to_string(), username);
                result_map.insert("passwd".to_string(), passwd);
                result_map.insert("country".to_string(), country);
                result_map.insert("web_user".to_string(), web_user);
                result_map.insert("web_pass".to_string(), web_pass);
                result_map.insert("web_path".to_string(), web_path);
                result_map.insert("is_alive".to_string(), is_alive.to_string());
            }
            Ok(Some(result_map))
        }
        Err(e) => {
            eprintln!("❌ Действие: получение информации о сервере, Результат: Провал");
            Err(Box::new(e))
        }
    }
}

pub async fn kill_server(hostname: String, conn: &PgPool) {
    let sql = r#"
    UPDATE servers
    set is_alive = false
    WHERE hostname = $1;
    "#;

    match sqlx::query(sql).bind(hostname).execute(conn).await {
        Ok(_) => {
            info!("✅ Действие: Удаление мертвого сервера, Результат: Успешно")
        }
        Err(e) => {
            error!(
                "❌ Действие: Удаление мертвого сервера, Результат: Провал, Ошибка: {}",
                e
            )
        }
    }
}

pub async fn cryptobot_create_invoice(
    chat_id: i64,
    invoice_result: HashMap<String, String>,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    INSERT INTO cryptobot_invoices (tgid, invoice_id, invoice_hash, currency_type, asset, amount, invoice_description, invoice_status, created_at, expiration_date)
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
    "#;

    let tgid = encrypt_tgid(chat_id).unwrap();

    let invoice_id = invoice_result
        .get("invoice_id")
        .unwrap_or(&"".to_string())
        .clone();
    let hash = invoice_result
        .get("hash")
        .unwrap_or(&"".to_string())
        .clone();
    let currency_type = invoice_result
        .get("currency_type")
        .unwrap_or(&"".to_string())
        .clone();
    let asset = invoice_result
        .get("asset")
        .unwrap_or(&"".to_string())
        .clone();
    let amount = invoice_result
        .get("amount")
        .unwrap_or(&"".to_string())
        .clone();
    let description = invoice_result
        .get("description")
        .unwrap_or(&"".to_string())
        .clone();
    let status = invoice_result
        .get("status")
        .unwrap_or(&"".to_string())
        .clone();
    let created_at = invoice_result
        .get("created_at")
        .unwrap_or(&"".to_string())
        .clone();
    let expiration_date = invoice_result
        .get("expiration_date")
        .unwrap_or(&"".to_string())
        .clone();

    match sqlx::query(sql)
        .bind(tgid)
        .bind(invoice_id)
        .bind(hash)
        .bind(currency_type)
        .bind(asset)
        .bind(amount)
        .bind(description)
        .bind(status)
        .bind(created_at)
        .bind(expiration_date)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!("✅ Действие: Запись информации о платеже в БД, Результат: Успешно");
        }
        Err(e) => {
            eprintln!(
                "❌ Действие: Запись информации о платеже в БД, Результат: Провал. Ошибка: {}",
                e
            );
        }
    }
    Ok(())
}

pub async fn get_cryptobot_invoices(
    pg_conn: &PgPool,
) -> Result<HashMap<String, Vec<String>>, Box<dyn Error>> {
    let query = r#"
    SELECT invoice_id, tgid, invoice_description
    FROM cryptobot_invoices
    WHERE invoice_status = 'active';
    "#;

    let rows = sqlx::query(query).fetch_all(pg_conn).await?;

    let mut paid = Vec::new();
    let mut expired = Vec::new();

    for row in rows {
        let invoice_id: String = row.get("invoice_id");

        match super::get_cryptobot_invoices(invoice_id.clone()).await {
            Some(cryptobot_invoices) => {
                // info!("{:?}", cryptobot_invoices);
                if let Some(status) = cryptobot_invoices.get("status") {
                    if status == "expired" {
                        expired.push(invoice_id);
                    } else if status == "paid" {
                        paid.push(invoice_id);
                    }
                }
            }
            None => {
                error!(
                    "❌ Ошибка при получении счета для invoice_id: {}",
                    invoice_id
                );
            }
        }
    }

    let mut result = HashMap::new();
    result.insert("paid".to_string(), paid);
    result.insert("expired".to_string(), expired);

    Ok(result)
}

pub async fn paid_cryptobot_invoices(
    pg_conn: &PgPool,
    invoice_id: &String,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    let query = r#"
    UPDATE cryptobot_invoices
    SET invoice_status = 'paid'
    WHERE invoice_id = $1
    "#;

    let result = sqlx::query(query).bind(invoice_id).execute(pg_conn).await?;

    if result.rows_affected() > 0 {
        Ok("Success".to_string())
    } else {
        Err("Failed to update invoice status".into())
    }
}

pub async fn expired_cryptobot_invoices(
    pg_conn: &PgPool,
    invoice_id: &String,
) -> Result<String, Box<dyn Error>> {
    let query = r#"
    UPDATE cryptobot_invoices
    SET invoice_status = 'expired'
    WHERE invoice_id = $1
    "#;

    let result = sqlx::query(query).bind(invoice_id).execute(pg_conn).await?;

    if result.rows_affected() > 0 {
        Ok("Success".to_string())
    } else {
        Err("Failed to update invoice status".into())
    }
}

pub async fn update_subscription(
    pg_conn: &PgPool,
    invoice_id: &str,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    let invoice_query = r#"
        SELECT invoice_description, tgid
        FROM cryptobot_invoices
        WHERE invoice_id = $1
    "#;

    let row = sqlx::query(invoice_query)
        .bind(invoice_id)
        .fetch_one(pg_conn)
        .await?;

    let description: String = row.get("invoice_description");
    let tgid: String = row.get("tgid");

    let exist_sub_query = r#"
        SELECT subscription
        FROM users
        WHERE tgid = $1
    "#;

    let exist_sub_row = sqlx::query(exist_sub_query)
        .bind(&tgid)
        .fetch_one(pg_conn)
        .await?;

    let exist_sub: i64 = exist_sub_row.get("subscription");
    let current_time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();

    let subscription_time: i64;

    match description.as_str() {
        "one day subscription" | "день подписки" => {
            subscription_time = if exist_sub == 0 || exist_sub < current_time as i64 {
                (current_time + 30 * 24 * 60 * 60).try_into().unwrap() // 30 дней
            } else {
                exist_sub + 30 * 24 * 60 * 60
            };
        }
        "week subscription" | "неделя подписки" => {
            subscription_time = if exist_sub == 0 || exist_sub < current_time as i64 {
                (current_time + 30 * 24 * 60 * 60).try_into().unwrap() // 30 дней
            } else {
                exist_sub + 30 * 24 * 60 * 60
            };
        }
        "⏳ 1 Month subscription" | "⏳ 1 Месяц подписки" => {
            subscription_time = if exist_sub == 0 || exist_sub < current_time as i64 {
                (current_time + 30 * 24 * 60 * 60).try_into().unwrap() // 30 дней
            } else {
                exist_sub + 30 * 24 * 60 * 60
            };
        }
        "🕰️ 6 Months subscription" | "🕰️ 6 Месяцев подписки" => {
            subscription_time = if exist_sub == 0 || exist_sub < current_time as i64 {
                (current_time + 180 * 24 * 60 * 60).try_into().unwrap() // 180 дней
            } else {
                exist_sub + 180 * 24 * 60 * 60
            };
        }
        "🌍 1 Year subscription" | "🌍 1 Год подписки" => {
            subscription_time = if exist_sub == 0 || exist_sub < current_time as i64 {
                (current_time + 365 * 24 * 60 * 60).try_into().unwrap() // 365 дней
            } else {
                exist_sub + 365 * 24 * 60 * 60
            };
        }
        _ => return Ok("Success: false, reason: Description is not normal".to_string()),
    }

    let update_query = r#"
        UPDATE users
        SET subscription = $1
        WHERE tgid = $2
    "#;

    let result = sqlx::query(update_query)
        .bind(subscription_time)
        .bind(tgid)
        .execute(pg_conn)
        .await?;

    if result.rows_affected() > 0 {
        Ok("Success".to_string())
    } else {
        Err("Failed to update subscription".into())
    }
}

pub async fn get_subscription_time(
    tgid: String,
    pg_conn: &PgPool,
) -> Result<Option<i64>, Box<dyn Error>> {
    let sql = r#"
    SELECT subscription
    FROM users
    WHERE tgid = $1
    "#;

    let subscription_time: Option<i64>;

    match sqlx::query_scalar::<_, Option<i64>>(sql)
        .bind(&tgid)
        .fetch_one(pg_conn)
        .await
    {
        Ok(subscription) => {
            info!(
                "✅ Действие: Получения времени подписки для пользователя {}: {:?}",
                tgid, subscription
            );
            subscription_time = subscription;
        }
        Err(e) => {
            error!(
                "❌ Действие: Получения времени подписки пользователя, tgid: {}, ошибка: {}",
                tgid, e
            );
            subscription_time = None;
        }
    }

    Ok(subscription_time)
}

pub async fn update_subscription_monero(
    tgid: String,
    subscription_time: i64,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    UPDATE users
    SET subscription = $1
    WHERE tgid = $2
    "#;

    let result = sqlx::query(sql)
        .bind(subscription_time)
        .bind(tgid)
        .execute(pg_conn)
        .await?;

    if result.rows_affected() > 0 {
        Ok(())
    } else {
        Err("Failed to update subscription".into())
    }
}

pub async fn get_monero_orders(
    pg_conn: &PgPool,
) -> Result<Option<HashMap<String, HashMap<String, String>>>, Box<dyn Error>> {
    let sql = r#"
    SELECT id, 
        order_subwallet_id, 
        tgid, 
        amount::FLOAT8,
        order_subwallet_address, 
        order_description, 
        order_status, 
        order_ttl
    FROM monero_invoices
    WHERE order_status = 'active';
    "#;

    let rows = sqlx::query(sql).fetch_all(pg_conn).await?;

    if rows.is_empty() {
        return Ok(None);
    }

    let mut result_map = HashMap::new();

    for row in rows {
        let id: i32 = row.get("id");
        let order_id: i32 = row.get("order_subwallet_id");
        let tgid: String = row.get("tgid");
        let amount: f64 = row.get("amount");
        let order_subwallet_address: String = row.get("order_subwallet_address");
        let order_description: String = row.get("order_description");
        let order_status: String = row.get("order_status");
        let order_ttl: i64 = row.get("order_ttl");

        let mut orders_map = HashMap::new();

        orders_map.insert("id".to_string(), id.to_string().clone());
        orders_map.insert("order_subwallet_id".to_string(), order_id.to_string());
        orders_map.insert("tgid".to_string(), tgid);
        orders_map.insert("amount".to_string(), amount.to_string());
        orders_map.insert(
            "order_subwallet_address".to_string(),
            order_subwallet_address,
        );
        orders_map.insert("order_description".to_string(), order_description);
        orders_map.insert("order_status".to_string(), order_status);
        orders_map.insert("order_ttl".to_string(), order_ttl.to_string());

        result_map.insert(id.to_string(), orders_map);
    }

    Ok(Some(result_map))
}

pub async fn update_monero_order_status(
    order_status: String,
    order_subwallet_address: String,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    UPDATE monero_invoices
    SET order_status = $1
    WHERE order_subwallet_address = $2;
    "#;

    let result = sqlx::query(sql)
        .bind(order_status)
        .bind(order_subwallet_address.clone())
        .execute(pg_conn)
        .await?;

    if result.rows_affected() > 0 {
        info!(
            "✅ Действие: Обновление статуса у Monero ордера, Результат: Успешно, ордер: {}",
            order_subwallet_address
        );
    } else {
        error!(
            "❌ Действие: Обновление статуса у Monero ордера, Результат: Ошибка, ордер: {}",
            order_subwallet_address
        );
    }

    Ok(())
}

pub async fn update_monero_order_ttl(
    time: i64,
    order_subwallet_address: String,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    UPDATE monero_invoices
    SET order_ttl = $1
    WHERE order_subwallet_address = $2;
    "#;

    let result = sqlx::query(sql)
        .bind(time)
        .bind(order_subwallet_address.clone())
        .execute(pg_conn)
        .await?;

    if result.rows_affected() > 0 {
        info!(
            "✅ Действие: Обновление ttl у Monero ордера, Результат: Успешно, ордер: {}",
            order_subwallet_address
        );
    } else {
        error!(
            "❌ Действие: Обновление ttl у Monero ордера, Результат: Ошибка, ордер: {}",
            order_subwallet_address
        );
    }

    Ok(())
}

pub async fn get_monero_order_ttl(
    order_subwallet_address: String,
    pg_conn: &PgPool,
) -> Result<i64, Box<dyn Error>> {
    let sql = r#"
    SELECT order_ttl
    FROM monero_invoices
    WHERE order_subwallet_address = $1;
    "#;

    match sqlx::query(sql)
        .bind(order_subwallet_address)
        .fetch_one(pg_conn)
        .await
    {
        Ok(row) => {
            let order_ttl: i64 = row.try_get("order_ttl")?;
            info!("✅ Действие: Получение ttl Monero ордера, Результат: Успешно");
            Ok(order_ttl)
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение ttl Monero ордера, Результат: Провал, Ошибка: {}",
                e
            );

            let current_time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64;

            Ok(current_time + 3600)
        }
    }
}

pub async fn get_monero_order_status(
    order_subwallet_address: String,
    pg_conn: &PgPool,
) -> Result<String, Box<dyn Error>> {
    let sql = r#"
    SELECT order_status
    FROM monero_invoices
    WHERE order_subwallet_address = $1;
    "#;

    match sqlx::query(sql)
        .bind(order_subwallet_address)
        .fetch_one(pg_conn)
        .await
    {
        Ok(row) => {
            let order_status: String = row.try_get::<String, _>("order_status")?.to_string();
            info!("✅ Действие: Получение ttl Monero ордера, Результат: Успешно");
            Ok(order_status)
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение ttl Monero ордера, Результат: Провал, Ошибка: {}",
                e
            );

            let order_status = "active".to_string();

            Ok(order_status)
        }
    }
}

//Нужно будет добавить более строгую проверку адреса потому как по нему идет проверка оплаты подписки.
pub async fn get_monero_order_subwallet(
    order_subwallet_id: i32,
    pg_conn: &PgPool,
) -> Result<Option<String>, Box<dyn Error>> {
    let sql = r#"
    SELECT order_subwallet_address
    FROM monero_invoices
    WHERE order_subwallet_id = $1;
    "#;

    match sqlx::query(sql)
        .bind(order_subwallet_id)
        .fetch_one(pg_conn)
        .await
    {
        Ok(row) => {
            let subwallet: String = row.try_get("order_subwallet_address")?;
            info!("✅ Действие: Получение subaddress Monero ордера, Результат: Успешно");
            Ok(Some(subwallet))
        }
        Err(e) => {
            error!(
                "❌ Действие: Получение subaddress Monero ордера, Результат: Провал, Ошибка: {}",
                e
            );
            Ok(None)
        }
    }
}

pub async fn reduce_config_limit(tgid: String, pg_conn: &PgPool) -> Result<bool, Box<dyn Error>> {
    let current_limit: Option<i32> =
        sqlx::query_scalar("SELECT config_limit FROM users WHERE tgid = $1")
            .bind(&tgid)
            .fetch_optional(pg_conn)
            .await?;

    if let Some(0) = current_limit {
        error!("❌ Лимит уже исчерпан для пользователя: {}", tgid);
        return Ok(false);
    }

    let sql = r#"
    UPDATE users
    SET config_limit = config_limit - 1
    WHERE tgid = $1 AND config_limit > 0;
    "#;

    let result = sqlx::query(sql).bind(&tgid).execute(pg_conn).await?;

    if result.rows_affected() > 0 {
        info!(
            "✅ Действие: Уменьшение лимита конфигов, Результат: Успешно, пользователь: {}",
            tgid
        );
        Ok(true)
    } else {
        error!(
            "❌ Действие: Уменьшение лимита конфигов, Результат: Ошибка, пользователь: {}",
            tgid
        );
        Ok(false)
    }
}

pub async fn set_global_config_limit(pg_conn: &PgPool) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    UPDATE users
    SET config_limit = 15;
    "#;

    let result = sqlx::query(sql).execute(pg_conn).await?;

    if result.rows_affected() > 0 {
        info!(
            "✅ Успешно обновлен лимит конфигов для всех пользователей. Изменено записей: {}",
            result.rows_affected()
        );
    } else {
        error!("❌ Ошибка обновления лимита конфигов. Возможно, таблица пуста.");
    }

    Ok(())
}

pub async fn create_monero_order(
    tgid: String,
    amount: f64,
    subaddress_index: i32,
    subaddress: String,
    order_description: String,
    pg_conn: &PgPool,
) -> Result<(), Box<dyn Error>> {
    let sql = r#"
    INSERT INTO monero_invoices 
    (tgid, amount, order_subwallet_id, order_subwallet_address, order_description, order_status, order_ttl) 
    VALUES ($1, $2, $3, $4, $5, $6, $7);
    "#;

    match sqlx::query(sql)
        .bind(&tgid)
        .bind(amount)
        .bind(&subaddress_index)
        .bind(subaddress)
        .bind(order_description)
        .bind("active")
        .bind(43200)
        .execute(pg_conn)
        .await
    {
        Ok(_) => {
            info!("✅ Действие: Создание ордера на оплату Monero, Результат: Успешно, пользователь: {}, Индекс ордера: {}", tgid, subaddress_index);
            Ok(())
        }
        Err(e) => {
            eprintln!(
                "❌ Действие: Создание ордера на оплату Monero, Результат: Провал. Ошибка: {}",
                e
            );
            Ok(())
        }
    }
}

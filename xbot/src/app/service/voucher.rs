use base64::{engine::general_purpose, Engine};
use image::Luma;
use monero_rpc::WalletClient;
use qrcode::QrCode;
use std::{
    collections::HashMap,
    error::Error,
    io::Cursor,
    time::{SystemTime, UNIX_EPOCH},
};
use tracing::{error, info, warn};

use crate::constants;


pub async fn create_voucher(duration: String) -> Result<String, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let voucher_code = inbound_generator::voucher_generator()
        .await
        .unwrap_or_else(|_| "error_code".to_string());

    let time = match duration.as_str() {
        "oneday" => 86_400,
        "week" => 604_800,
        "month" => 2_592_000,
        "six" => 15_552_000,
        "year" => 31_536_000,
        _ => {
            return Err("❌ Invalid duration passed".into());
        }
    };

    let _ = database::create_voucher(voucher_code.clone(), time, pg_conn.get_conn()).await;
    Ok(voucher_code)
}

pub async fn check_voucher_status(
    voucher_code: String,
) -> Result<Option<bool>, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;

    let result = database::check_voucher_status(voucher_code, pg_conn.get_conn())
        .await
        .unwrap();
    Ok(result)
}

pub async fn activate_voucher(
    tgid: i64,
    voucher_code: String,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");
    let current_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs() as i64;
    let current_sub_time = database::get_user_subscription(crypt_id.clone(), pg_conn.get_conn())
        .await
        .unwrap_or(current_time);
    let voucher_time = database::get_voucher_duration(voucher_code.clone(), pg_conn.get_conn())
        .await
        .unwrap_or(0);

    if current_sub_time < current_time {
        let duration = current_time + voucher_time;
        let _ = database::activate_voucher(crypt_id, duration, pg_conn.get_conn()).await;
        let _ = database::deactivate_voucher(voucher_code.clone(), pg_conn.get_conn()).await;
    } else if current_sub_time > current_time {
        let duration = current_sub_time + voucher_time;
        let _ = database::activate_voucher(crypt_id, duration, pg_conn.get_conn()).await;
        let _ = database::deactivate_voucher(voucher_code.clone(), pg_conn.get_conn()).await;
    }

    Ok(())
}
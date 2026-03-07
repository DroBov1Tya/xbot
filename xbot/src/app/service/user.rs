use std::{
    time::{SystemTime, UNIX_EPOCH},
};
use anyhow::{Error, Result};
use tracing::{error, info, warn};

use crate::constants;

pub async fn create_user(tgid: i64) -> Result<(), Error> {
    let current_time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards")
        .as_secs() as i64
        + 86_400;

    let _ = database::user_create(crypt_id, current_time, pg_conn.get_conn()).await?;

    Ok(())
}

pub async fn get_user_info(tgid: i64) -> Result<bool, Error> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::get_user_info(crypt_id, pg_conn.get_conn()).await?;

    Ok(result)
}

pub async fn choose_language(
    tgid: i64,
    language: String,
) -> Result<(), Error> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let _ = database::choose_language(crypt_id, language, pg_conn.get_conn()).await?;

    Ok(())
}

pub async fn get_user_language(tgid: i64) -> Result<String, Box<dyn Error>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let language = database::get_user_language(crypt_id, pg_conn.get_conn()).await?;

    Ok(language)
}

pub async fn get_user_subscription_info(tgid: i64) -> Result<i64, Error> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::get_user_subscription(crypt_id, pg_conn.get_conn()).await?;

    Ok(result)
}

pub async fn is_admin(tgid: i64) -> Result<bool, Box<dyn Error + Send + Sync>> {
    let pg_conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::is_admin(crypt_id, pg_conn.get_conn())
        .await
        .unwrap_or(false);

    Ok(result)
}
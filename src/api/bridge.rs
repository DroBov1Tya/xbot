use std::error::Error;

mod database;
mod inbound_generator;
pub mod security;

pub async fn create_user(tgid: i64) -> Result<(), Box<(dyn std::error::Error)>> {
    let conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let _ = database::user_create(crypt_id, conn.get_conn()).await?;

    Ok(())
}

pub async fn get_user_info(tgid: i64) -> Result<(bool), Box<(dyn std::error::Error)>> {
    let conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    let result = database::get_user_info(crypt_id, conn.get_conn()).await?;

    Ok(result)
}


pub async fn choose_language(tgid: i64, language: String) -> Result<(), Box<(dyn std::error::Error)>> {
    let conn = database::DatabaseConnector::new().await?;
    let crypt_id = security::encrypt_tgid(tgid).expect("take crypt id error");

    // let _ = database::choose_language(crypt_id, language, conn.get_conn()).await?;

    Ok(())
}
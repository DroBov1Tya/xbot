use sqlx::postgres::{PgPool, PgPoolOptions, PgRow};
use sqlx::{Column, Row};
use std::collections::HashMap;
use std::error::Error;
use tracing::{info, warn, error};

use crate::config::CONFIG;
use crate::api::bridge::security;

pub struct DatabaseConnector {
    pub conn: PgPool,
}

impl DatabaseConnector {
    pub async fn new() -> Result<Self, sqlx::Error> {
        let postgre_dsn = CONFIG.postgres_dsn.as_str();
        
        match PgPoolOptions::new()
            .max_connections(50)
            .connect(postgre_dsn)
            .await
        {
            Ok(conn) => Ok(Self { conn }),
            Err(e) => {
                error!("Ошибка подключения к базе данных: {}", e);
                Err(e) // Возвращаем ошибку, а не паникуем
            }
        }
    }

    pub fn get_conn(&self) -> &PgPool {
        &self.conn
    }

    pub fn take_conn(self) -> PgPool {
        self.conn
    }
}

pub async fn user_create(tgid: String, pg_conn: &PgPool) -> Result<(), Box<dyn Error>> {
    let sql = r#"
        INSERT INTO users 
        (tgid, is_banned, sub) 
        VALUES ($1, $2, $3)
    "#;

    match sqlx::query(sql)
        .bind(&tgid)
        .bind(false) // false — пользователь не забанен по умолчанию
        .bind(0)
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
            eprintln!("❌ Действие: создание пользователя, Результат: Провал. Ошибка при создании пользователя {}: {}", tgid, e);
            Err(Box::new(e))
        }
    }
}

pub async fn get_user_info(tgid: String, pg_conn: &PgPool) -> Result<(bool), Box<dyn Error>> {
    let sql = r#"
        SELECT * FROM users WHERE tgid = $1;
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


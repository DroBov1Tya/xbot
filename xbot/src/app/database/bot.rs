use anyhow::{Error, Result};
use std::collections::HashMap;
use sqlx::PgPool;
use uuid::Uuid;
use tracing::{error, info, warn};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TgBot {
    pub id: i32,
    pub unique_id: String,
    pub bot_name: String,
    pub bot_token: String,
    pub owner_uid: String,
    pub owner_pct: i32,
    pub settings: String,
    pub is_banned: bool,
}

pub async fn get_bots(pool: &PgPool) -> Result<HashMap<String, TgBot>> {
    let sql = r#"
        SELECT 
            id, unique_id, bot_name, bot_token, 
            owner_uid, owner_pct, settings, is_banned
        FROM tg_bots;
    "#;

    match sqlx::query_as::<_, TgBot>(sql).fetch_all(pool).await {
        Ok(rows) => {
            let mut bots_map = HashMap::new();
            
            for bot in rows {
                bots_map.insert(bot.bot_token.clone(), bot);
            }

            if bots_map.is_empty() {
                warn!("⚠️ Действие: Получение списка ботов, Результат: Боты не найдены (таблица пуста)");
            } else {
                info!("✅ Действие: Получение списка ботов, Результат: Успешно, Найдено ботов: {}", bots_map.len());
            }
            Ok(bots_map)
        }
        Err(e) => {
            error!("❌ Действие: Получение списка ботов, Результат: Провал, Ошибка: {}", e);
            Err(Error::new(e)) 
        }
    }
}

pub async fn insert_new_bot(
    pool: &PgPool,
    bot_uuid: &String,
    bot_name: &str,
    bot_token: &str,
    owner_uid: &str,
) -> Result<()> { 
    
    let sql = r#"
        INSERT INTO tg_bots (unique_id, bot_name, bot_token, owner_uid, owner_pct, settings, is_banned)
        VALUES ($1, $2, $3, $4, 50, '{}', false)
    "#;

    sqlx::query(sql)
        .bind(bot_uuid)
        .bind(bot_name)
        .bind(bot_token)
        .bind(owner_uid)
        .execute(pool)
        .await?;

    Ok(())
}
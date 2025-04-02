use std::net::TcpStream;
use std::time::Duration;
use chrono::{Local, Timelike};

use tokio::process::Command;
use tracing::{error, info, warn};

use crate::api::bridge;

pub async fn get_invoices() -> () {
    if let Err(e) = bridge::process_invoices().await {
        error!("❌ Ошибка при обработке инвойсов: {}", e);
    }
}

pub async fn check_host() {
    let servers = bridge::grep_servers().await;

    match servers {
        Ok(Some(server_map)) => {
            // info!("Успешно получены данные о серверах: {} элементов", server_map.len());

            for (server_name, inner_map) in server_map {
                // info!("Сервер: {}", server_name);

                let hostname = inner_map.get("hostname").unwrap();

                let ping_result = Command::new("ping")
                    .arg("-c")
                    .arg("1")
                    .arg("-W")
                    .arg("1")
                    .arg(&hostname)
                    .output()
                    .await;

                match ping_result {
                    Ok(output) if output.status.success() => {
                        match TcpStream::connect_timeout(
                            &format!("{}:22", hostname).parse().unwrap(),
                            Duration::from_secs(8),
                        ) {
                            Ok(_) => (), //info!("🔓 Порт 22 на {} открыт", hostname),
                            Err(_) => warn!("🔒 Порт 22 на {} закрыт", hostname),
                        }
                    }
                    Ok(_) => {
                        warn!("🚫 {} не отвечает на ping", hostname);
                        let _ = bridge::kill_server(hostname.clone()).await;
                    }
                    Err(e) => {
                        error!("❌ Ошибка выполнения ping к {}: {}", hostname, e);
                    }
                }
            }
        }

        Ok(None) => {
            warn!("⚠️ Список серверов пуст (None).");
        }

        Err(e) => {
            error!("❌ Ошибка при получении серверов: {:?}", e);
        }
    }
}

pub async fn schedule_daily_reset() {
    let now = Local::now();
    let (hour, minute, second) = (now.hour(), now.minute(), now.second());

    match hour {
        0 => { // Полночь (00:00)
            info!("🕛 Полночь! Запускаем сброс лимитов...");
            let _ = bridge::set_global_config_limit().await;
        }
        _ => {}
    }
}
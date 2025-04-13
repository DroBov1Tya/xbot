use chrono::{Local, Timelike};
use futures::future::join_all;
use monero_rpc::RpcClientBuilder;
use std::time::Duration;
use std::{error::Error, sync::Arc};
use tokio::net::TcpStream;
use tokio::sync::Mutex;

use tokio::{process::Command, time};
use tracing::{error, info, warn};

use crate::{api::bridge, config};

pub async fn get_invoices() -> () {
    if let Err(e) = bridge::process_invoices().await {
        error!("❌ Ошибка при обработке инвойсов: {}", e);
    }
}

pub async fn check_host() {
    let servers = bridge::grep_servers().await;

    match servers {
        Ok(Some(server_map)) => {
            for (server_name, inner_map) in server_map {
                let hostname = match inner_map.get("hostname") {
                    Some(h) => h,
                    None => {
                        warn!("⚠️ У сервера {} отсутствует hostname", server_name);
                        continue;
                    }
                };

                let ping_result = Command::new("ping")
                    .arg("-c")
                    .arg("1")
                    .arg("-W")
                    .arg("1")
                    .arg(hostname)
                    .output()
                    .await;

                let ping_success = match ping_result {
                    Ok(output) if output.status.success() => true,
                    _ => false,
                };

                let ssh_result = time::timeout(
                    Duration::from_secs(8),
                    TcpStream::connect(format!("{}:22", hostname)),
                )
                .await;

                match ssh_result {
                    Ok(Ok(_)) => (), //info!("🔓 Порт 22 на {} открыт", hostname),
                    _ => warn!("🔒 Порт 22 на {} закрыт или недоступен", hostname),
                }

                if !ping_success {
                    warn!(
                        "🚫 {} не отвечает на ping, проверяем ещё раз через 10 секунд...",
                        hostname
                    );
                    time::sleep(Duration::from_secs(10)).await;

                    let retry_ping = Command::new("ping")
                        .arg("-c")
                        .arg("1")
                        .arg("-W")
                        .arg("1")
                        .arg(hostname)
                        .output()
                        .await;

                    if retry_ping.is_err() || !retry_ping.unwrap().status.success() {
                        error!(
                            "❌ {} не отвечает на повторный ping. Отправляем на удаление.",
                            hostname
                        );
                        let _ = bridge::kill_server(hostname.clone()).await;
                    } else {
                        warn!("✅ {} снова доступен, сервер НЕ убивается", hostname);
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

pub async fn check_monero_transactions() -> Result<(), Box<dyn Error + Send + Sync>> {
    match bridge::get_monero_orders().await {
        Ok(Some(orders_map)) => {
            let mut tasks = vec![];

            let client = RpcClientBuilder::new().build("http://127.0.0.1:18089")?;
            let filename = config::MONERO_WALLET.to_string();
            let password = config::MONERO_PASS.to_string();

            let wallet = client.wallet();
            let _ = wallet.open_wallet(filename, Some(password)).await?;

            let arc_wallet = Arc::new(Mutex::new(wallet));

            for (_order, inner_map) in orders_map {
                let tgid = inner_map.get("tgid").unwrap().to_string();
                let subaddress_indices: u32 = inner_map
                    .get("order_subwallet_id")
                    .unwrap()
                    .parse()
                    .unwrap();
                let amount: f64 = inner_map.get("amount").unwrap().parse().unwrap();
                let order_subwallet_address = inner_map
                    .get("order_subwallet_address")
                    .unwrap()
                    .to_string();
                let order_ttl: i64 = inner_map.get("order_ttl").unwrap().parse().unwrap();
                let order_subscription_time =
                    inner_map.get("order_description").unwrap().to_string();

                let arc_wallet = arc_wallet.clone();

                let task = async move {
                    let wallet = arc_wallet.lock().await;
                    let total_received =
                        bridge::get_transfers_for_subaddresses(subaddress_indices, &*wallet)
                            .await
                            .unwrap();
                    let new_order_ttl = order_ttl - 20;

                    if order_ttl <= 0 {
                        let _ = bridge::update_monero_order_status(
                            "expired".to_string(),
                            order_subwallet_address.clone(),
                        )
                        .await;
                    } else {
                        let _ = bridge::update_monero_order_ttl(
                            new_order_ttl,
                            order_subwallet_address.clone(),
                        )
                        .await;
                    }

                    if total_received >= amount {
                        let _ = bridge::update_monero_order(tgid, order_subscription_time.clone())
                            .await;
                        let _ = bridge::update_monero_order_status(
                            "paid".to_string(),
                            order_subwallet_address,
                        )
                        .await;
                    }
                };

                tasks.push(task);
            }

            join_all(tasks).await;
        }
        Ok(None) => {
            warn!("⚠️ Список ордеров пуст (None).");
        }
        Err(e) => {
            error!("❌ Ошибка при получении ордеров: {:?}", e);
        }
    }

    Ok(())
}

pub async fn schedule_daily_reset() {
    let now = Local::now();
    let (hour, minute) = (now.hour(), now.minute());

    if let (0, 0) = (hour, minute) {
        // Полночь (00:00:00)
        info!("🕛 Полночь! Запускаем сброс лимитов...");
        let _ = bridge::set_global_config_limit().await;
    }
}

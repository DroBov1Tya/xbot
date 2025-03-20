use tracing::{error, info};

use crate::api::bridge;

pub async fn get_invoices() -> () {
    if let Err(e) = bridge::process_invoices().await {
        error!("❌ Ошибка при обработке инвойсов: {}", e);
    }
}

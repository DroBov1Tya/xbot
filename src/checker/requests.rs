use tracing::{error, info};

use crate::api::bridge;

pub async fn get_invoices() -> () {
    info!("Start invoice processing");
    if let Err(e) = bridge::process_invoices().await {
        error!("❌ Ошибка при обработке инвойсов: {}", e);
    } else {
        info!("✅ Успешно обработаны инвойсы");
    }
}

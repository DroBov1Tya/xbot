use monero_rpc::{GetTransfersCategory, GetTransfersSelector, RpcClientBuilder};
use std::collections::HashMap;
use std::error::Error;
use tracing::info;
use uuid::Uuid;

pub async fn create_monero_order(
    filename: String,
    password: String,
) -> Result<(u32, String), Box<dyn Error + Send + Sync>> {
    let client = RpcClientBuilder::new().build("http://127.0.0.1:18089")?;

    let wallet = client.wallet();

    let _ = wallet.open_wallet(filename, Some(password)).await?;
    let account_index = 0;
    let label = Uuid::new_v4();

    let subwallet = wallet
        .create_address(account_index, Some(label.to_string()))
        .await?;

    let subaddress_index = subwallet.1;
    let subaddress = subwallet.0.to_string();

    let _ = wallet.close_wallet().await;

    Ok((subaddress_index, subaddress))
}

pub async fn get_transfers_for_subaddresses(
    subaddress_indices: u32,
    filename: String,
    password: String,
) -> Result<Option<f64>, Box<dyn std::error::Error>> {
    let client = RpcClientBuilder::new().build("http://127.0.0.1:18089")?;

    let wallet = client.wallet();
    let _ = wallet.open_wallet(filename, Some(password)).await?;
    let account_index = 0;

    let mut category_selector = HashMap::new();
    category_selector.insert(GetTransfersCategory::In, true);
    category_selector.insert(GetTransfersCategory::Out, true);
    category_selector.insert(GetTransfersCategory::Pending, true);
    category_selector.insert(GetTransfersCategory::Failed, true);
    category_selector.insert(GetTransfersCategory::Pool, true);

    let selector = GetTransfersSelector {
        category_selector,
        account_index: Some(account_index),
        subaddr_indices: Some(vec![subaddress_indices]),
        block_height_filter: None,
    };

    let transfers_map = wallet.get_transfers(selector).await?;
    let mut total_received: f64 = 0.0;

    for (category, transfers) in transfers_map {
        match category {
            GetTransfersCategory::In => {
                info!("Входящие транзакции:");
                for transfer in transfers {
                    let amount_as_float: f64 = transfer.amount.as_xmr();
                    // println!("{:?}", amount_as_float);
                    total_received += amount_as_float;
                }
            }
            GetTransfersCategory::Out => {
                info!("Исходящие транзакции:");
                for transfer in transfers {
                    info!("{:?}", transfer);
                }
            }
            GetTransfersCategory::Pending => {
                info!("Ожидаемые транзакции:");
                for transfer in transfers {
                    info!("{:?}", transfer);
                }
            }
            GetTransfersCategory::Failed => {
                info!("Проваленные транзакции:");
                for transfer in transfers {
                    info!("{:?}", transfer);
                }
            }
            GetTransfersCategory::Pool => {
                info!("Транзакции в мемпуле (pool):");
                for transfer in transfers {
                    println!("{:?}", transfer);
                }
            }
            GetTransfersCategory::Block => {
                info!("Подтверждённые транзакции (в блоке):");
                for transfer in transfers {
                    info!("{:?}", transfer);
                }
            }
        }
    }

    Ok(Some(total_received))
}

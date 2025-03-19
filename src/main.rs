use tracing::{error, info};
use tracing_subscriber::FmtSubscriber;
use tokio::{time, time::Duration};

mod api;
mod bot;
mod checker;
mod config;

#[tokio::main]
async fn main() {
    FmtSubscriber::builder()
        .with_max_level(tracing::Level::INFO)
        .init();

    let bot_token = config::CONFIG.bot_token.clone();
    
    tokio::spawn(async {
        loop {
            checker::requests::get_invoices().await;
    
            time::sleep(Duration::from_secs(10)).await;
        }
    });
    
    info!("🚀 Бот запускается...");
    bot::start::start_bot(bot_token.to_string()).await;
    
}
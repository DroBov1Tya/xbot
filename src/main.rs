use tracing::{info, error};
use tracing_subscriber::FmtSubscriber;

mod api;
mod bot;
mod config;
mod checker;

#[tokio::main]
async fn main() {
    FmtSubscriber::builder()
        .with_max_level(tracing::Level::INFO)
        .init();
    
    let bot_token = config::BOT_TOKEN;

    info!("🚀 Бот запускается...");
    bot::start::start_bot(bot_token.to_string()).await;
    {
        // checker::process().await;
    }
}
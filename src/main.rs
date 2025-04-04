use tokio::{time, time::Duration};
use tracing::info;
use tracing_subscriber::FmtSubscriber;

mod api;
mod bot;
mod checker;
mod config;

#[tokio::main]
async fn main() {
    FmtSubscriber::builder()
        .with_max_level(tracing::Level::INFO)
        .init();
    let bot_token = config::BOT_TOKEN;

    tokio::spawn(async {
        loop {
            checker::requests::get_invoices().await;
            checker::requests::check_host().await;
            checker::requests::schedule_daily_reset().await;
            checker::requests::check_monero_transactions().await;

            time::sleep(Duration::from_secs(10)).await;
        }
    });

    info!("🚀 Бот запускается...");
    bot::start::start_bot(bot_token.to_string()).await;
}

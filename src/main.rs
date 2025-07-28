use tokio::{
    join,
    time::{self, Duration},
};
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
            let (_a, _b) = join!(
                checker::requests::get_invoices(),
                checker::requests::schedule_daily_reset(),
            );

            time::sleep(Duration::from_secs(10)).await;
        }
    });

    tokio::spawn(async {
        loop {
            let _ = join!(checker::requests::check_host(),);

            time::sleep(Duration::from_secs(10000)).await;
        }
    });

    tokio::spawn(async {
        loop {
            let _ = checker::requests::check_monero_transactions().await;
            time::sleep(Duration::from_secs(20)).await;
        }
    });

    info!("🚀 Бот запускается...");
    bot::start::start_bot(bot_token.to_string()).await;
}

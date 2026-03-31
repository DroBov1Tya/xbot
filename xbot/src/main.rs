use anyhow::Error;

mod app;
mod config;
mod logger;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let _log_guard = logger::init();
    let application = app::Application::build().await?;
    let _start_app = application.run().await?;

    Ok(())
}

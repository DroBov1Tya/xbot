use anyhow::Error;

mod app;
mod logger;
mod constants;

#[tokio::main]
async fn main() -> Result<(), Error> {
    let application = app::Application::build().await?;
    let _start_app = application.run().await?;

    Ok(())
}

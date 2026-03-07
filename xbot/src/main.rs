use anyhow::Error;

mod app;
mod config;
mod constants;

#[tokio::main]
async fn main() -> Result<(), Error> {
    config::init_logger();

    // tokio::spawn(async {
    //     loop {
    //         join!(
    //             checker::requests::get_invoices(),
    //         );

    //         time::sleep(Duration::from_secs(10)).await;
    //     }
    // });

    let application = app::Application::build().await?;
    let _start_app = application.run().await?;

    Ok(())
}

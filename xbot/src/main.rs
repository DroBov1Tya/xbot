use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use xbot::{app::Application, config::Config, logger};

const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("XBOT_GIT_SHA"),
    " ",
    env!("XBOT_BUILD_DATE"),
    ")"
);

/// Telegram bot for selling VPN subscriptions on top of a Remnawave panel.
#[derive(Parser)]
#[command(name = "xbot", version = VERSION, about)]
struct Cli {
    /// Configuration file. Default: `.env` next to the binary, then `./.env`.
    /// Relative paths in it (IMAGES_DIR, LOG_DIR) are resolved against its directory.
    #[arg(long, global = true, value_name = "PATH")]
    env_file: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Clone, Copy)]
enum Command {
    /// Run the bots (default).
    Run,
    /// Apply database migrations and exit.
    Migrate,
    /// Validate the configuration and exit.
    CheckConfig,
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Loads the env file; returns the directory relative paths are resolved against.
fn load_env(explicit: Option<&Path>) -> Result<PathBuf, String> {
    let candidates: Vec<PathBuf> = match explicit {
        Some(path) => vec![path.to_path_buf()],
        None => vec![exe_dir().join(".env"), PathBuf::from(".env")],
    };

    for path in &candidates {
        if path.is_file() {
            dotenvy::from_path(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let dir = path.parent().filter(|p| !p.as_os_str().is_empty());
            return Ok(dir
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from(".")));
        }
    }

    match explicit {
        Some(path) => Err(format!("{} not found", path.display())),
        // No file: everything comes from the environment (e.g. docker compose).
        None => Ok(exe_dir()),
    }
}

fn resolve(base: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let command = cli.command.unwrap_or(Command::Run);

    let base_dir = match load_env(cli.env_file.as_deref()) {
        Ok(dir) => dir,
        Err(e) => {
            eprintln!("cannot load env file: {e}");
            return ExitCode::from(2);
        }
    };

    let log_dir = std::env::var_os("LOG_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("logs"));
    let _log_guard = logger::init(&resolve(&base_dir, &log_dir));

    let mut config = match Config::from_env() {
        Ok(config) => config,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    config.images_dir = resolve(&base_dir, &config.images_dir);

    let result = match command {
        Command::CheckConfig => {
            println!("configuration is valid: {config:#?}");
            Ok(())
        }
        Command::Migrate => xbot::app::migrate_only(&config).await,
        Command::Run => {
            tracing::info!("xbot {VERSION}");
            async { Application::build(config).await?.run().await }.await
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!("❌ {:#}", e);
            ExitCode::FAILURE
        }
    }
}

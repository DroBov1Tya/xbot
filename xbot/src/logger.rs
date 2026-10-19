use std::fmt;
use std::path::Path;

use owo_colors::OwoColorize;
use tracing::{Event, Level, Subscriber};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::fmt::layer;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::{
    EnvFilter,
    fmt::{
        FmtContext,
        format::{FormatEvent, FormatFields, Writer},
    },
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

/// Colored console output plus daily files in `log_dir`. When the directory is not
/// writable (e.g. a read-only container), only the console is used.
pub fn init(log_dir: &Path) -> Option<WorkerGuard> {
    let is_debug = std::env::var("APP_ENV")
        .map(|v| v == "dev" || v == "debug")
        .unwrap_or(false);

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        if is_debug {
            EnvFilter::new("debug,hyper=info,reqwest=info,sqlx=warn")
        } else {
            EnvFilter::new("warn,xbot=info,teloxide=warn")
        }
    });

    let file = std::fs::create_dir_all(log_dir).ok().map(|()| {
        let appender = tracing_appender::rolling::daily(log_dir, "app.log");
        tracing_appender::non_blocking(appender)
    });

    let (file_layer, guard) = match file {
        Some((writer, guard)) => (
            Some(layer().with_ansi(false).with_writer(writer)),
            Some(guard),
        ),
        None => (None, None),
    };

    tracing_subscriber::registry()
        .with(filter)
        .with(layer().event_format(PrettyFormat).with_ansi(true))
        .with(file_layer)
        .init();

    if guard.is_none() {
        tracing::warn!(
            "log directory {} is not writable, logging to console only",
            log_dir.display()
        );
    }
    guard
}

struct PrettyFormat;

impl<S, N> FormatEvent<S, N> for PrettyFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        ctx: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let now = chrono::Local::now().format("%H:%M:%S").to_string();

        write!(writer, "{} ", now.dimmed())?;

        match *event.metadata().level() {
            Level::ERROR => write!(writer, "{} ", "ERROR".red().bold())?,
            Level::WARN => write!(writer, "{} ", " WARN".yellow().bold())?,
            Level::INFO => write!(writer, "{} ", " INFO".green().bold())?,
            Level::DEBUG => write!(writer, "{} ", "DEBUG".blue().bold())?,
            Level::TRACE => write!(writer, "{} ", "TRACE".purple().bold())?,
        }

        ctx.format_fields(writer.by_ref(), event)?;
        writeln!(writer)
    }
}

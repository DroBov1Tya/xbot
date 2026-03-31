use owo_colors::OwoColorize;
use std::fmt;
use tracing::Level;
use tracing::{Event, Subscriber};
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

pub fn init() -> WorkerGuard {
    #[cfg(windows)]
    let _ = enable_ansi_support::enable_ansi_support();

    let is_debug = std::env::var("APP_ENV")
        .map(|v| v == "dev" || v == "debug")
        .unwrap_or(false);

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        if is_debug {
            EnvFilter::new("debug")
        } else {
            EnvFilter::new("warn,xbot=info,teloxide=warn")
        }
    });

    let file_appender = tracing_appender::rolling::daily("logs", "app.log");
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);

    tracing_subscriber::registry()
        .with(filter)
        .with(layer().event_format(PrettyFormat).with_ansi(true))
        .with(layer().with_ansi(false).with_writer(file_writer))
        .init();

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

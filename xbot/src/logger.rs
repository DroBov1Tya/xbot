use std::fmt;
use tracing::Level;
use tracing_subscriber::{
    fmt::{format::FmtSpan, format::{FormatEvent, FormatFields, Writer}, FmtContext},
    layer::SubscriberExt,
    util::SubscriberInitExt,
    EnvFilter,
};
use tracing_subscriber::fmt::layer;
use tracing::{Event, Subscriber};
use tracing_subscriber::registry::LookupSpan;
use owo_colors::OwoColorize;

pub fn init() {
    // ANSI на Windows
    #[cfg(windows)]
    let _ = enable_ansi_support::enable_ansi_support();

    let is_debug = std::env::var("APP_ENV")
        .map(|v| v == "dev" || v == "debug")
        .unwrap_or(false);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| {
            if is_debug {
                EnvFilter::new("debug")
            } else {
                EnvFilter::new("warn,xbot=info,teloxide=warn,sqlx=warn")
            }
        });

    if is_debug {
        tracing_subscriber::registry()
            .with(filter)
            .with(
                layer()
                    .pretty()
                    .with_file(true)
                    .with_line_number(true)
                    .with_target(true)
                    .with_span_events(FmtSpan::CLOSE)
                    .with_ansi(true),
            )
            .init();
    } else {
        tracing_subscriber::registry()
            .with(filter)
            .with(
                layer()
                    .event_format(PrettyFormat)
                    .with_ansi(true),
            )
            .init();
    }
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

        // Время — приглушённое
        write!(writer, "{} ", now.dimmed())?;

        // Уровень — цветной через owo-colors
        match *event.metadata().level() {
            Level::ERROR => write!(writer, "{} ", "ERROR".red().bold())?,
            Level::WARN  => write!(writer, "{} ", " WARN".yellow().bold())?,
            Level::INFO  => write!(writer, "{} ", " INFO".green().bold())?,
            Level::DEBUG => write!(writer, "{} ", "DEBUG".blue().bold())?,
            Level::TRACE => write!(writer, "{} ", "TRACE".purple().bold())?,
        }

        // Само сообщение
        ctx.format_fields(writer.by_ref(), event)?;
        writeln!(writer)
    }
}

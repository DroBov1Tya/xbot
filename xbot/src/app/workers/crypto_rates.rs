use std::sync::Arc;

use tokio::time::interval;
use tracing::{debug, error, info, warn};

use crate::app::context::AppContext;
use crate::app::database::rates;
use crate::app::domain::Asset;
use crate::app::gateway::stars_rate;
use crate::config::xtr_rate_range;

pub async fn run(ctx: Arc<AppContext>) {
    let mut ticker = interval(ctx.config.crypto_rate_interval);
    info!(
        "💹 Price updater started (interval: {}m)",
        ctx.config.crypto_rate_interval.as_secs() / 60
    );

    loop {
        ticker.tick().await;
        refresh(&ctx).await;
    }
}

async fn refresh(ctx: &AppContext) {
    // ── Крипто (CryptoBot prices the invoices, so its rates are the ones to use)
    match ctx.cryptobot.usd_rates().await {
        Ok(all) => {
            let rows: Vec<_> = all
                .into_iter()
                .filter(|(ticker, _)| ticker.parse::<Asset>().is_ok())
                .collect();
            match rates::upsert(&rows, &ctx.pool).await {
                Ok(()) => debug!("✅ Курсы криптовалют обновлены ({} активов)", rows.len()),
                Err(e) => error!("❌ Сохранение курсов: {:#}", e),
            }
        }
        Err(e) => error!("❌ Failed to fetch rates from CryptoBot: {:#}", e),
    }

    // ── Telegram Stars ───────────────────────────────────────────────
    match stars_rate::fetch_usd_per_star(&ctx.http).await {
        Ok(rate) if !xtr_rate_range().contains(&rate) => {
            warn!(
                "⚠️ Stars rate {} looks wrong, keeping the previous one",
                rate
            )
        }
        Ok(rate) => {
            let row = [(rates::XTR.to_string(), rate)];
            match rates::upsert(&row, &ctx.pool).await {
                Ok(()) => debug!("⭐️ Stars rate updated: 1 XTR = {} USD", rate),
                Err(e) => error!("❌ Сохранение курса Stars: {:#}", e),
            }
        }
        Err(e) => warn!("⚠️ Failed to fetch Stars rate: {:#}", e),
    }
}

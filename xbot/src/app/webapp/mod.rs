//! Telegram Mini App: static page + JSON API, served by the bot process.
//!
//! Meant to run behind a TLS reverse proxy (Caddy) on a private address
//! (`WEBAPP_BIND`, e.g. the docker bridge gateway), never directly on the internet.
//! Every API call is authenticated with Telegram's signed `initData`.

mod api;
pub mod auth;
mod rate_limit;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use axum::Router;
use axum::extract::{DefaultBodyLimit, Request};
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use tokio::sync::watch;
use tracing::info;

use crate::app::context::AppContext;

const INDEX_HTML: &str = include_str!("../../../webapp/index.html");
const APP_JS: &str = include_str!("../../../webapp/app.js");
const STYLE_CSS: &str = include_str!("../../../webapp/style.css");

/// Requests carry at most a small JSON body.
const MAX_BODY_BYTES: usize = 4 * 1024;
/// Slow upstreams (CryptoBot, Telegram) must not hold connections forever.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(25);

const CSP: &str = "default-src 'none'; script-src 'self' https://telegram.org; style-src 'self'; \
img-src 'self' blob: data:; connect-src 'self'; font-src 'self'; \
frame-ancestors https://web.telegram.org https://*.telegram.org; base-uri 'none'; form-action 'none'";

/// The whole Mini App: pages, API, limits and security headers.
pub fn app(ctx: Arc<AppContext>) -> Router {
    let state = api::ApiState::new(ctx);
    Router::new()
        .route(
            "/",
            get(|| async { asset(INDEX_HTML, "text/html; charset=utf-8") }),
        )
        .route(
            "/app.js",
            get(|| async { asset(APP_JS, "text/javascript; charset=utf-8") }),
        )
        .route(
            "/style.css",
            get(|| async { asset(STYLE_CSS, "text/css; charset=utf-8") }),
        )
        .route("/healthz", get(|| async { "ok" }))
        .nest("/api", api::router(state))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::from_fn(guard))
}

pub async fn serve(
    ctx: Arc<AppContext>,
    bind: SocketAddr,
    mut shutdown: watch::Receiver<bool>,
) -> Result<()> {
    let app = app(ctx);
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .with_context(|| format!("webapp: cannot listen on {bind}"))?;
    info!("🌐 Mini App listening on {}", bind);

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            let _ = shutdown.wait_for(|stop| *stop).await;
        })
        .await
        .context("webapp server failed")
}

fn asset(body: &'static str, content_type: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        body,
    )
        .into_response()
}

/// Timeout and security headers for every response.
async fn guard(request: Request, next: Next) -> Response {
    let mut response = match tokio::time::timeout(REQUEST_TIMEOUT, next.run(request)).await {
        Ok(response) => response,
        Err(_) => StatusCode::GATEWAY_TIMEOUT.into_response(),
    };

    let headers = response.headers_mut();
    for (name, value) in [
        (header::CONTENT_SECURITY_POLICY, CSP),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (
            header::STRICT_TRANSPORT_SECURITY,
            "max-age=31536000; includeSubDomains",
        ),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=()"),
    );
    headers.insert(
        HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    response
}

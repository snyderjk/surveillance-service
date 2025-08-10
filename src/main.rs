use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Clone)]
struct AppState {
    secret: Arc<String>,
}

#[derive(Debug, Deserialize)]
struct SsEvent {
    event_type: String,
    #[serde(default)]
    camera_id: Option<u32>,
    #[serde(default)]
    rule_name: Option<String>,
    #[serde(default)]
    ts: Option<String>,
    #[serde(default)]
    extra: serde_json::Value,
}

#[tokio::main]
async fn main() {
    //logging
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let secret = std::env::var("WEBHOOK_SECRET").unwrap_or_else(|_| "dev-secret".to_string());
    let state = AppState {
        secret: Arc::new(secret),
    };

    let app = Router::new()
        .route("/ss/webhook", post(handle_webhook))
        .with_state(state);

    let addr = "0.0.0.0:8090";
    let listener = TcpListener::bind(addr).await.expect("bind failed");
    info!("listening on http://{addr}");
    axum::serve(listener, app).await.expect("server error")
}

async fn handle_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(evt): Json<SsEvent>,
) -> StatusCode {
    let provided = headers
        .get("x-webhook-secret")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if provided != state.secret.as_str() {
        warn!("rejecting request with bad secret");
        return StatusCode::UNAUTHORIZED;
    }

    info!("event received: {:?}", evt);
    StatusCode::NO_CONTENT
}

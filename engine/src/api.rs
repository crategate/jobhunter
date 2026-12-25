use std::sync::{Arc, Mutex};

use axum::extract::ws::{Message, WebSocket};
use axum::extract::{Path, State, WebSocketUpgrade};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::broadcast;

use crate::error::Result;
use crate::store::{Lead, Store};

/// Every mutation broadcasts this on /events so clients can re-pull instead
/// of polling. The payload is intentionally thin (no lead data over the wire);
/// data always comes from GET /now + /next so the app never holds state (D9).
const CHANGED: &str = r#"{"type":"changed"}"#;

#[derive(Clone)]
struct AppState {
    store: Arc<Mutex<Store>>,
    events: broadcast::Sender<&'static str>,
}

/// The nine foundation endpoints: WO2's six, WS /events (boss directive
/// 2026-12-25: push invalidation is foundation, not a feature), and
/// `GET /leads` + `GET /leads/{id}/events` so history is observable over
/// HTTP instead of only through sqlite (same directive).
pub async fn serve(store: Store, port: u16) -> Result<()> {
    let (events, _) = broadcast::channel(64);
    let state = AppState {
        store: Arc::new(Mutex::new(store)),
        events,
    };

    let router = Router::new()
        .route("/leads", get(list).post(intake))
        .route("/leads/{id}/events", get(lead_events))
        .route("/now", get(now))
        .route("/next", get(next))
        .route("/leads/{id}/take", post(take))
        .route("/leads/{id}/done", post(done))
        .route("/leads/{id}/skip", post(skip))
        .route("/events", get(events_ws))
        .with_state(state)
        // WO3: the browser app is a different origin (vite port) than this
        // loopback API. Safe to be permissive — we only bind 127.0.0.1.
        .layer(tower_http::cors::CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    axum::serve(listener, router).await?;
    Ok(())
}

async fn events_ws(
    State(state): State<AppState>,
    ws: WebSocketUpgrade,
) -> impl axum::response::IntoResponse {
    ws.on_upgrade(move |socket| forward_events(state.events.subscribe(), socket))
}

async fn forward_events(mut rx: broadcast::Receiver<&'static str>, socket: WebSocket) {
    let (mut sender, _receiver) = socket.split();
    // Dropping the receiver half closes the read side; the task exits when
    // the client goes away because the next send then fails.
    while let Ok(msg) = rx.recv().await {
        if sender.send(Message::Text(msg.into())).await.is_err() {
            break;
        }
    }
}

#[derive(Debug, Deserialize)]
struct IntakeBody {
    url: String,
    #[serde(default = "default_kind")]
    kind: String,
    #[serde(default)]
    payload: Value,
}

fn default_kind() -> String {
    "Unclassified".into()
}

async fn intake(
    State(state): State<AppState>,
    Json(body): Json<IntakeBody>,
) -> Result<(axum::http::StatusCode, Json<Lead>)> {
    let lead = state
        .store
        .lock()
        .unwrap()
        .intake(&body.url, &body.kind, body.payload)?;
    let _ = state.events.send(CHANGED);
    Ok((axum::http::StatusCode::CREATED, Json(lead)))
}

/// All leads, oldest first. `?state=Done,Skipped` filters to those states;
/// unknown state names are rejected with `validation_error`. No filter
/// returns every lead including terminal ones.
async fn list(
    State(state): State<AppState>,
    axum::extract::Query(query): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Value>> {
    let states: Vec<crate::store::State> = match query.get("state") {
        None => Vec::new(),
        Some(raw) => raw
            .split(',')
            .map(|s| s.trim().parse())
            .collect::<Result<Vec<_>>>()?,
    };
    let leads = state.store.lock().unwrap().list(&states)?;
    Ok(Json(json!({"leads": leads})))
}

/// One lead's full event history, seq ascending.
async fn lead_events(State(state): State<AppState>, Path(id): Path<String>) -> Result<Json<Value>> {
    let events = state.store.lock().unwrap().events(&id)?;
    Ok(Json(json!({"lead_id": id, "events": events})))
}

async fn now(State(state): State<AppState>) -> Result<Json<Value>> {
    let lead = state.store.lock().unwrap().now()?;
    Ok(Json(json!({"lead": lead})))
}

async fn next(State(state): State<AppState>) -> Result<Json<Value>> {
    let lead = state.store.lock().unwrap().next()?;
    Ok(Json(json!({"lead": lead})))
}

async fn take(State(state): State<AppState>, Path(id): Path<String>) -> Result<Json<Lead>> {
    let lead = state.store.lock().unwrap().take(&id)?;
    let _ = state.events.send(CHANGED);
    Ok(Json(lead))
}

async fn done(State(state): State<AppState>, Path(id): Path<String>) -> Result<Json<Lead>> {
    let lead = state.store.lock().unwrap().done(&id)?;
    let _ = state.events.send(CHANGED);
    Ok(Json(lead))
}

#[derive(Debug, Deserialize)]
struct SkipBody {
    reason: Option<String>,
}

async fn skip(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Option<Json<SkipBody>>,
) -> Result<Json<Lead>> {
    let reason = body.and_then(|Json(b)| b.reason);
    let lead = state.store.lock().unwrap().skip(&id, reason.as_deref())?;
    let _ = state.events.send(CHANGED);
    Ok(Json(lead))
}

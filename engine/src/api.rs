use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::Result;
use crate::store::{Lead, Store};

type SharedStore = Arc<Mutex<Store>>;

/// The six WO2 endpoints. Everything else from the WO1 api.md surface
/// (snapshot, commands enum, WS, claims) is deferred to feature sessions.
pub async fn serve(store: Store, port: u16) -> Result<()> {
    let router = Router::new()
        .route("/leads", post(intake))
        .route("/now", get(now))
        .route("/next", get(next))
        .route("/leads/{id}/take", post(take))
        .route("/leads/{id}/done", post(done))
        .route("/leads/{id}/skip", post(skip))
        .with_state(Arc::new(Mutex::new(store)));

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    axum::serve(listener, router).await?;
    Ok(())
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
    State(store): State<SharedStore>,
    Json(body): Json<IntakeBody>,
) -> Result<(axum::http::StatusCode, Json<Lead>)> {
    let lead = store
        .lock()
        .unwrap()
        .intake(&body.url, &body.kind, body.payload)?;
    Ok((axum::http::StatusCode::CREATED, Json(lead)))
}

async fn now(State(store): State<SharedStore>) -> Result<Json<Value>> {
    let lead = store.lock().unwrap().now()?;
    Ok(Json(json!({"lead": lead})))
}

async fn next(State(store): State<SharedStore>) -> Result<Json<Value>> {
    let lead = store.lock().unwrap().next()?;
    Ok(Json(json!({"lead": lead})))
}

async fn take(State(store): State<SharedStore>, Path(id): Path<String>) -> Result<Json<Lead>> {
    Ok(Json(store.lock().unwrap().take(&id)?))
}

async fn done(State(store): State<SharedStore>, Path(id): Path<String>) -> Result<Json<Lead>> {
    Ok(Json(store.lock().unwrap().done(&id)?))
}

#[derive(Debug, Deserialize)]
struct SkipBody {
    reason: Option<String>,
}

async fn skip(
    State(store): State<SharedStore>,
    Path(id): Path<String>,
    body: Option<Json<SkipBody>>,
) -> Result<Json<Lead>> {
    let reason = body.and_then(|Json(b)| b.reason);
    Ok(Json(store.lock().unwrap().skip(&id, reason.as_deref())?))
}

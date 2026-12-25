use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// Stable error codes returned by the engine API. See docs/contracts/api.md §3
/// (WO2 keeps only the subset its six endpoints can produce).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    /// Unknown lead id.
    NotFound,
    /// Transition not legal from the lead's current state.
    IllegalTransition { from: String, to: String },
    /// WIP-1: a lead already occupies `Now`.
    WipLimit,
    /// Body failed payload validation; message names the field.
    Validation(String),
    /// Store failure. Not a client error; surfaced as a bare 500.
    Internal(String),
}

pub type Result<T> = std::result::Result<T, EngineError>;

impl EngineError {
    fn status_and_message(&self) -> (StatusCode, &'static str, String) {
        match self {
            EngineError::Internal(detail) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                detail.clone(),
            ),
            EngineError::NotFound => (
                StatusCode::NOT_FOUND,
                "lead_not_found",
                "no lead with that id".into(),
            ),
            EngineError::IllegalTransition { from, to } => (
                StatusCode::CONFLICT,
                "illegal_transition",
                format!("cannot move a lead from {from} to {to}"),
            ),
            EngineError::WipLimit => (
                StatusCode::CONFLICT,
                "WipLimit",
                "a lead is already in Now; finish or skip it first".into(),
            ),
            EngineError::Validation(field) => (
                StatusCode::BAD_REQUEST,
                "validation_error",
                format!("invalid or missing field: {field}"),
            ),
        }
    }
}

impl IntoResponse for EngineError {
    fn into_response(self) -> Response {
        let (status, code, message) = self.status_and_message();
        let body = Json(json!({"error": {"code": code, "message": message}}));
        (status, body).into_response()
    }
}

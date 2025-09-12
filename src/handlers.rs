// Handlers for the various application endpoints.

use axum::{Json, response::IntoResponse};
use serde_json::json;

// Health check endpoint.
pub async fn health_check() -> impl IntoResponse {
    // String::from("And we are up & running!")
    Json(json!({
        "msg": "Running Axum & SQLite like a pro",
        "status": "OK"
    }))
}

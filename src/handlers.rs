// Handlers for the various application endpoints.

use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use serde_json::json;

use crate::{
    AppState,
    jwt::{JWTPayload, create_jwt_token},
    model::CreateUser,
    utils::hashing::hash_user_password,
};

//  ===========================================================================

// Health check endpoint.
pub async fn health_check() -> impl IntoResponse {
    // String::from("And we are up & running!")
    Json(json!({
        "msg": "Running Axum & SQLite like a pro",
        "status": "OK"
    }))
}

#[axum::debug_handler]
pub async fn create_user(
    State(app_state): State<Arc<AppState>>,
    Json(body): Json<CreateUser>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let hashed_password = hash_user_password(body.password.as_bytes()).map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid credentials" })),
        )
    })?;

    let query_result = sqlx::query("INSERT INTO users(username, password_hash) VALUES ($1, $2);")
        .bind(&body.username)
        .bind(hashed_password)
        .execute(&app_state.db)
        .await
        .map_err(|err| {
            eprintln!("[🟥 DB-ERROR]: {:?}", err);
            // TODO: return error specific responses
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "User could not be created" })),
            )
        })?;

    let token = create_jwt_token(&JWTPayload {
        user_id: query_result.last_insert_rowid(),
        name: body.username,
    })
    .map_err(|err| {
        eprintln!("[🟥 TOKEN-CREATION-ERROR]: {:?}", err);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "User could not be created" })),
        )
    })?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "msg": "User created succesfully",
            "token": token
        })),
    ))
}

#[axum::debug_handler]
pub async fn login() -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    Ok(())
}

#[axum::debug_handler]
pub async fn get_all_todo() -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    Ok(())
}

#[axum::debug_handler]
pub async fn create_todo() -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    Ok(())
}

#[axum::debug_handler]
pub async fn read_todo(Path(todo_id): Path<String>) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    Ok(())
}

#[axum::debug_handler]
pub async fn update_todo() -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    Ok(())
}

#[axum::debug_handler]
pub async fn delete_todo() -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    Ok(())
}

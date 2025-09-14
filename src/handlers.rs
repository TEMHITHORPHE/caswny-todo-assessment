// Handlers for the various application endpoints.

use std::sync::Arc;

use axum::{
    Extension,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use serde_json::json;

use crate::{
    AppState,
    extractor::auth_token::ValidateAuthToken,
    jwt::{JWTPayload, create_jwt_token},
    model::{CreateTodo, UpdateTodo, UserCreds},
    schema::{Todo, User},
    utils::{
        hashing::{hash_user_password, verify_user_password},
        token_expiration_in_hours,
    },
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
    Json(body): Json<UserCreds>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let hashed_password = hash_user_password(body.password.as_bytes()).map_err(|_| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid credentials" })),
        )
    })?;

    let query_result = sqlx::query("INSERT INTO users(username, password_hash) VALUES ($1, $2);")
        .bind(&body.username.to_lowercase())
        .bind(hashed_password)
        .execute(&app_state.db)
        .await
        .map_err(|err| {
            eprintln!("[🟥 DB-ERROR]: {:?}", err);
            // TODO: return error specific responses
            if err.to_string().to_lowercase().contains("unique constraint") {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(json!({ "error": "user already exists" })),
                );
            }
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": "User could not be created" })),
            )
        })?;

    let token = create_jwt_token(&JWTPayload {
        id: query_result.last_insert_rowid(),
        username: body.username,
        exp: token_expiration_in_hours(24),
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
            "user_id": query_result.last_insert_rowid(),
            "token": token
        })),
    ))
}

#[axum::debug_handler]
pub async fn login(
    State(app_state): State<Arc<AppState>>,
    Json(body): Json<UserCreds>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    if body.username.len() == 0 || body.password.len() == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({
                "error": "Empty credentials"
            })),
        ));
    }

    //  check if user exists.
    let query_result = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1;")
        .bind(&body.username.to_lowercase())
        .fetch_one(&app_state.db)
        .await
        .map_err(|e| {
            eprintln!("🟥 UNKNOWN-USER:{} -> {}", &body.username, e);
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "Invalid credentials"})),
            )
        })?;

    //  verify password hash matches.
    verify_user_password(body.password.as_bytes(), &query_result.password_hash).map_err(|_| {
        eprintln!("🟥 INCORRECT-PASSWORD:  user:{} ", &body.username);
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Invalid credentials"})),
        )
    })?;

    //  generate JWT token for user
    let token = create_jwt_token(&JWTPayload {
        id: query_result.id,
        username: query_result.username.clone(),
        exp: token_expiration_in_hours(24),
    })
    .map_err(|err| {
        eprintln!("[🟥 TOKEN-CREATION-ERROR]: {:?}", err);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "Error logging in" })),
        )
    })?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "msg": "Credentials valid",
            "user_id": query_result.id,
            "token": token,
        })),
    ))

    // Ok(())
}

#[axum::debug_handler]
pub async fn create_todo(
    State(app_state): State<Arc<AppState>>,
    Extension(ValidateAuthToken(jwt_payload)): Extension<ValidateAuthToken>,
    Json(body): Json<CreateTodo>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    println!("Ext-Payload: {:?}", jwt_payload);

    let query_result = sqlx::query_as::<_, Todo>(
        "INSERT INTO todos (title, user_id, done) VALUES ($1, $2, $3) RETURNING *;",
    )
    .bind(&body.text)
    .bind(jwt_payload.id)
    .bind(&body.done)
    .fetch_one(&app_state.db)
    .await
    .map_err(|err| {
        eprintln!("[🟥 DB-ERROR]: {:?}", err);
        // TODO: return error specific responses
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "Could not create todo" })),
        )
    })?;

    println!("🟩 TODO-CREATED: {:?}", query_result);

    Ok((
        StatusCode::OK,
        Json(json!({
            "msg":"Todo created",
            "todo": query_result
        })),
    ))
}

#[axum::debug_handler]
pub async fn get_all_todo(
    State(app_state): State<Arc<AppState>>,
    Extension(ValidateAuthToken(jwt_payload)): Extension<ValidateAuthToken>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    //  Retrieve all Todos belonging to User.
    let query_result = sqlx::query_as::<_, Todo>("SELECT * FROM todos WHERE user_id = $1;")
        .bind(jwt_payload.id)
        .fetch_all(&app_state.db)
        .await
        .map_err(|e| {
            eprintln!("🟥 TODO-FETCH-ERROR:{:?} -> {}", jwt_payload.username, e);
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "Could not fetch todos list"})),
            )
        })?;

    Ok((StatusCode::OK, Json(json!(query_result))))
}

#[axum::debug_handler]
pub async fn read_todo(
    Path(todo_id): Path<String>,
    State(app_state): State<Arc<AppState>>,
    Extension(ValidateAuthToken(jwt_payload)): Extension<ValidateAuthToken>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    // eprintln!("🟥 TODO-EXT-READ-ERROR: {:?}", jwt_payload);
    // Parse received todo Id.
    let todo_id = todo_id.parse::<i64>().map_err(|err| {
        eprintln!("🟥 TODO-ID-ERROR: {}", err);
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Invalid todo id"})),
        )
    })?;

    //  Fetch single todo belonging to User.
    let query_result =
        sqlx::query_as::<_, Todo>("SELECT * FROM todos WHERE id = $1 AND user_id = $2;")
            .bind(todo_id)
            .bind(jwt_payload.id)
            .fetch_one(&app_state.db)
            .await
            .map_err(|e| {
                if e.to_string().contains("no rows") {
                    return (
                        StatusCode::NOT_FOUND,
                        Json(json!({ "error": "Todo does not exist"})),
                    );
                }
                // eprintln!("🟥 TODO-READ-ERROR:{:?} -> {}", jwt_payload.0.username, e);
                (
                    StatusCode::UNAUTHORIZED,
                    Json(json!({ "error": "Could not fetch todo"})),
                )
            })?;

    Ok((StatusCode::OK, Json(json!(query_result))))
}

#[axum::debug_handler]
pub async fn update_todo(
    Path(todo_id): Path<String>,
    Extension(ValidateAuthToken(jwt_payload)): Extension<ValidateAuthToken>,
    State(app_state): State<Arc<AppState>>,
    Json(body): Json<UpdateTodo>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    // Parse received todo Id.
    let todo_id = todo_id.parse::<i64>().map_err(|err| {
        eprintln!("🟥 TODO-ID-ERROR: {}", err);
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Invalid todo id"})),
        )
    })?;

    // Update User Todo
    let query_result = sqlx::query_as::<_, Todo>(
        r#"
        UPDATE todos 
        SET title = COALESCE($1, title),
            done  = COALESCE($2, done)
        WHERE id = $3 AND user_id = $4
        RETURNING *;
        "#,
    )
    .bind(&body.text)
    .bind(&body.done)
    .bind(todo_id)
    .bind(jwt_payload.id)
    .fetch_one(&app_state.db)
    .await
    .map_err(|err| {
        eprintln!("[🟥 TODO-UPDATE-ERROR]: {:?}", err);
        // TODO: return error specific responses
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "Could not update todo" })),
        )
    })?;

    println!("🟩 TODO-UPDATED: {:?}", query_result);

    Ok((StatusCode::OK, Json(json!(query_result))))
}

#[axum::debug_handler]
pub async fn delete_todo(
    Path(todo_id): Path<String>,
    State(app_state): State<Arc<AppState>>,
    Extension(ValidateAuthToken(jwt_payload)): Extension<ValidateAuthToken>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    // Parse received todo Id.
    let todo_id = todo_id.parse::<i64>().map_err(|err| {
        eprintln!("🟥 TODO-ID-ERROR: {}", err);
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "Invalid todo id"})),
        )
    })?;

    //  Delete single todo belonging to User.
    let _query_result = sqlx::query("DELETE FROM todos WHERE id = $1 AND user_id = $2;")
        .bind(todo_id)
        .bind(jwt_payload.id)
        .execute(&app_state.db)
        .await
        .map_err(|e| {
            eprintln!("🟥 TODO-DELETE-ERROR:{:?} -> {}", jwt_payload.username, e);
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "Could not delete todos"})),
            )
        })?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "msg":"Todo deleted"
        })),
    ))
}

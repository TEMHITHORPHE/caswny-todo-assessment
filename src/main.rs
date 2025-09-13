// Build a todo application
// USERS table and TODOS table
// Register, Login, JWT
mod handlers;
mod jwt;
mod model;
mod routes;
mod schema;
mod utils;
mod extractor;

use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::{
    env,
    sync::{Arc, LazyLock},
};

use crate::jwt::{SIGNING_KEY, VERYFYING_KEY};
// #[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
}

#[tokio::main]
async fn main() {
    println!("🚀 -> Starting Application 🟩🟩🟩!");

    dotenvy::dotenv().expect("Could not load .env vars");

    // load JWT keys
    LazyLock::force(&SIGNING_KEY);
    LazyLock::force(&VERYFYING_KEY);

    // Connect to DB
    let pool = SqlitePool::connect_with(
        SqliteConnectOptions::new()
            .analysis_limit(400)
            .optimize_on_close(true, 400)
            .filename(env::var("DATABASE_PATH").expect("❌ -> DATABASE_PATH ENV Var Not Found.")),
    )
    .await
    .expect("❌ -> Could not connext to DB");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
        .await
        .expect("TCP Listener should open on port 8000");

    axum::serve::serve(
        listener,
        routes::setup_routes(Arc::new(AppState { db: pool })),
    )
    .await
    .expect("Axum server failed to start");
}

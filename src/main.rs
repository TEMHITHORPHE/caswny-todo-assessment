// Build a todo application
// USERS table and TODOS table
// Register, Login, JWT
mod handlers;
mod jwt;
mod model;
mod routes;
mod schema;

use crate::jwt::{SIGNING_KEY, VERYFYING_KEY};
use std::sync::LazyLock;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    // load signing keys key
    LazyLock::force(&SIGNING_KEY);
    LazyLock::force(&VERYFYING_KEY);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
        .await
        .expect("TCP Listener should open on port 8000");

    axum::serve::serve(listener, routes::setup_routes())
        .await
        .expect("Axum server failed to start ");
}

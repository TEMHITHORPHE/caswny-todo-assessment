// Build a todo application
// USERS table and TODOS table
// Register, Login, JWT

mod handlers;
mod model;
mod routes;
mod schema;

#[tokio::main]
async fn main() {
    println!("Hello, world!");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000")
        .await
        .expect("TCP Listener should open on port 8000");

    axum::serve::serve(listener, routes::setup_routes())
        .await
        .expect("Axum server failed to start ");
}

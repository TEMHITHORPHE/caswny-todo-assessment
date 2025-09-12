// Set's up routes for the entire application

use axum::Router;
use axum::routing::{get, post};

use super::handlers::health_check;

pub fn setup_routes() -> Router {
    let routes = Router::new()
    .route("/healthcheck", get(health_check));

    Router::new().nest("/api/v1", routes)
}

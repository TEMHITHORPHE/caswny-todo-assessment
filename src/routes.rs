// Set's up routes for the entire application

use std::sync::Arc;

use axum::Router;
use axum::middleware::from_extractor;
use axum::routing::{get, post};

use crate::AppState;
use crate::extractor::auth_token::ValidateAuthToken;
use crate::handlers::{
    create_todo, create_user, delete_todo, get_all_todo, health_check, login, read_todo,
    update_todo,
};

pub fn setup_routes(state: Arc<AppState>) -> Router {
    let routes = Router::new()
        .nest(
            "/api/v1",
            Router::new()
                .route(
                    "/todo",
                    get(get_all_todo)
                        .post(create_todo)
                        .patch(update_todo)
                        .delete(delete_todo),
                )
                .route("/todo/{todo_id}", get(read_todo)),
        )
        .route_layer(from_extractor::<ValidateAuthToken>())
        .route("/login", post(login))
        .route("/register", post(create_user))
        .with_state(state)
        .route("/healthcheck", get(health_check));

    // Router::new().nest("/api/v1", routes)
    routes
}

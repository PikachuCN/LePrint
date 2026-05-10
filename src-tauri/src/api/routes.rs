use axum::{routing::get, Router};
use tower_http::cors::{Any, CorsLayer};

use super::health;

pub fn router() -> Router {
    Router::new()
        .route("/api/v1/health", get(health::health))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
}

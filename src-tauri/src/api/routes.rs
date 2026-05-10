use axum::{routing::get, Router};
use tower_http::cors::{Any, CorsLayer};

use super::{embedded_demo, health, service};

pub fn router() -> Router {
    Router::new()
        .route("/api/v1/health", get(health::health))
        .route("/api/v1/service/info", get(service::info))
        .route("/demo", get(embedded_demo::index))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
}

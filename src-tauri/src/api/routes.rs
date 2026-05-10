use axum::{middleware, routing::get, Router};
use tower_http::cors::{Any, CorsLayer};

use crate::{config::SecurityConfig, security};

use super::{embedded_demo, health, printers, service};

#[derive(Debug, Clone)]
pub struct ApiState {
    pub security: SecurityConfig,
}

pub fn router(state: ApiState) -> Router {
    Router::new()
        .route("/api/v1/health", get(health::health))
        .route("/api/v1/service/info", get(service::info))
        .route("/api/v1/printers", get(printers::list))
        .route(
            "/api/v1/printers/{printerName}/capabilities",
            get(printers::capabilities),
        )
        .route(
            "/api/v1/events",
            get(super::websocket::events).route_layer(middleware::from_fn_with_state(
                state.clone(),
                security::require_token,
            )),
        )
        .route("/demo", get(embedded_demo::index))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state)
}

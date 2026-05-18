use axum::{
    middleware,
    routing::{delete, get, post},
    Router,
};
use std::path::PathBuf;

use tower_http::cors::{Any, CorsLayer};

use crate::{
    api::{job_queue::JobQueue, render_limiter::RenderLimiter},
    config::{AiConfig, SecurityConfig},
    security,
    storage::db::Database,
};

use super::{
    calibrations, embedded_demo, health, history, openapi, print_jobs, printers, service, templates,
};

#[derive(Debug, Clone)]
pub struct ApiState {
    pub app_handle: tauri::AppHandle,
    pub security: SecurityConfig,
    pub ai: AiConfig,
    pub config_path: PathBuf,
    pub database: Database,
    pub events: super::websocket::EventSender,
    pub temp_dir: PathBuf,
    pub job_queue: JobQueue,
    pub render_limiter: RenderLimiter,
    pub started_at: String,
}

pub fn router(state: ApiState) -> Router {
    Router::new()
        .route("/api/v1/openapi.json", get(openapi::spec))
        .route("/api/v1/health", get(health::health))
        .route("/api/v1/service/info", get(service::info))
        .route("/api/v1/service/overview", get(service::overview))
        .route(
            "/api/v1/service/url-scheme",
            get(service::url_scheme_status),
        )
        .route(
            "/api/v1/service/url-scheme/register",
            post(service::register_url_scheme),
        )
        .route(
            "/api/v1/service/url-scheme/unregister",
            post(service::unregister_url_scheme),
        )
        .route("/api/v1/printers", get(printers::list))
        .route(
            "/api/v1/printers/{printerName}/capabilities",
            get(printers::capabilities),
        )
        .route(
            "/api/v1/printers/{printerName}/queue/clear",
            post(printers::clear_queue),
        )
        .route(
            "/api/v1/printers/{printerName}/preferences/open",
            post(printers::open_preferences),
        )
        .route(
            "/api/v1/printers/{printerName}/properties/open",
            post(printers::open_properties),
        )
        .route(
            "/api/v1/templates",
            get(templates::list).post(templates::create),
        )
        .route("/api/v1/templates/export", get(templates::export_all))
        .route(
            "/api/v1/templates/import",
            post(templates::import_templates),
        )
        .route(
            "/api/v1/templates/preview",
            get(health::health).post(templates::preview),
        )
        .route(
            "/api/v1/templates/render/export",
            post(templates::export_rendered_png),
        )
        .route(
            "/api/v1/templates/{templateId}/export",
            get(templates::export_one),
        )
        .route(
            "/api/v1/templates/{templateId}",
            get(templates::get)
                .put(templates::update)
                .delete(templates::delete),
        )
        .route(
            "/api/v1/print/jobs",
            get(health::health).post(print_jobs::create),
        )
        .route(
            "/api/v1/print/gdi-self-test",
            post(print_jobs::gdi_self_test),
        )
        .route(
            "/api/v1/print/jobs/{jobId}",
            get(print_jobs::get).delete(print_jobs::cancel),
        )
        .route(
            "/api/v1/print/history",
            get(history::list).delete(history::clear),
        )
        .route(
            "/api/v1/print/history/{historyId}",
            delete(history::delete_one),
        )
        .route(
            "/api/v1/print/history/{historyId}/reprint",
            post(history::reprint),
        )
        .route(
            "/api/v1/calibrations",
            get(calibrations::get).put(calibrations::save),
        )
        .route(
            "/api/v1/ai/settings",
            get(super::ai::get_settings).put(super::ai::update_settings),
        )
        .route("/api/v1/ai/templates/generate", post(super::ai::generate))
        .route(
            "/api/v1/events",
            get(super::websocket::events).route_layer(middleware::from_fn_with_state(
                state.clone(),
                security::require_token,
            )),
        )
        .route("/demo", get(embedded_demo::index))
        .route(
            "/demo/js/label-print-client.js",
            get(embedded_demo::client_js),
        )
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state)
}

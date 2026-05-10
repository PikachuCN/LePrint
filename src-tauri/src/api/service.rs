use std::net::SocketAddr;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use tracing::{error, info};

use crate::url_scheme::{self, UrlSchemeStatus};

use super::routes::{self, ApiState};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInfoResponse {
    pub version: &'static str,
    pub protocols: Vec<&'static str>,
    pub host: &'static str,
    pub port: u16,
    pub https_enabled: bool,
    pub wss_enabled: bool,
    pub deep_link: &'static str,
    pub portable: bool,
    pub single_exe: bool,
    pub webview: &'static str,
    pub platform: &'static str,
}

pub fn spawn_local_api(state: ApiState) {
    tauri::async_runtime::spawn(async {
        if let Err(error) = run_local_api(state).await {
            error!(%error, "本地 API 服务启动失败。");
        }
    });
}

async fn run_local_api(state: ApiState) -> Result<(), std::io::Error> {
    let address = SocketAddr::from(([127, 0, 0, 1], 17888));
    let listener = tokio::net::TcpListener::bind(address).await?;
    info!(%address, "本地 API 服务已启动。");
    axum::serve(listener, routes::router(state)).await
}

pub async fn info() -> Json<ServiceInfoResponse> {
    Json(ServiceInfoResponse {
        version: env!("CARGO_PKG_VERSION"),
        protocols: vec!["http", "ws"],
        host: "127.0.0.1",
        port: 17888,
        https_enabled: false,
        wss_enabled: false,
        deep_link: "labelprint://open",
        portable: true,
        single_exe: true,
        webview: "WebView2",
        platform: std::env::consts::OS,
    })
}

pub async fn url_scheme_status() -> Result<Json<UrlSchemeStatus>, Response> {
    url_scheme::status()
        .map(Json)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))
}

pub async fn register_url_scheme() -> Result<Json<UrlSchemeStatus>, Response> {
    url_scheme::register()
        .map(Json)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))
}

pub async fn unregister_url_scheme() -> Result<Json<UrlSchemeStatus>, Response> {
    url_scheme::unregister()
        .map(Json)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, message).into_response()
}

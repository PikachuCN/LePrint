use std::net::SocketAddr;

use axum::Json;
use serde::Serialize;
use tracing::{error, info};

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

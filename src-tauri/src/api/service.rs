use std::net::SocketAddr;

use tracing::{error, info};

use super::routes;

pub fn spawn_local_api() {
    tauri::async_runtime::spawn(async {
        if let Err(error) = run_local_api().await {
            error!(%error, "本地 API 服务启动失败。");
        }
    });
}

async fn run_local_api() -> Result<(), std::io::Error> {
    let address = SocketAddr::from(([127, 0, 0, 1], 17888));
    let listener = tokio::net::TcpListener::bind(address).await?;
    info!(%address, "本地 API 服务已启动。");
    axum::serve(listener, routes::router()).await
}

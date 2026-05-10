use axum::{extract::ws::WebSocketUpgrade, response::IntoResponse};

pub async fn events(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(|socket| async move {
        // 当前阶段先建立 WebSocket 框架，后续打印任务队列会通过这里推送状态。
        drop(socket);
    })
}

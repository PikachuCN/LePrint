use axum::{
    extract::{
        ws::{Message, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use serde::Serialize;
use tokio::sync::broadcast;

use crate::print::backend::PrintJobStatus;

use super::routes::ApiState;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintProgress {
    pub rendered: usize,
    pub printed: usize,
    pub total: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    pub job_id: String,
    pub status: PrintJobStatus,
    pub progress: PrintProgress,
    pub message: Option<String>,
}

pub type EventSender = broadcast::Sender<PrintEvent>;

pub fn channel() -> EventSender {
    let (sender, _) = broadcast::channel(128);
    sender
}

pub fn publish(sender: &EventSender, event: PrintEvent) {
    // 没有订阅者时 broadcast 会返回错误；这不是打印失败，直接忽略即可。
    let _ = sender.send(event);
}

pub async fn events(State(state): State<ApiState>, ws: WebSocketUpgrade) -> impl IntoResponse {
    let mut receiver = state.events.subscribe();
    ws.on_upgrade(move |mut socket| async move {
        while let Ok(event) = receiver.recv().await {
            match serde_json::to_string(&event) {
                Ok(text) => {
                    if socket.send(Message::Text(text.into())).await.is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    })
}

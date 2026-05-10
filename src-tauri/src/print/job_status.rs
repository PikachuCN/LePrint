use serde::Serialize;

// 打印任务状态会同时用于 REST 查询、WebSocket 推送和历史记录。
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PrintJobStatus {
    Queued,
    Rendering,
    Spooling,
    Printing,
    Completed,
    Failed,
    Cancelled,
}

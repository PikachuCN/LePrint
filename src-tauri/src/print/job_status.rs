use serde::Serialize;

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

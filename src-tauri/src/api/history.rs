use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{
    api::{print_jobs, routes::ApiState},
    storage::db::PrintHistoryItem,
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryQuery {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryResponse {
    pub items: Vec<PrintHistoryItem>,
    pub page: u32,
    pub page_size: u32,
}

pub async fn list(
    State(state): State<ApiState>,
    Query(query): Query<HistoryQuery>,
) -> Result<Json<HistoryResponse>, Response> {
    let page = query.page.unwrap_or(1).max(1);
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100);
    let items = state
        .database
        .list_print_history(page, page_size)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;

    Ok(Json(HistoryResponse {
        items,
        page,
        page_size,
    }))
}

pub async fn reprint(
    State(state): State<ApiState>,
    Path(history_id): Path<i64>,
) -> Result<Json<print_jobs::CreatePrintJobResponse>, Response> {
    let stored_job = state
        .database
        .get_print_job_by_history_id(history_id)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
        .ok_or_else(|| error_response(StatusCode::NOT_FOUND, "未找到历史打印记录".to_string()))?;
    let request =
        serde_json::from_str::<print_jobs::CreatePrintJobRequest>(&stored_job.request_json)
            .map_err(|error| {
                error_response(
                    StatusCode::BAD_REQUEST,
                    format!("历史请求数据无效：{error}"),
                )
            })?;

    print_jobs::enqueue_print_job(state, request).await
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, message).into_response()
}

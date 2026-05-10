use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

use crate::{api::routes::ApiState, template::schema::LabelTemplate};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateListResponse {
    pub items: Vec<LabelTemplate>,
}

pub async fn list(State(state): State<ApiState>) -> Result<Json<TemplateListResponse>, Response> {
    let items = state
        .database
        .list_templates()
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;

    Ok(Json(TemplateListResponse { items }))
}

pub async fn create(
    State(state): State<ApiState>,
    Json(template): Json<LabelTemplate>,
) -> Result<Json<LabelTemplate>, Response> {
    state
        .database
        .upsert_template(&template)
        .map_err(|error| error_response(StatusCode::BAD_REQUEST, error.to_string()))?;

    Ok(Json(template))
}

pub async fn get(
    State(state): State<ApiState>,
    Path(template_id): Path<String>,
) -> Result<Json<LabelTemplate>, Response> {
    let template = state
        .database
        .get_template(&template_id)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
        .ok_or_else(|| error_response(StatusCode::NOT_FOUND, "未找到模板".to_string()))?;

    Ok(Json(template))
}

pub async fn update(
    State(state): State<ApiState>,
    Path(template_id): Path<String>,
    Json(mut template): Json<LabelTemplate>,
) -> Result<Json<LabelTemplate>, Response> {
    template.id = template_id;
    state
        .database
        .upsert_template(&template)
        .map_err(|error| error_response(StatusCode::BAD_REQUEST, error.to_string()))?;

    Ok(Json(template))
}

pub async fn delete(
    State(state): State<ApiState>,
    Path(template_id): Path<String>,
) -> Result<StatusCode, Response> {
    let deleted = state
        .database
        .delete_template(&template_id)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(error_response(
            StatusCode::NOT_FOUND,
            "未找到模板".to_string(),
        ))
    }
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, message).into_response()
}

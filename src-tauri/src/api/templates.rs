use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    api::routes::ApiState,
    render::{
        bitmap_ops::bitmap_to_png_data_url, html_builder, webview_capture::render_preview_bitmap,
    },
    template::schema::LabelTemplate,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateListResponse {
    pub items: Vec<LabelTemplate>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRequest {
    pub template_id: String,
    #[serde(default)]
    pub data: Value,
    #[serde(default)]
    pub options: PreviewOptions,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewOptions {
    #[serde(default)]
    pub debug_grid: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewResponse {
    pub image_format: &'static str,
    pub width_px: u32,
    pub height_px: u32,
    pub data_url: String,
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

pub async fn preview(
    State(state): State<ApiState>,
    Json(request): Json<PreviewRequest>,
) -> Result<Json<PreviewResponse>, Response> {
    let template = state
        .database
        .get_template(&request.template_id)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
        .ok_or_else(|| error_response(StatusCode::NOT_FOUND, "未找到模板".to_string()))?;
    let data = if request.data.is_null() {
        json!({})
    } else {
        request.data
    };

    let _html = html_builder::build_label_html(&template, &data, request.options.debug_grid)
        .map_err(|error| error_response(StatusCode::BAD_REQUEST, error))?;
    let bitmap = render_preview_bitmap(&template, &data, request.options.debug_grid)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))?;
    let data_url = bitmap_to_png_data_url(&bitmap)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))?;

    Ok(Json(PreviewResponse {
        image_format: "png",
        width_px: bitmap.width_px,
        height_px: bitmap.height_px,
        data_url,
    }))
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

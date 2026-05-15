use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Response,
    Json,
};
use base64::Engine;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;

use crate::{
    api::routes::ApiState,
    error::{self, ErrorCode},
    render::{
        bitmap_ops::{
            bitmap_to_png_bytes, bitmap_to_png_data_url, transform_bitmap, Bitmap, BitmapCrop,
            BitmapPaper, BitmapPlacement, BitmapTransformOptions,
        },
        html_builder,
        webview_capture::render_template_bitmap,
    },
    template::schema::LabelTemplate,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateListResponse {
    pub items: Vec<LabelTemplate>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateExportResponse {
    pub app: &'static str,
    pub schema_version: u32,
    pub exported_at: String,
    pub templates: Vec<LabelTemplate>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum TemplateImportRequest {
    Package(TemplateImportPackage),
    Multiple(Vec<LabelTemplate>),
    Single(Box<LabelTemplate>),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateImportPackage {
    pub templates: Vec<LabelTemplate>,
    pub overwrite: Option<bool>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateImportResponse {
    pub imported: usize,
    pub skipped: usize,
    pub failed: usize,
    pub items: Vec<TemplateImportItem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateImportItem {
    pub id: String,
    pub name: String,
    pub status: &'static str,
    pub message: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRequest {
    pub template_id: String,
    pub template: Option<LabelTemplate>,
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
    pub paper: Option<PreviewPaper>,
    pub rotation: Option<u16>,
    pub mirror_x: Option<bool>,
    pub mirror_y: Option<bool>,
    pub scale_x: Option<f64>,
    pub scale_y: Option<f64>,
    pub placement: Option<String>,
    pub offset_x_mm: Option<f64>,
    pub offset_y_mm: Option<f64>,
    pub crop: Option<PreviewCrop>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewCrop {
    pub x_px: u32,
    pub y_px: u32,
    pub width_px: u32,
    pub height_px: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewPaper {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewResponse {
    pub image_format: &'static str,
    pub width_px: u32,
    pub height_px: u32,
    pub data_url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderExportResponse {
    pub image_format: &'static str,
    pub width_px: u32,
    pub height_px: u32,
    pub file_name: String,
    pub path: String,
    pub data_url: String,
}

pub async fn list(State(state): State<ApiState>) -> Result<Json<TemplateListResponse>, Response> {
    let items = state
        .database
        .list_templates()
        .map_err(|error| internal_error(error.to_string()))?;

    Ok(Json(TemplateListResponse { items }))
}

pub async fn export_all(
    State(state): State<ApiState>,
) -> Result<Json<TemplateExportResponse>, Response> {
    let templates = state
        .database
        .list_templates()
        .map_err(|error| internal_error(error.to_string()))?;

    Ok(Json(export_response(templates)))
}

pub async fn export_one(
    State(state): State<ApiState>,
    Path(template_id): Path<String>,
) -> Result<Json<TemplateExportResponse>, Response> {
    let template = state
        .database
        .get_template(&template_id)
        .map_err(|error| internal_error(error.to_string()))?
        .ok_or_else(|| template_not_found(&template_id))?;

    Ok(Json(export_response(vec![template])))
}

pub async fn import_templates(
    State(state): State<ApiState>,
    Json(request): Json<TemplateImportRequest>,
) -> Result<Json<TemplateImportResponse>, Response> {
    let (templates, overwrite) = import_payload(request);
    if templates.is_empty() {
        return Err(error::api_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidTemplate,
            "导入文件中没有模板".to_string(),
        ));
    }

    let mut response = TemplateImportResponse {
        imported: 0,
        skipped: 0,
        failed: 0,
        items: Vec::new(),
    };

    for template in templates {
        let exists = state
            .database
            .get_template(&template.id)
            .map_err(|error| internal_error(error.to_string()))?
            .is_some();
        if exists && !overwrite {
            response.skipped += 1;
            response.items.push(TemplateImportItem {
                id: template.id,
                name: template.name,
                status: "skipped",
                message: Some("模板已存在，已按 overwrite=false 跳过".to_string()),
            });
            continue;
        }

        match state.database.upsert_template(&template) {
            Ok(()) => {
                response.imported += 1;
                response.items.push(TemplateImportItem {
                    id: template.id,
                    name: template.name,
                    status: "imported",
                    message: None,
                });
            }
            Err(error) => {
                response.failed += 1;
                response.items.push(TemplateImportItem {
                    id: template.id,
                    name: template.name,
                    status: "failed",
                    message: Some(error.to_string()),
                });
            }
        }
    }

    Ok(Json(response))
}

pub async fn create(
    State(state): State<ApiState>,
    Json(template): Json<LabelTemplate>,
) -> Result<Json<LabelTemplate>, Response> {
    state
        .database
        .upsert_template(&template)
        .map_err(|error| invalid_template(error.to_string()))?;

    Ok(Json(template))
}

pub async fn get(
    State(state): State<ApiState>,
    Path(template_id): Path<String>,
) -> Result<Json<LabelTemplate>, Response> {
    let template = state
        .database
        .get_template(&template_id)
        .map_err(|error| internal_error(error.to_string()))?
        .ok_or_else(|| template_not_found(&template_id))?;

    Ok(Json(template))
}

pub async fn preview(
    State(state): State<ApiState>,
    Json(request): Json<PreviewRequest>,
) -> Result<Json<PreviewResponse>, Response> {
    let bitmap = render_bitmap_for_request(&state, request).await?;
    let data_url = bitmap_to_png_data_url(&bitmap).map_err(bitmap_process_failed)?;

    Ok(Json(PreviewResponse {
        image_format: "png",
        width_px: bitmap.width_px,
        height_px: bitmap.height_px,
        data_url,
    }))
}

pub async fn export_rendered_png(
    State(state): State<ApiState>,
    Json(request): Json<PreviewRequest>,
) -> Result<Json<RenderExportResponse>, Response> {
    let template_id = request.template_id.clone();
    let bitmap = render_bitmap_for_request(&state, request).await?;
    let png_bytes = bitmap_to_png_bytes(&bitmap).map_err(bitmap_process_failed)?;
    fs::create_dir_all(&state.temp_dir).map_err(|error| internal_error(error.to_string()))?;

    let file_name = format!(
        "render-{}-{}.png",
        sanitize_file_part(&template_id),
        Utc::now().timestamp_millis()
    );
    let path = state.temp_dir.join(&file_name);
    fs::write(&path, &png_bytes).map_err(|error| internal_error(error.to_string()))?;

    Ok(Json(RenderExportResponse {
        image_format: "png",
        width_px: bitmap.width_px,
        height_px: bitmap.height_px,
        file_name,
        path: path.display().to_string(),
        data_url: format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png_bytes)
        ),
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
        .map_err(|error| invalid_template(error.to_string()))?;

    Ok(Json(template))
}

pub async fn delete(
    State(state): State<ApiState>,
    Path(template_id): Path<String>,
) -> Result<StatusCode, Response> {
    let deleted = state
        .database
        .delete_template(&template_id)
        .map_err(|error| internal_error(error.to_string()))?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(template_not_found(&template_id))
    }
}

fn internal_error(message: String) -> Response {
    error::api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        ErrorCode::InternalError,
        message,
    )
}

fn invalid_template(message: String) -> Response {
    error::api_error(StatusCode::BAD_REQUEST, ErrorCode::InvalidTemplate, message)
}

fn bitmap_process_failed(message: String) -> Response {
    error::api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        ErrorCode::BitmapProcessFailed,
        message,
    )
}

fn template_not_found(template_id: &str) -> Response {
    error::api_error_with_details(
        StatusCode::NOT_FOUND,
        ErrorCode::TemplateNotFound,
        "未找到模板",
        json!({ "templateId": template_id }),
    )
}

async fn render_bitmap_for_request(
    state: &ApiState,
    mut request: PreviewRequest,
) -> Result<Bitmap, Response> {
    let template = match request.template {
        Some(mut template) => {
            // 预览允许使用前端正在编辑但尚未保存的模板草稿，避免属性面板改动后仍看到旧数据库内容。
            if template.id.trim().is_empty() {
                template.id = request.template_id.clone();
            }
            template
        }
        None => state
            .database
            .get_template(&request.template_id)
            .map_err(|error| internal_error(error.to_string()))?
            .ok_or_else(|| template_not_found(&request.template_id))?,
    };
    let data = if request.data.is_null() {
        json!({})
    } else {
        request.data
    };
    apply_template_preview_defaults(&template, &mut request.options);

    let _html = html_builder::build_label_html(&template, &data, request.options.debug_grid)
        .map_err(invalid_template)?;
    let bitmap = render_template_bitmap(
        &state.app_handle,
        &template,
        &data,
        request.options.debug_grid,
    )
    .map_err(|message| {
        error::api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorCode::WebviewCaptureFailed,
            message,
        )
    })?;
    transform_bitmap(&bitmap, &bitmap_options(&request.options)).map_err(bitmap_process_failed)
}

fn export_response(templates: Vec<LabelTemplate>) -> TemplateExportResponse {
    TemplateExportResponse {
        app: "label-print-server",
        schema_version: 1,
        exported_at: Utc::now().to_rfc3339(),
        templates,
    }
}

fn import_payload(request: TemplateImportRequest) -> (Vec<LabelTemplate>, bool) {
    match request {
        TemplateImportRequest::Package(package) => {
            (package.templates, package.overwrite.unwrap_or(true))
        }
        TemplateImportRequest::Multiple(templates) => (templates, true),
        TemplateImportRequest::Single(template) => (vec![*template], true),
    }
}

fn sanitize_file_part(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn bitmap_options(options: &PreviewOptions) -> BitmapTransformOptions {
    BitmapTransformOptions {
        rotation: options.rotation.unwrap_or(0),
        mirror_x: options.mirror_x.unwrap_or(false),
        mirror_y: options.mirror_y.unwrap_or(false),
        scale_x: options.scale_x.unwrap_or(1.0),
        scale_y: options.scale_y.unwrap_or(1.0),
        placement: BitmapPlacement::parse(options.placement.as_deref()),
        offset_x_mm: options.offset_x_mm.unwrap_or(0.0),
        offset_y_mm: options.offset_y_mm.unwrap_or(0.0),
        paper: options.paper.as_ref().map(|paper| BitmapPaper {
            width_mm: paper.width_mm,
            height_mm: paper.height_mm,
        }),
        crop: options.crop.as_ref().map(|crop| BitmapCrop {
            x_px: crop.x_px,
            y_px: crop.y_px,
            width_px: crop.width_px,
            height_px: crop.height_px,
        }),
        debug_grid: options.debug_grid,
    }
}

fn apply_template_preview_defaults(template: &LabelTemplate, options: &mut PreviewOptions) {
    if options.rotation.is_none() {
        options.rotation = template.layout.rotation;
    }
    if options.mirror_x.is_none() {
        options.mirror_x = template.layout.mirror_x;
    }
    if options.mirror_y.is_none() {
        options.mirror_y = template.layout.mirror_y;
    }

    let Some(settings) = &template.print_settings else {
        return;
    };

    if options.paper.is_none() {
        if let (Some(width_mm), Some(height_mm)) =
            (settings.paper_width_mm, settings.paper_height_mm)
        {
            options.paper = Some(PreviewPaper {
                width_mm,
                height_mm,
            });
        }
    }
    if options.scale_x.is_none() {
        options.scale_x = settings.scale_x;
    }
    if options.scale_y.is_none() {
        options.scale_y = settings.scale_y;
    }
    if options.placement.is_none() {
        options.placement = settings.placement.clone();
    }
    if options.offset_x_mm.is_none() {
        options.offset_x_mm = settings.offset_x_mm;
    }
    if options.offset_y_mm.is_none() {
        options.offset_y_mm = settings.offset_y_mm;
    }
}

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    api::{routes::ApiState, templates, websocket},
    print::{
        backend::{PrintBitmapJob, PrintJobStatus, PrinterBackend},
        winspool::WindowsPrinterBackend,
    },
    render::{
        bitmap_ops::{transform_bitmap, BitmapCrop, BitmapTransformOptions},
        html_builder,
        webview_capture::render_preview_bitmap,
    },
    storage::db::StoredPrintJob,
    template::schema::LabelTemplate,
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePrintJobRequest {
    pub printer_name: String,
    pub template_id: Option<String>,
    pub html: Option<String>,
    pub css: Option<String>,
    #[serde(default = "default_copies")]
    pub copies: u32,
    #[serde(default)]
    pub data: Vec<Value>,
    #[serde(default)]
    pub options: PrintJobOptions,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintJobOptions {
    #[serde(default)]
    pub debug_grid: bool,
    pub dpi: Option<u32>,
    pub paper: Option<PrintPaper>,
    pub rotation: Option<u16>,
    pub mirror_x: Option<bool>,
    pub mirror_y: Option<bool>,
    pub scale_x: Option<f64>,
    pub scale_y: Option<f64>,
    pub offset_x_mm: Option<f64>,
    pub offset_y_mm: Option<f64>,
    pub crop: Option<templates::PreviewCrop>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintPaper {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePrintJobResponse {
    pub job_id: String,
    pub status: PrintJobStatus,
    pub total_items: usize,
    pub copies: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintJobStatusResponse {
    pub job_id: String,
    pub status: PrintJobStatus,
}

pub async fn create(
    State(state): State<ApiState>,
    Json(request): Json<CreatePrintJobRequest>,
) -> Result<Json<CreatePrintJobResponse>, Response> {
    let template = resolve_template(&state, &request)
        .map_err(|(status, message)| error_response(status, message))?;
    let items = if request.data.is_empty() {
        vec![json!({})]
    } else {
        request.data.clone()
    };
    let job_id = format!("job_{}", Utc::now().timestamp_millis());
    let backend = WindowsPrinterBackend;
    let created_at = Utc::now().to_rfc3339();
    let request_json = serde_json::to_string(&request)
        .map_err(|error| error_response(StatusCode::BAD_REQUEST, error.to_string()))?;
    let mut rendered_items = 0;
    let mut printed_items = 0;
    let mut status = PrintJobStatus::Completed;
    let mut error_json = None;

    publish_event(
        &state,
        &job_id,
        PrintJobStatus::Rendering,
        0,
        0,
        items.len(),
        None,
    );

    for (index, data) in items.iter().enumerate() {
        let print_result = (|| {
            let _html =
                html_builder::build_label_html(&template, data, request.options.debug_grid)?;
            let bitmap = render_preview_bitmap(&template, data, false)?;
            let bitmap = transform_bitmap(&bitmap, &bitmap_options(&request.options))?;
            rendered_items += 1;
            backend.print_bitmap(PrintBitmapJob {
                job_id: format!("{job_id}_{index}"),
                printer_name: request.printer_name.clone(),
                document_name: format!("LabelPrintServer {job_id}"),
                bitmap,
                copies: request.copies.max(1),
            })?;
            printed_items += 1;
            publish_event(
                &state,
                &job_id,
                PrintJobStatus::Printing,
                rendered_items,
                printed_items,
                items.len(),
                None,
            );
            Ok::<(), String>(())
        })();

        if let Err(error) = print_result {
            status = PrintJobStatus::Failed;
            error_json = Some(json!({ "message": error }).to_string());
            publish_event(
                &state,
                &job_id,
                PrintJobStatus::Failed,
                rendered_items,
                printed_items,
                items.len(),
                error_json.clone(),
            );
            break;
        }
    }

    state
        .database
        .insert_print_job(&StoredPrintJob {
            id: job_id.clone(),
            printer_name: request.printer_name.clone(),
            status: status.clone(),
            total_items: items.len(),
            rendered_items,
            printed_items,
            copies: request.copies.max(1),
            request_json,
            error_json: error_json.clone(),
            created_at: created_at.clone(),
            updated_at: Utc::now().to_rfc3339(),
        })
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;

    if let Some(error_json) = error_json {
        return Err(error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            error_json,
        ));
    }

    publish_event(
        &state,
        &job_id,
        PrintJobStatus::Completed,
        rendered_items,
        printed_items,
        items.len(),
        None,
    );

    Ok(Json(CreatePrintJobResponse {
        job_id,
        status,
        total_items: items.len(),
        copies: request.copies.max(1),
    }))
}

pub async fn get(
    State(state): State<ApiState>,
    Path(job_id): Path<String>,
) -> Result<Json<PrintJobStatusResponse>, Response> {
    let status = state
        .database
        .get_print_job(&job_id)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
        .map(|job| job.status)
        .unwrap_or_else(|| {
            let backend = WindowsPrinterBackend;
            backend
                .get_job_status(&job_id)
                .unwrap_or(PrintJobStatus::Completed)
        });
    Ok(Json(PrintJobStatusResponse { job_id, status }))
}

pub async fn cancel(Path(job_id): Path<String>) -> Result<StatusCode, Response> {
    let backend = WindowsPrinterBackend;
    backend
        .cancel_job(&job_id)
        .map_err(|error| error_response(StatusCode::BAD_REQUEST, error))?;
    Ok(StatusCode::NO_CONTENT)
}

fn resolve_template(
    state: &ApiState,
    request: &CreatePrintJobRequest,
) -> Result<LabelTemplate, (StatusCode, String)> {
    if let Some(template_id) = &request.template_id {
        return state
            .database
            .get_template(template_id)
            .map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
            .ok_or_else(|| (StatusCode::NOT_FOUND, "未找到模板".to_string()));
    }

    let paper = request.options.paper.as_ref();
    let width_mm = paper.map(|paper| paper.width_mm).unwrap_or(50.0);
    let height_mm = paper.map(|paper| paper.height_mm).unwrap_or(30.0);
    let html = request.html.clone().ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            "缺少 templateId 或 html".to_string(),
        )
    })?;

    Ok(LabelTemplate {
        id: "inline-html".to_string(),
        name: "直接 HTML 打印".to_string(),
        mode: crate::template::schema::TemplateMode::Html,
        version: 1,
        size: crate::template::schema::LabelSize {
            width_mm,
            height_mm,
            dpi: request.options.dpi.unwrap_or(203),
        },
        layout: crate::template::schema::LabelLayout::default(),
        params: Vec::new(),
        components: Vec::new(),
        html: Some(crate::template::schema::HtmlTemplate {
            content: html,
            css: request.css.clone(),
        }),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    })
}

fn bitmap_options(options: &PrintJobOptions) -> BitmapTransformOptions {
    BitmapTransformOptions {
        rotation: options.rotation.unwrap_or(0),
        mirror_x: options.mirror_x.unwrap_or(false),
        mirror_y: options.mirror_y.unwrap_or(false),
        scale_x: options.scale_x.unwrap_or(1.0),
        scale_y: options.scale_y.unwrap_or(1.0),
        offset_x_mm: options.offset_x_mm.unwrap_or(0.0),
        offset_y_mm: options.offset_y_mm.unwrap_or(0.0),
        crop: options.crop.as_ref().map(|crop| BitmapCrop {
            x_px: crop.x_px,
            y_px: crop.y_px,
            width_px: crop.width_px,
            height_px: crop.height_px,
        }),
        debug_grid: options.debug_grid,
    }
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, message).into_response()
}

fn default_copies() -> u32 {
    1
}

fn publish_event(
    state: &ApiState,
    job_id: &str,
    status: PrintJobStatus,
    rendered: usize,
    printed: usize,
    total: usize,
    message: Option<String>,
) {
    websocket::publish(
        &state.events,
        websocket::PrintEvent {
            event_type: if status == PrintJobStatus::Failed {
                "print.job.failed".to_string()
            } else {
                "print.job.updated".to_string()
            },
            job_id: job_id.to_string(),
            status,
            progress: websocket::PrintProgress {
                rendered,
                printed,
                total,
            },
            message,
        },
    );
}

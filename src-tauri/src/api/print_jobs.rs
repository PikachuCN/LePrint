use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Response,
    Json,
};
use std::{fs, path::Path as StdPath};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    api::{routes::ApiState, templates, websocket},
    error::{self, ErrorCode},
    print::{
        backend::{
            PrintBitmapBatchJob, PrintBitmapPage, PrintJobStatus, PrintSubmitMode, PrinterBackend,
            PrinterStatus,
        },
        paper::PaperSize,
        winspool::WindowsPrinterBackend,
    },
    render::{
        bitmap_ops::{
            bitmap_to_png_bytes, place_bitmap_on_paper, recommended_paper_for_template,
            transform_bitmap_without_paper, Bitmap, BitmapCrop, BitmapPaper, BitmapPlacement,
            BitmapTransformOptions,
        },
        webview_capture::render_preview_bitmap,
    },
    storage::db::StoredPrintJob,
    template::schema::{LabelTemplate, TemplateMode},
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePrintJobRequest {
    #[serde(default)]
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
    pub placement: Option<String>,
    pub offset_x_mm: Option<f64>,
    pub offset_y_mm: Option<f64>,
    pub crop: Option<templates::PreviewCrop>,
    #[serde(default)]
    pub submit_mode: PrintSubmitMode,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintPaper {
    pub width_mm: f64,
    pub height_mm: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GdiSelfTestRequest {
    pub printer_name: String,
    pub paper: PrintPaper,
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
    pub progress: PrintProgressResponse,
    pub printer_name: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintProgressResponse {
    pub rendered: usize,
    pub printed: usize,
    pub total: usize,
}

pub async fn create(
    State(state): State<ApiState>,
    Json(request): Json<CreatePrintJobRequest>,
) -> Result<Json<CreatePrintJobResponse>, Response> {
    enqueue_print_job(state, request).await
}

pub async fn gdi_self_test(
    Json(request): Json<GdiSelfTestRequest>,
) -> Result<Json<CreatePrintJobResponse>, Response> {
    if request.printer_name.trim().is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidData,
            "请先选择打印机".to_string(),
        ));
    }

    let printer_name = request.printer_name.clone();
    let paper = PaperSize {
        width_mm: request.paper.width_mm,
        height_mm: request.paper.height_mm,
    };
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = crate::print::windows_gdi::print_gdi_self_test(&printer_name, paper) {
            tracing::error!("GDI 自检页打印失败：{error}");
        }
    });

    Ok(Json(CreatePrintJobResponse {
        job_id: "gdi-self-test".to_string(),
        status: PrintJobStatus::Queued,
        total_items: 1,
        copies: 1,
    }))
}

pub async fn enqueue_print_job(
    state: ApiState,
    mut request: CreatePrintJobRequest,
) -> Result<Json<CreatePrintJobResponse>, Response> {
    let template = resolve_template(&state, &request)
        .map_err(|(status, code, message)| api_error(status, code, message))?;
    apply_template_print_defaults(&template, &mut request);
    if request.printer_name.trim().is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidData,
            "请先选择打印机，或在模板中保存默认打印机".to_string(),
        ));
    }
    validate_copies(request.copies)
        .map_err(|message| api_error(StatusCode::BAD_REQUEST, ErrorCode::InvalidData, message))?;
    let items = normalize_print_data(&request.data);
    let job_id = format!("job_{}", Utc::now().timestamp_millis());
    let created_at = Utc::now().to_rfc3339();
    let request_json = serde_json::to_string(&request).map_err(|error| {
        api_error(
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidData,
            error.to_string(),
        )
    })?;
    state
        .database
        .insert_print_job(&StoredPrintJob {
            id: job_id.clone(),
            printer_name: request.printer_name.clone(),
            status: PrintJobStatus::Queued,
            total_items: items.len(),
            rendered_items: 0,
            printed_items: 0,
            copies: request.copies,
            request_json: request_json.clone(),
            error_json: None,
            created_at: created_at.clone(),
            updated_at: created_at,
        })
        .map_err(|error| internal_error(error.to_string()))?;
    state
        .job_queue
        .insert(job_id.clone(), request.printer_name.clone(), items.len());
    let total_items = items.len();
    let copies = request.copies;

    publish_event(
        &state,
        &job_id,
        PrintJobStatus::Queued,
        0,
        0,
        items.len(),
        None,
    );

    let worker_state = state.clone();
    let worker_job_id = job_id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        run_print_job(
            worker_state,
            worker_job_id,
            request,
            template,
            items,
            request_json,
        );
    });

    Ok(Json(CreatePrintJobResponse {
        job_id,
        status: PrintJobStatus::Queued,
        total_items,
        copies,
    }))
}

fn validate_copies(copies: u32) -> Result<(), String> {
    if copies == 0 {
        return Err("打印份数必须大于 0".to_string());
    }

    Ok(())
}

fn normalize_print_data(data: &[Value]) -> Vec<Value> {
    if data.is_empty() {
        vec![json!({})]
    } else {
        data.to_vec()
    }
}

fn run_print_job(
    state: ApiState,
    job_id: String,
    request: CreatePrintJobRequest,
    template: LabelTemplate,
    items: Vec<Value>,
    request_json: String,
) {
    let backend = WindowsPrinterBackend;
    let created_at = Utc::now().to_rfc3339();
    let mut rendered_items = 0;
    let mut printed_items = 0;
    let mut status = PrintJobStatus::Completed;
    let mut error_json = None;

    if let Err(message) = ensure_printer_ready(&backend, &request.printer_name) {
        status = PrintJobStatus::Failed;
        error_json = Some(json!({ "message": message }).to_string());
        update_job(
            &state,
            &job_id,
            status.clone(),
            rendered_items,
            printed_items,
            error_json.clone(),
        );
        state
            .database
            .insert_print_job(&StoredPrintJob {
                id: job_id.clone(),
                printer_name: request.printer_name.clone(),
                status,
                total_items: items.len(),
                rendered_items,
                printed_items,
                copies: request.copies.max(1),
                request_json,
                error_json,
                created_at: created_at.clone(),
                updated_at: Utc::now().to_rfc3339(),
            })
            .ok();
        state.job_queue.remove_finished(&job_id);
        return;
    }

    update_job(
        &state,
        &job_id,
        PrintJobStatus::Rendering,
        rendered_items,
        printed_items,
        None,
    );

    let mut pages = Vec::with_capacity(items.len());
    let mut render_failed = false;
    for (index, data) in items.iter().enumerate() {
        if state.job_queue.is_cancel_requested(&job_id) {
            status = PrintJobStatus::Cancelled;
            error_json = Some(json!({ "message": "打印任务已取消" }).to_string());
            break;
        }

        let render_result = (|| {
            let render_permit = state.render_limiter.acquire();
            let render_dpi = resolve_print_render_dpi(&backend, &request, &template);
            let bitmap = render_bitmap_for_print(
                &state.app_handle,
                &template,
                data,
                request.options.debug_grid,
                render_dpi,
            )?;
            let mut options = bitmap_options(&request.options);
            if options.paper.is_none() && options.crop.is_none() {
                options.paper = Some(recommended_paper_for_template(
                    template.size.width_mm,
                    template.size.height_mm,
                    options.rotation,
                    options.scale_x,
                    options.scale_y,
                )?);
            }
            let paper_size = options
                .paper
                .as_ref()
                .map(|paper| PaperSize {
                    width_mm: paper.width_mm,
                    height_mm: paper.height_mm,
                })
                .ok_or_else(|| "未能解析最终打印纸张尺寸".to_string())?;
            let label_bitmap = transform_bitmap_without_paper(&bitmap, &options)?;
            let bitmap = place_bitmap_on_paper(&label_bitmap, &options)?;
            persist_print_bitmap(&state.temp_dir, &job_id, index, &bitmap)?;
            drop(render_permit);
            rendered_items += 1;
            update_job(
                &state,
                &job_id,
                PrintJobStatus::Rendering,
                rendered_items,
                printed_items,
                None,
            );
            pages.push(PrintBitmapPage {
                item_index: index,
                bitmap,
                paper_size,
            });
            Ok::<(), String>(())
        })();

        if let Err(error) = render_result {
            status = if state.job_queue.is_cancel_requested(&job_id) {
                PrintJobStatus::Cancelled
            } else {
                PrintJobStatus::Failed
            };
            error_json = Some(json!({ "message": error }).to_string());
            render_failed = true;
            update_job(
                &state,
                &job_id,
                status.clone(),
                rendered_items,
                printed_items,
                error_json.clone(),
            );
            break;
        }
    }

    if !render_failed && status == PrintJobStatus::Completed {
        let print_result = (|| {
            if state.job_queue.is_cancel_requested(&job_id) {
                return Err("打印任务已取消".to_string());
            }
            ensure_printer_ready(&backend, &request.printer_name)?;
            update_job(
                &state,
                &job_id,
                PrintJobStatus::Spooling,
                rendered_items,
                printed_items,
                None,
            );

            let print_job = PrintBitmapBatchJob {
                job_id: job_id.clone(),
                printer_name: request.printer_name.clone(),
                document_name: format!("LePrint {job_id}"),
                pages,
                copies: request.copies.max(1),
                debug_grid: request.options.debug_grid,
                submit_mode: request.options.submit_mode,
            };
            if matches!(request.options.submit_mode, PrintSubmitMode::ChromiumBitmap) {
                crate::print::chromium::print_bitmap_batch(&state.app_handle, print_job)?;
            } else {
                backend.print_bitmap_batch(print_job)?;
            }
            printed_items = items.len();
            update_job(
                &state,
                &job_id,
                PrintJobStatus::Printing,
                rendered_items,
                printed_items,
                None,
            );
            Ok::<(), String>(())
        })();

        if let Err(error) = print_result {
            status = if state.job_queue.is_cancel_requested(&job_id) {
                PrintJobStatus::Cancelled
            } else {
                PrintJobStatus::Failed
            };
            error_json = Some(json!({ "message": error }).to_string());
            update_job(
                &state,
                &job_id,
                status.clone(),
                rendered_items,
                printed_items,
                error_json.clone(),
            );
        }
    }

    let final_job = StoredPrintJob {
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
    };
    state.database.insert_print_job(&final_job).ok();
    state.database.insert_print_history(&final_job).ok();

    if status == PrintJobStatus::Completed {
        update_job(
            &state,
            &job_id,
            PrintJobStatus::Completed,
            rendered_items,
            printed_items,
            None,
        );
    }

    state.job_queue.remove_finished(&job_id);
}

fn ensure_printer_ready(backend: &WindowsPrinterBackend, printer_name: &str) -> Result<(), String> {
    let printers = backend.list_printers()?;
    let printer = printers
        .iter()
        .find(|printer| printer.name == printer_name)
        .ok_or_else(|| format!("未找到打印机：{printer_name}"))?;

    match printer.status {
        PrinterStatus::Ready | PrinterStatus::Printing | PrinterStatus::Unknown => Ok(()),
        PrinterStatus::Paused => Err(format!(
            "打印机“{}”当前处于暂停状态，请先在 Windows 打印队列中恢复打印后再提交任务。",
            printer.name
        )),
        PrinterStatus::Offline => Err(format!(
            "打印机“{}”当前离线，请检查电源、USB/网络连接和 Windows 队列状态。",
            printer.name
        )),
        PrinterStatus::Error => Err(format!(
            "打印机“{}”当前处于错误状态，请先处理 Windows 打印队列或设备错误后再提交任务。",
            printer.name
        )),
    }
}

pub async fn get(
    State(state): State<ApiState>,
    Path(job_id): Path<String>,
) -> Result<Json<PrintJobStatusResponse>, Response> {
    if let Some(job) = state.job_queue.get(&job_id) {
        return Ok(Json(PrintJobStatusResponse {
            job_id,
            status: job.status,
            progress: PrintProgressResponse {
                rendered: job.rendered,
                printed: job.printed,
                total: job.total,
            },
            printer_name: Some(job.printer_name),
            created_at: Some(job.created_at),
            updated_at: Some(job.updated_at),
            message: job.message,
        }));
    }

    let status = state
        .database
        .get_print_job(&job_id)
        .map_err(|error| internal_error(error.to_string()))?
        .map(|job| {
            let response = PrintJobStatusResponse {
                job_id: job.id,
                status: job.status,
                progress: PrintProgressResponse {
                    rendered: job.rendered_items,
                    printed: job.printed_items,
                    total: job.total_items,
                },
                printer_name: Some(job.printer_name),
                created_at: Some(job.created_at),
                updated_at: Some(job.updated_at),
                message: job.error_json,
            };
            Json(response)
        })
        .unwrap_or_else(|| {
            let backend = WindowsPrinterBackend;
            let status = backend
                .get_job_status(&job_id)
                .unwrap_or(PrintJobStatus::Completed);
            Json(PrintJobStatusResponse {
                job_id: job_id.clone(),
                status,
                progress: PrintProgressResponse::default(),
                printer_name: None,
                created_at: None,
                updated_at: None,
                message: None,
            })
        });
    Ok(status)
}

pub async fn cancel(
    State(state): State<ApiState>,
    Path(job_id): Path<String>,
) -> Result<StatusCode, Response> {
    if let Some(job) = state.job_queue.request_cancel(&job_id) {
        publish_event(
            &state,
            &job_id,
            PrintJobStatus::Cancelled,
            job.rendered,
            job.printed,
            job.total,
            Some("用户请求取消打印任务".to_string()),
        );
        return Ok(StatusCode::NO_CONTENT);
    }

    let backend = WindowsPrinterBackend;
    backend
        .cancel_job(&job_id)
        .map_err(|message| api_error(StatusCode::BAD_REQUEST, ErrorCode::JobCancelled, message))?;
    Ok(StatusCode::NO_CONTENT)
}

fn resolve_template(
    state: &ApiState,
    request: &CreatePrintJobRequest,
) -> Result<LabelTemplate, (StatusCode, ErrorCode, String)> {
    if let Some(template_id) = &request.template_id {
        return state
            .database
            .get_template(template_id)
            .map_err(|error| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorCode::InternalError,
                    error.to_string(),
                )
            })?
            .ok_or_else(|| {
                (
                    StatusCode::NOT_FOUND,
                    ErrorCode::TemplateNotFound,
                    "未找到模板".to_string(),
                )
            });
    }

    let paper = request.options.paper.as_ref();
    let width_mm = paper.map(|paper| paper.width_mm).unwrap_or(50.0);
    let height_mm = paper.map(|paper| paper.height_mm).unwrap_or(30.0);
    let html = request.html.clone().ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            ErrorCode::InvalidData,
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
        print_settings: None,
        test_data: Vec::new(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    })
}

fn apply_template_print_defaults(template: &LabelTemplate, request: &mut CreatePrintJobRequest) {
    if request.options.rotation.is_none() {
        request.options.rotation = template.layout.rotation;
    }
    if request.options.mirror_x.is_none() {
        request.options.mirror_x = template.layout.mirror_x;
    }
    if request.options.mirror_y.is_none() {
        request.options.mirror_y = template.layout.mirror_y;
    }

    let Some(settings) = &template.print_settings else {
        return;
    };

    if request.printer_name.trim().is_empty() {
        if let Some(printer_name) = settings.printer_name.as_deref() {
            if !printer_name.trim().is_empty() {
                request.printer_name = printer_name.trim().to_string();
            }
        }
    }

    if request.options.dpi.is_none() {
        request.options.dpi = settings.dpi;
    }

    if request.options.paper.is_none() {
        if let (Some(width_mm), Some(height_mm)) =
            (settings.paper_width_mm, settings.paper_height_mm)
        {
            request.options.paper = Some(PrintPaper {
                width_mm,
                height_mm,
            });
        }
    }
    if request.options.scale_x.is_none() {
        request.options.scale_x = settings.scale_x;
    }
    if request.options.scale_y.is_none() {
        request.options.scale_y = settings.scale_y;
    }
    if request.options.placement.is_none() {
        request.options.placement = settings.placement.clone();
    }
    if request.options.offset_x_mm.is_none() {
        request.options.offset_x_mm = settings.offset_x_mm;
    }
    if request.options.offset_y_mm.is_none() {
        request.options.offset_y_mm = settings.offset_y_mm;
    }
}

fn bitmap_options(options: &PrintJobOptions) -> BitmapTransformOptions {
    let resolved_paper = options.paper.as_ref().map(|paper| BitmapPaper {
        width_mm: paper.width_mm,
        height_mm: paper.height_mm,
    });

    BitmapTransformOptions {
        rotation: options.rotation.unwrap_or(0),
        mirror_x: options.mirror_x.unwrap_or(false),
        mirror_y: options.mirror_y.unwrap_or(false),
        scale_x: options.scale_x.unwrap_or(1.0),
        scale_y: options.scale_y.unwrap_or(1.0),
        placement: BitmapPlacement::parse(options.placement.as_deref()),
        offset_x_mm: options.offset_x_mm.unwrap_or(0.0),
        offset_y_mm: options.offset_y_mm.unwrap_or(0.0),
        paper: resolved_paper,
        crop: options.crop.as_ref().map(|crop| BitmapCrop {
            x_px: crop.x_px,
            y_px: crop.y_px,
            width_px: crop.width_px,
            height_px: crop.height_px,
        }),
        debug_grid: options.debug_grid,
    }
}

fn render_bitmap_for_print(
    app_handle: &tauri::AppHandle,
    template: &LabelTemplate,
    data: &Value,
    debug_grid: bool,
    render_dpi: u32,
) -> Result<Bitmap, String> {
    let bitmap = crate::render::webview_capture::render_template_bitmap_with_dpi(
        app_handle, template, data, debug_grid, render_dpi,
    )?;
    let whiteness = bitmap_whiteness(&bitmap);
    tracing::info!(
        "打印渲染位图：模板 {}，DPI {}，尺寸 {}x{}px，近似白度 {:.2}%",
        template.id,
        render_dpi,
        bitmap.width_px,
        bitmap.height_px,
        whiteness * 100.0
    );
    if matches!(template.mode, TemplateMode::Structured) && whiteness > 0.995 {
        tracing::warn!(
            "WebView2 打印渲染结果近似全白，改用 Rust GDI 结构化渲染兜底：模板 {}",
            template.id
        );
        let mut fallback_template = template.clone();
        fallback_template.size.dpi = render_dpi;
        return render_preview_bitmap(&fallback_template, data, debug_grid);
    }

    Ok(bitmap)
}

fn resolve_print_render_dpi(
    backend: &WindowsPrinterBackend,
    request: &CreatePrintJobRequest,
    template: &LabelTemplate,
) -> u32 {
    request.options.dpi.unwrap_or_else(|| {
        backend
            .get_capabilities(&request.printer_name)
            .map(|capabilities| capabilities.dpi.x.min(capabilities.dpi.y).max(1))
            .unwrap_or(template.size.dpi)
    })
}

fn persist_print_bitmap(
    temp_dir: &StdPath,
    job_id: &str,
    index: usize,
    bitmap: &Bitmap,
) -> Result<(), String> {
    fs::create_dir_all(temp_dir).map_err(|error| format!("创建打印调试目录失败：{error}"))?;
    let bytes = bitmap_to_png_bytes(bitmap)?;
    let file_name = format!(
        "print-{}-{}-{}.png",
        sanitize_file_part(job_id),
        index + 1,
        Utc::now().timestamp_millis()
    );
    let path = temp_dir.join(file_name);
    fs::write(&path, bytes).map_err(|error| format!("保存打印前 PNG 失败：{error}"))?;
    tracing::info!("已保存打印前最终 PNG：{}", path.display());
    Ok(())
}

fn bitmap_whiteness(bitmap: &Bitmap) -> f64 {
    let pixels = bitmap.width_px as usize * bitmap.height_px as usize;
    if pixels == 0 {
        return 1.0;
    }

    let white_like = bitmap
        .rgba_bytes
        .chunks_exact(4)
        .filter(|pixel| pixel[0] >= 248 && pixel[1] >= 248 && pixel[2] >= 248)
        .count();
    white_like as f64 / pixels as f64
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

fn api_error(status: StatusCode, code: ErrorCode, message: String) -> Response {
    error::api_error(status, code, message)
}

fn internal_error(message: String) -> Response {
    error::api_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        ErrorCode::InternalError,
        message,
    )
}

fn default_copies() -> u32 {
    1
}

fn update_job(
    state: &ApiState,
    job_id: &str,
    status: PrintJobStatus,
    rendered: usize,
    printed: usize,
    message: Option<String>,
) {
    let total = state
        .job_queue
        .update(job_id, status.clone(), rendered, printed, message.clone())
        .map(|job| job.total)
        .unwrap_or(0);
    publish_event(state, job_id, status, rendered, printed, total, message);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template::{
        defaults::asset_50x30_template,
        schema::{LabelLayout, TemplatePrintSettings},
    };

    #[test]
    fn template_print_settings_fill_missing_paper_and_dpi() {
        let mut template = asset_50x30_template();
        template.print_settings = Some(TemplatePrintSettings {
            printer_name: Some("Xprinter XP-D35E".to_string()),
            paper_width_mm: Some(80.0),
            paper_height_mm: Some(40.0),
            dpi: Some(300),
            ..TemplatePrintSettings::default()
        });
        let mut request = print_request_without_options();
        request.printer_name.clear();

        apply_template_print_defaults(&template, &mut request);

        assert_eq!(request.printer_name, "Xprinter XP-D35E");
        assert_eq!(request.options.dpi, Some(300));
        let paper = request.options.paper.expect("应该补齐模板默认纸张");
        assert_eq!(paper.width_mm, 80.0);
        assert_eq!(paper.height_mm, 40.0);
    }

    #[test]
    fn explicit_print_options_override_template_print_settings() {
        let mut template = asset_50x30_template();
        template.print_settings = Some(TemplatePrintSettings {
            paper_width_mm: Some(80.0),
            paper_height_mm: Some(40.0),
            dpi: Some(300),
            ..TemplatePrintSettings::default()
        });
        let mut request = print_request_without_options();
        request.options.dpi = Some(203);
        request.options.paper = Some(PrintPaper {
            width_mm: 50.0,
            height_mm: 30.0,
        });

        apply_template_print_defaults(&template, &mut request);

        assert_eq!(request.options.dpi, Some(203));
        let paper = request.options.paper.expect("显式纸张不应被覆盖");
        assert_eq!(paper.width_mm, 50.0);
        assert_eq!(paper.height_mm, 30.0);
    }

    #[test]
    fn template_layout_fills_missing_transform_options() {
        let mut template = asset_50x30_template();
        template.layout.rotation = Some(90);
        template.layout.mirror_x = Some(true);
        template.layout.mirror_y = Some(true);
        let mut request = print_request_without_options();
        request.options.rotation = None;

        apply_template_print_defaults(&template, &mut request);

        assert_eq!(request.options.rotation, Some(90));
        assert_eq!(request.options.mirror_x, Some(true));
        assert_eq!(request.options.mirror_y, Some(true));
    }

    #[test]
    fn imported_template_can_omit_print_settings() {
        let json = serde_json::json!({
            "id": "legacy-template",
            "name": "旧模板",
            "mode": "structured",
            "version": 1,
            "size": { "widthMm": 50, "heightMm": 30, "dpi": 203 },
            "layout": {},
            "params": [],
            "components": [],
            "createdAt": "2026-05-10T12:00:00+08:00",
            "updatedAt": "2026-05-10T12:00:00+08:00"
        });

        let template: LabelTemplate = serde_json::from_value(json).expect("旧模板应保持兼容");

        assert!(template.print_settings.is_none());
        assert!(matches!(template.layout, LabelLayout { .. }));
    }

    #[test]
    fn normalizes_empty_print_data_to_single_blank_item() {
        let items = normalize_print_data(&[]);

        assert_eq!(items.len(), 1);
        assert_eq!(items[0], serde_json::json!({}));
    }

    #[test]
    fn rejects_zero_copies() {
        assert!(validate_copies(0).is_err());
        assert!(validate_copies(1).is_ok());
    }

    fn print_request_without_options() -> CreatePrintJobRequest {
        CreatePrintJobRequest {
            printer_name: "Xprinter XP-D35E".to_string(),
            template_id: Some("asset-50x30".to_string()),
            html: None,
            css: None,
            copies: 1,
            data: Vec::new(),
            options: PrintJobOptions {
                rotation: Some(90),
                ..PrintJobOptions::default()
            },
        }
    }
}

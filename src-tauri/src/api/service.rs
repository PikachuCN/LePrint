use std::net::SocketAddr;

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use serde::Serialize;
use tracing::{error, info};

use crate::print::{
    backend::{PrinterInfo, PrinterQueueJob, PrinterQueueJobStatus, PrinterStatus},
    winspool::{list_all_printer_queue_jobs, WindowsPrinterBackend},
};
use crate::url_scheme::{self, UrlSchemeStatus};
use crate::{print::backend::PrinterBackend, storage::db::PrintHistoryItem};

use super::routes::{self, ApiState};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInfoResponse {
    pub version: &'static str,
    pub protocols: Vec<&'static str>,
    pub host: &'static str,
    pub port: u16,
    pub https_enabled: bool,
    pub wss_enabled: bool,
    pub deep_link: &'static str,
    pub portable: bool,
    pub single_exe: bool,
    pub webview: &'static str,
    pub platform: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOverviewResponse {
    pub service: ServiceOverviewService,
    pub printers: ServiceOverviewPrinters,
    pub printer_queue: ServiceOverviewPrinterQueue,
    pub history: ServiceOverviewHistory,
    pub templates: ServiceOverviewTemplates,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOverviewService {
    pub version: &'static str,
    pub base_url: &'static str,
    pub host: &'static str,
    pub port: u16,
    pub portable: bool,
    pub single_exe: bool,
    pub webview: &'static str,
    pub platform: &'static str,
    pub started_at: String,
    pub server_time: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOverviewPrinters {
    pub total: usize,
    pub ready: usize,
    pub warning: usize,
    pub offline: usize,
    pub default_printer: Option<String>,
    pub abnormal: Vec<PrinterDiagnostic>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterDiagnostic {
    pub name: String,
    pub is_default: bool,
    pub driver_name: String,
    pub port_name: String,
    pub status: PrinterStatus,
    pub status_flags: Vec<String>,
    pub status_messages: Vec<String>,
    pub queue_job_count: u32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOverviewPrinterQueue {
    pub total_jobs: usize,
    pub error_jobs: usize,
    pub paused_jobs: usize,
    pub printing_jobs: usize,
    pub blocked_jobs: usize,
    pub active_leprint_jobs: usize,
    pub jobs: Vec<PrinterQueueJob>,
    pub read_error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOverviewHistory {
    pub today_total: u32,
    pub today_completed: u32,
    pub today_failed: u32,
    pub today_cancelled: u32,
    pub success_rate: f64,
    pub recent_failures: Vec<PrintHistoryItem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceOverviewTemplates {
    pub total: usize,
    pub structured: usize,
    pub html: usize,
    pub with_print_settings: usize,
}

pub fn spawn_local_api(state: ApiState) {
    tauri::async_runtime::spawn(async {
        if let Err(error) = run_local_api(state).await {
            error!(%error, "本地 API 服务启动失败。");
        }
    });
}

async fn run_local_api(state: ApiState) -> Result<(), std::io::Error> {
    let address = SocketAddr::from(([127, 0, 0, 1], 17888));
    let listener = tokio::net::TcpListener::bind(address).await?;
    info!(%address, "本地 API 服务已启动。");
    axum::serve(listener, routes::router(state)).await
}

pub async fn info() -> Json<ServiceInfoResponse> {
    Json(ServiceInfoResponse {
        version: env!("CARGO_PKG_VERSION"),
        protocols: vec!["http", "ws"],
        host: "127.0.0.1",
        port: 17888,
        https_enabled: false,
        wss_enabled: false,
        deep_link: "labelprint://open",
        portable: true,
        single_exe: true,
        webview: "WebView2",
        platform: std::env::consts::OS,
    })
}

pub async fn overview(
    State(state): State<ApiState>,
) -> Result<Json<ServiceOverviewResponse>, Response> {
    let backend = WindowsPrinterBackend;
    let printers = backend
        .list_printers()
        .map_err(|message| error_response(StatusCode::INTERNAL_SERVER_ERROR, message))?;
    let queue_result = list_all_printer_queue_jobs();
    let templates = state
        .database
        .list_templates()
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    let today_prefix = Utc::now().format("%Y-%m-%d").to_string();
    let history = state
        .database
        .print_history_overview(&today_prefix)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?;
    let active_leprint_jobs = state.job_queue.list().len();
    let (queue_jobs, read_error) = match queue_result {
        Ok(jobs) => (jobs, None),
        Err(error) => (Vec::new(), Some(error)),
    };

    Ok(Json(ServiceOverviewResponse {
        service: ServiceOverviewService {
            version: env!("CARGO_PKG_VERSION"),
            base_url: "http://127.0.0.1:17888/api/v1",
            host: "127.0.0.1",
            port: 17888,
            portable: true,
            single_exe: true,
            webview: "WebView2",
            platform: std::env::consts::OS,
            started_at: state.started_at,
            server_time: Utc::now().to_rfc3339(),
        },
        printers: summarize_printers(&printers),
        printer_queue: summarize_printer_queue(queue_jobs, read_error, active_leprint_jobs),
        history: ServiceOverviewHistory {
            today_total: history.today_total,
            today_completed: history.today_completed,
            today_failed: history.today_failed,
            today_cancelled: history.today_cancelled,
            success_rate: history.success_rate,
            recent_failures: history.recent_failures,
        },
        templates: ServiceOverviewTemplates {
            total: templates.len(),
            structured: templates
                .iter()
                .filter(|template| {
                    matches!(
                        template.mode,
                        crate::template::schema::TemplateMode::Structured
                    )
                })
                .count(),
            html: templates
                .iter()
                .filter(|template| {
                    matches!(template.mode, crate::template::schema::TemplateMode::Html)
                })
                .count(),
            with_print_settings: templates
                .iter()
                .filter(|template| template.print_settings.is_some())
                .count(),
        },
    }))
}

pub async fn url_scheme_status() -> Result<Json<UrlSchemeStatus>, Response> {
    url_scheme::status()
        .map(Json)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))
}

pub async fn register_url_scheme() -> Result<Json<UrlSchemeStatus>, Response> {
    url_scheme::register()
        .map(Json)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))
}

pub async fn unregister_url_scheme() -> Result<Json<UrlSchemeStatus>, Response> {
    url_scheme::unregister()
        .map(Json)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error))
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, message).into_response()
}

fn summarize_printers(printers: &[PrinterInfo]) -> ServiceOverviewPrinters {
    let ready = printers
        .iter()
        .filter(|printer| printer.status == PrinterStatus::Ready)
        .count();
    let offline = printers
        .iter()
        .filter(|printer| printer.status == PrinterStatus::Offline)
        .count();
    let abnormal = printers
        .iter()
        .filter(|printer| is_abnormal_printer(printer))
        .map(|printer| PrinterDiagnostic {
            name: printer.name.clone(),
            is_default: printer.is_default,
            driver_name: printer.driver_name.clone(),
            port_name: printer.port_name.clone(),
            status: printer.status.clone(),
            status_flags: printer.status_flags.clone(),
            status_messages: printer.status_messages.clone(),
            queue_job_count: printer.queue_job_count,
        })
        .collect::<Vec<_>>();
    let default_printer = printers
        .iter()
        .find(|printer| printer.is_default)
        .map(|printer| printer.name.clone());

    ServiceOverviewPrinters {
        total: printers.len(),
        ready,
        warning: abnormal.len().saturating_sub(offline),
        offline,
        default_printer,
        abnormal,
    }
}

fn summarize_printer_queue(
    jobs: Vec<PrinterQueueJob>,
    read_error: Option<String>,
    active_leprint_jobs: usize,
) -> ServiceOverviewPrinterQueue {
    let error_jobs = jobs
        .iter()
        .filter(|job| job.status == PrinterQueueJobStatus::Error)
        .count();
    let paused_jobs = jobs
        .iter()
        .filter(|job| job.status == PrinterQueueJobStatus::Paused)
        .count();
    let printing_jobs = jobs
        .iter()
        .filter(|job| job.status == PrinterQueueJobStatus::Printing)
        .count();
    let blocked_jobs = jobs
        .iter()
        .filter(|job| job.status == PrinterQueueJobStatus::Blocked)
        .count();

    ServiceOverviewPrinterQueue {
        total_jobs: jobs.len(),
        error_jobs,
        paused_jobs,
        printing_jobs,
        blocked_jobs,
        active_leprint_jobs,
        jobs: jobs.into_iter().filter(is_visible_queue_job).collect(),
        read_error,
    }
}

fn is_abnormal_printer(printer: &PrinterInfo) -> bool {
    matches!(
        printer.status,
        PrinterStatus::Paused
            | PrinterStatus::Offline
            | PrinterStatus::Error
            | PrinterStatus::Unknown
    ) || printer.status_messages.iter().any(|message| {
        !matches!(
            message.as_str(),
            "正在打印" | "正在处理" | "打印机忙碌" | "正在等待" | "正在传输数据" | "节能状态"
        )
    })
}

fn is_visible_queue_job(job: &PrinterQueueJob) -> bool {
    matches!(
        job.status,
        PrinterQueueJobStatus::Error
            | PrinterQueueJobStatus::Paused
            | PrinterQueueJobStatus::Blocked
            | PrinterQueueJobStatus::Printing
            | PrinterQueueJobStatus::Spooling
    ) || job.leprint_job_id.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn printer(name: &str, status: PrinterStatus, messages: Vec<&str>) -> PrinterInfo {
        PrinterInfo {
            name: name.to_string(),
            is_default: false,
            driver_name: "driver".to_string(),
            port_name: "USB001".to_string(),
            status,
            status_flags: Vec::new(),
            status_messages: messages.into_iter().map(ToString::to_string).collect(),
            queue_job_count: 0,
        }
    }

    #[test]
    fn summarize_printers_counts_abnormal_devices() {
        let printers = vec![
            printer("ready", PrinterStatus::Ready, Vec::new()),
            printer("offline", PrinterStatus::Offline, vec!["打印机离线"]),
            printer("paper", PrinterStatus::Ready, vec!["缺纸"]),
        ];

        let summary = summarize_printers(&printers);

        assert_eq!(summary.total, 3);
        assert_eq!(summary.ready, 2);
        assert_eq!(summary.offline, 1);
        assert_eq!(summary.abnormal.len(), 2);
    }

    #[test]
    fn summarize_queue_counts_error_and_blocked_jobs() {
        let jobs = vec![
            PrinterQueueJob {
                printer_name: "P1".to_string(),
                job_id: 1,
                document_name: "LePrint job_1".to_string(),
                status: PrinterQueueJobStatus::Error,
                status_flags: Vec::new(),
                status_messages: vec!["缺纸".to_string()],
                status_text: None,
                total_pages: 1,
                pages_printed: 0,
                leprint_job_id: Some("job_1".to_string()),
            },
            PrinterQueueJob {
                printer_name: "P1".to_string(),
                job_id: 2,
                document_name: "其他文档".to_string(),
                status: PrinterQueueJobStatus::Blocked,
                status_flags: Vec::new(),
                status_messages: Vec::new(),
                status_text: None,
                total_pages: 1,
                pages_printed: 0,
                leprint_job_id: None,
            },
        ];

        let summary = summarize_printer_queue(jobs, None, 1);

        assert_eq!(summary.error_jobs, 1);
        assert_eq!(summary.blocked_jobs, 1);
        assert_eq!(summary.jobs.len(), 2);
    }
}

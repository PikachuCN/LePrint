use axum::{extract::Path, http::StatusCode, response::Response, Json};
use serde::Serialize;

use crate::error::{self, ErrorCode};
use crate::print::backend::PrinterBackend;
use crate::print::{
    backend::{PrinterCapabilities, PrinterInfo},
    winspool::{clear_printer_queue, WindowsPrinterBackend},
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterListResponse {
    pub items: Vec<PrinterInfo>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClearQueueResponse {
    pub printer_name: String,
    pub deleted: u32,
}

pub async fn list() -> Result<Json<PrinterListResponse>, Response> {
    let backend = WindowsPrinterBackend;
    let items = backend.list_printers().map_err(|message| {
        error::api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorCode::InternalError,
            message,
        )
    })?;

    Ok(Json(PrinterListResponse { items }))
}

pub async fn capabilities(
    Path(printer_name): Path<String>,
) -> Result<Json<PrinterCapabilities>, Response> {
    let backend = WindowsPrinterBackend;
    let capabilities = backend.get_capabilities(&printer_name).map_err(|message| {
        error::api_error_with_details(
            StatusCode::NOT_FOUND,
            ErrorCode::PrinterNotFound,
            message,
            serde_json::json!({ "printerName": printer_name }),
        )
    })?;

    Ok(Json(capabilities))
}

pub async fn clear_queue(
    Path(printer_name): Path<String>,
) -> Result<Json<ClearQueueResponse>, Response> {
    let deleted = clear_printer_queue(&printer_name).map_err(|message| {
        error::api_error_with_details(
            StatusCode::BAD_REQUEST,
            ErrorCode::InternalError,
            message,
            serde_json::json!({ "printerName": printer_name }),
        )
    })?;

    Ok(Json(ClearQueueResponse {
        printer_name,
        deleted,
    }))
}

use axum::{extract::Path, http::StatusCode, response::Response, Json};
use serde::Serialize;

use crate::error::{self, ErrorCode};
use crate::print::backend::PrinterBackend;
use crate::print::{
    backend::{PrinterCapabilities, PrinterInfo},
    winspool::WindowsPrinterBackend,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterListResponse {
    pub items: Vec<PrinterInfo>,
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

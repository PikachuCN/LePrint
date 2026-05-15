use axum::{extract::Path, http::StatusCode, response::Response, Json};
use serde::Serialize;

use crate::error::{self, ErrorCode};
use crate::print::backend::PrinterBackend;
use crate::print::{
    backend::{PrinterCapabilities, PrinterInfo},
    winspool::{
        clear_printer_queue, open_printer_preferences, open_printer_properties,
        WindowsPrinterBackend,
    },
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenPrinterDialogResponse {
    pub printer_name: String,
    pub dialog: &'static str,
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

pub async fn open_preferences(
    Path(printer_name): Path<String>,
) -> Result<Json<OpenPrinterDialogResponse>, Response> {
    open_printer_preferences(&printer_name)
        .map_err(|message| printer_dialog_error(message, &printer_name))?;

    Ok(Json(OpenPrinterDialogResponse {
        printer_name,
        dialog: "preferences",
    }))
}

pub async fn open_properties(
    Path(printer_name): Path<String>,
) -> Result<Json<OpenPrinterDialogResponse>, Response> {
    open_printer_properties(&printer_name)
        .map_err(|message| printer_dialog_error(message, &printer_name))?;

    Ok(Json(OpenPrinterDialogResponse {
        printer_name,
        dialog: "properties",
    }))
}

fn printer_dialog_error(message: String, printer_name: &str) -> Response {
    let (status, code) = if message.starts_with("未找到打印机") {
        (StatusCode::NOT_FOUND, ErrorCode::PrinterNotFound)
    } else {
        (StatusCode::BAD_REQUEST, ErrorCode::InternalError)
    };

    error::api_error_with_details(
        status,
        code,
        message,
        serde_json::json!({ "printerName": printer_name }),
    )
}

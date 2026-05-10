use axum::{
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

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
    let items = backend
        .list_printers()
        .map_err(|message| error_response(StatusCode::INTERNAL_SERVER_ERROR, message))?;

    Ok(Json(PrinterListResponse { items }))
}

pub async fn capabilities(
    Path(printer_name): Path<String>,
) -> Result<Json<PrinterCapabilities>, Response> {
    let backend = WindowsPrinterBackend;
    let capabilities = backend
        .get_capabilities(&printer_name)
        .map_err(|message| error_response(StatusCode::NOT_FOUND, message))?;

    Ok(Json(capabilities))
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, message).into_response()
}

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;

use crate::{api::routes::ApiState, storage::db::PrinterCalibration};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationQuery {
    pub printer_name: String,
    pub paper_key: String,
    pub dpi: u32,
}

pub async fn get(
    State(state): State<ApiState>,
    Query(query): Query<CalibrationQuery>,
) -> Result<Json<PrinterCalibration>, Response> {
    let calibration = state
        .database
        .get_printer_calibration(&query.printer_name, &query.paper_key, query.dpi)
        .map_err(|error| error_response(StatusCode::INTERNAL_SERVER_ERROR, error.to_string()))?
        .unwrap_or_else(|| {
            PrinterCalibration::default_for(query.printer_name, query.paper_key, query.dpi)
        });

    Ok(Json(calibration))
}

pub async fn save(
    State(state): State<ApiState>,
    Json(calibration): Json<PrinterCalibration>,
) -> Result<Json<PrinterCalibration>, Response> {
    state
        .database
        .upsert_printer_calibration(&calibration)
        .map_err(|error| error_response(StatusCode::BAD_REQUEST, error.to_string()))?;

    Ok(Json(calibration))
}

fn error_response(status: StatusCode, message: String) -> Response {
    (status, message).into_response()
}

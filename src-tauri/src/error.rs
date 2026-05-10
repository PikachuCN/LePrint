use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use serde_json::{json, Value};

// 这里保留完整错误码集合，部分错误码会在后续 WebView2 捕获、HTTPS 和真实驱动能力阶段逐步接入。
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    ServiceNotReady,
    Unauthorized,
    ForbiddenOrigin,
    InvalidTemplate,
    InvalidData,
    TemplateNotFound,
    PrinterNotFound,
    PrinterOffline,
    PaperNotSupported,
    CustomPaperFailed,
    Webview2NotFound,
    Webview2InstallFailed,
    RenderTimeout,
    WebviewCaptureFailed,
    BitmapProcessFailed,
    GdiStartDocFailed,
    GdiStartPageFailed,
    GdiDrawFailed,
    GdiEndDocFailed,
    JobCancelled,
    InternalError,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiErrorBody {
    pub ok: bool,
    pub error: ApiError,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    pub code: ErrorCode,
    pub message: String,
    pub details: Value,
}

pub fn api_error(
    status: StatusCode,
    code: ErrorCode,
    message: impl Into<String>,
) -> axum::response::Response {
    (
        status,
        Json(ApiErrorBody {
            ok: false,
            error: ApiError {
                code,
                message: message.into(),
                details: json!({}),
            },
        }),
    )
        .into_response()
}

pub fn api_error_with_details(
    status: StatusCode,
    code: ErrorCode,
    message: impl Into<String>,
    details: Value,
) -> axum::response::Response {
    (
        status,
        Json(ApiErrorBody {
            ok: false,
            error: ApiError {
                code,
                message: message.into(),
                details,
            },
        }),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_code_serializes_as_required_format() {
        let value = serde_json::to_value(ErrorCode::PrinterNotFound).expect("序列化失败");

        assert_eq!(value, "PRINTER_NOT_FOUND");
    }
}

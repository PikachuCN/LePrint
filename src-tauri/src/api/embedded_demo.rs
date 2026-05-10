use axum::{
    http::{header, StatusCode},
    response::IntoResponse,
};

static DEMO_HTML: &str = include_str!("../../../demo/index.html");
static DEMO_CLIENT_JS: &str = include_str!("../../../demo/js/label-print-client.js");

pub async fn index() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        DEMO_HTML,
    )
}

pub async fn client_js() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        DEMO_CLIENT_JS,
    )
}

use axum::{
    http::{header, StatusCode},
    response::IntoResponse,
};

static DEMO_HTML: &str = include_str!("../../../demo/index.html");

pub async fn index() -> impl IntoResponse {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        DEMO_HTML,
    )
}

use serde::Serialize;

// 纸张尺寸统一使用毫米，避免前后端和打印驱动之间混用单位。
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperSize {
    pub width_mm: f64,
    pub height_mm: f64,
}

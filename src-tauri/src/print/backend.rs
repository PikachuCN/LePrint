use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterInfo {
    pub name: String,
    pub is_default: bool,
    pub driver_name: String,
    pub port_name: String,
    pub status: PrinterStatus,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterCapabilities {
    pub name: String,
    pub dpi: Dpi,
    pub papers: Vec<PaperInfo>,
    pub printable_area: PrintableArea,
    pub supports_custom_paper: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dpi {
    pub x: u32,
    pub y: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaperInfo {
    pub id: String,
    pub name: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintableArea {
    pub left_mm: f64,
    pub top_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PrinterStatus {
    Ready,
    Paused,
    Printing,
    Offline,
    Error,
    Unknown,
}

pub trait PrinterBackend {
    fn list_printers(&self) -> Result<Vec<PrinterInfo>, String>;
    fn get_capabilities(&self, printer_name: &str) -> Result<PrinterCapabilities, String>;
}

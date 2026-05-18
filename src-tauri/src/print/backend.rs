use serde::{Deserialize, Serialize};

use crate::{print::paper::PaperSize, render::bitmap_ops::Bitmap};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterInfo {
    pub name: String,
    pub is_default: bool,
    pub driver_name: String,
    pub port_name: String,
    pub status: PrinterStatus,
    pub status_flags: Vec<String>,
    pub status_messages: Vec<String>,
    pub queue_job_count: u32,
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

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterQueueJob {
    pub printer_name: String,
    pub job_id: u32,
    pub document_name: String,
    pub status: PrinterQueueJobStatus,
    pub status_flags: Vec<String>,
    pub status_messages: Vec<String>,
    pub status_text: Option<String>,
    pub total_pages: u32,
    pub pages_printed: u32,
    pub leprint_job_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PrinterQueueJobStatus {
    Queued,
    Spooling,
    Printing,
    Paused,
    Blocked,
    Error,
    Completed,
    Deleting,
    Unknown,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PrintSubmitMode {
    Compatibility,
    BitmapOnly,
    MonochromeOnly,
    ChromiumBitmap,
}

impl PrintSubmitMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compatibility => "compatibility",
            Self::BitmapOnly => "bitmapOnly",
            Self::MonochromeOnly => "monochromeOnly",
            Self::ChromiumBitmap => "chromiumBitmap",
        }
    }
}

impl Default for PrintSubmitMode {
    fn default() -> Self {
        Self::MonochromeOnly
    }
}

pub trait PrinterBackend {
    fn list_printers(&self) -> Result<Vec<PrinterInfo>, String>;
    fn get_capabilities(&self, printer_name: &str) -> Result<PrinterCapabilities, String>;
    #[allow(dead_code)]
    fn print_bitmap(&self, job: PrintBitmapJob) -> Result<PrintJobResult, String>;
    fn print_bitmap_batch(&self, job: PrintBitmapBatchJob) -> Result<PrintJobResult, String>;
    fn get_job_status(&self, job_id: &str) -> Result<PrintJobStatus, String>;
    fn cancel_job(&self, job_id: &str) -> Result<(), String>;
}

#[derive(Debug, Clone)]
pub struct PrintBitmapJob {
    pub job_id: String,
    pub printer_name: String,
    pub document_name: String,
    pub bitmap: Bitmap,
    pub copies: u32,
    pub paper_size: Option<PaperSize>,
    pub debug_grid: bool,
    pub submit_mode: PrintSubmitMode,
}

#[derive(Debug, Clone)]
pub struct PrintBitmapPage {
    pub item_index: usize,
    pub bitmap: Bitmap,
    pub paper_size: PaperSize,
}

#[derive(Debug, Clone)]
pub struct PrintBitmapBatchJob {
    pub job_id: String,
    pub printer_name: String,
    pub document_name: String,
    pub pages: Vec<PrintBitmapPage>,
    pub copies: u32,
    pub debug_grid: bool,
    pub submit_mode: PrintSubmitMode,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintJobResult {
    pub job_id: String,
    pub status: PrintJobStatus,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PrintJobStatus {
    Queued,
    Rendering,
    Spooling,
    Printing,
    Completed,
    Failed,
    Cancelled,
}

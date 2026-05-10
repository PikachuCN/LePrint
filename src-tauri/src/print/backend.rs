use serde::Serialize;

// 打印后端 trait 是真实 GDI 打印和测试 mock 的共同边界，会在打印机能力里程碑落地。
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterInfo {
    pub name: String,
    pub is_default: bool,
}

#[allow(dead_code)]
pub trait PrinterBackend {
    fn list_printers(&self) -> Result<Vec<PrinterInfo>, String>;
}

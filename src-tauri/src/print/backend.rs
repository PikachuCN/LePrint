use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterInfo {
    pub name: String,
    pub is_default: bool,
}

pub trait PrinterBackend {
    fn list_printers(&self) -> Result<Vec<PrinterInfo>, String>;
}

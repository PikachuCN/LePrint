use std::{ffi::OsString, os::windows::ffi::OsStringExt, ptr};

use windows_sys::Win32::Graphics::Printing::{
    EnumPrintersW, GetDefaultPrinterW, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL,
    PRINTER_INFO_2W, PRINTER_STATUS_ERROR, PRINTER_STATUS_OFFLINE, PRINTER_STATUS_PAUSED,
    PRINTER_STATUS_PRINTING,
};

use super::backend::{
    Dpi, PaperInfo, PrintBitmapJob, PrintJobResult, PrintJobStatus, PrintableArea, PrinterBackend,
    PrinterCapabilities, PrinterInfo, PrinterStatus,
};

pub struct WindowsPrinterBackend;

impl PrinterBackend for WindowsPrinterBackend {
    fn list_printers(&self) -> Result<Vec<PrinterInfo>, String> {
        list_printers()
    }

    fn get_capabilities(&self, printer_name: &str) -> Result<PrinterCapabilities, String> {
        let printers = list_printers()?;
        if !printers.iter().any(|printer| printer.name == printer_name) {
            return Err(format!("未找到打印机：{printer_name}"));
        }

        Ok(PrinterCapabilities {
            name: printer_name.to_string(),
            dpi: Dpi { x: 203, y: 203 },
            papers: vec![PaperInfo {
                id: "label_50x30".to_string(),
                name: "50mm x 30mm".to_string(),
                width_mm: 50.0,
                height_mm: 30.0,
                source: "default".to_string(),
            }],
            printable_area: PrintableArea {
                left_mm: 0.0,
                top_mm: 0.0,
                width_mm: 50.0,
                height_mm: 30.0,
            },
            supports_custom_paper: false,
        })
    }

    fn print_bitmap(&self, job: PrintBitmapJob) -> Result<PrintJobResult, String> {
        super::windows_gdi::print_bitmap(job)
    }

    fn get_job_status(&self, _job_id: &str) -> Result<PrintJobStatus, String> {
        Ok(PrintJobStatus::Completed)
    }

    fn cancel_job(&self, _job_id: &str) -> Result<(), String> {
        Err("当前阶段暂不支持取消 Windows GDI 直投任务".to_string())
    }
}

pub fn list_printers() -> Result<Vec<PrinterInfo>, String> {
    let default_printer = default_printer_name();
    let flags = PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS;
    let mut needed = 0;
    let mut returned = 0;

    unsafe {
        EnumPrintersW(
            flags,
            ptr::null(),
            2,
            ptr::null_mut(),
            0,
            &mut needed,
            &mut returned,
        );
    }

    if needed == 0 {
        return Ok(Vec::new());
    }

    let mut buffer = vec![0_u8; needed as usize];
    let ok = unsafe {
        EnumPrintersW(
            flags,
            ptr::null(),
            2,
            buffer.as_mut_ptr(),
            needed,
            &mut needed,
            &mut returned,
        )
    };

    if ok == 0 {
        return Err("枚举 Windows 打印机失败".to_string());
    }

    let printers = unsafe {
        std::slice::from_raw_parts(buffer.as_ptr() as *const PRINTER_INFO_2W, returned as usize)
    };

    Ok(printers
        .iter()
        .map(|printer| {
            let name = wide_ptr_to_string(printer.pPrinterName);
            PrinterInfo {
                is_default: default_printer.as_deref() == Some(name.as_str()),
                name,
                driver_name: wide_ptr_to_string(printer.pDriverName),
                port_name: wide_ptr_to_string(printer.pPortName),
                status: map_status(printer.Status),
            }
        })
        .collect())
}

fn default_printer_name() -> Option<String> {
    let mut needed = 0;

    unsafe {
        GetDefaultPrinterW(ptr::null_mut(), &mut needed);
    }

    if needed == 0 {
        return None;
    }

    let mut buffer = vec![0_u16; needed as usize];
    let ok = unsafe { GetDefaultPrinterW(buffer.as_mut_ptr(), &mut needed) };
    if ok == 0 {
        return None;
    }

    Some(wide_slice_to_string(&buffer))
}

fn wide_ptr_to_string(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }

    let mut len = 0;
    unsafe {
        while *ptr.add(len) != 0 {
            len += 1;
        }
        wide_slice_to_string(std::slice::from_raw_parts(ptr, len))
    }
}

fn wide_slice_to_string(slice: &[u16]) -> String {
    let end = slice
        .iter()
        .position(|value| *value == 0)
        .unwrap_or(slice.len());
    OsString::from_wide(&slice[..end])
        .to_string_lossy()
        .to_string()
}

fn map_status(status: u32) -> PrinterStatus {
    if status & PRINTER_STATUS_OFFLINE != 0 {
        return PrinterStatus::Offline;
    }
    if status & PRINTER_STATUS_ERROR != 0 {
        return PrinterStatus::Error;
    }
    if status & PRINTER_STATUS_PAUSED != 0 {
        return PrinterStatus::Paused;
    }
    if status & PRINTER_STATUS_PRINTING != 0 {
        return PrinterStatus::Printing;
    }
    if status == 0 {
        return PrinterStatus::Ready;
    }

    PrinterStatus::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_zero_means_ready() {
        assert_eq!(map_status(0), PrinterStatus::Ready);
    }

    #[test]
    fn offline_status_has_priority() {
        assert_eq!(
            map_status(PRINTER_STATUS_OFFLINE | PRINTER_STATUS_PRINTING),
            PrinterStatus::Offline
        );
    }
}

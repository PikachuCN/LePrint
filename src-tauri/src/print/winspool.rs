use std::{
    collections::HashSet,
    ffi::OsString,
    mem,
    os::windows::ffi::OsStringExt,
    process::{Command, Stdio},
    ptr,
};

use windows_sys::Win32::{
    Foundation::{GetLastError, POINT},
    Graphics::{
        Gdi::{
            CreateDCW, DeleteDC, GetDeviceCaps, HORZRES, LOGPIXELSX, LOGPIXELSY, PHYSICALOFFSETX,
            PHYSICALOFFSETY, VERTRES,
        },
        Printing::{
            ClosePrinter, EnumJobsW, EnumPrintersW, GetDefaultPrinterW, OpenPrinterW, SetJobW,
            JOB_CONTROL_DELETE, JOB_INFO_1W, JOB_STATUS_BLOCKED_DEVQ, JOB_STATUS_COMPLETE,
            JOB_STATUS_DELETED, JOB_STATUS_DELETING, JOB_STATUS_ERROR, JOB_STATUS_OFFLINE,
            JOB_STATUS_PAPEROUT, JOB_STATUS_PAUSED, JOB_STATUS_PRINTED, JOB_STATUS_PRINTING,
            JOB_STATUS_RENDERING_LOCALLY, JOB_STATUS_RESTART, JOB_STATUS_RETAINED,
            JOB_STATUS_SPOOLING, JOB_STATUS_USER_INTERVENTION, PRINTER_ACCESS_USE,
            PRINTER_DEFAULTSW, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL, PRINTER_HANDLE,
            PRINTER_INFO_2W, PRINTER_STATUS_BUSY, PRINTER_STATUS_DOOR_OPEN,
            PRINTER_STATUS_DRIVER_UPDATE_NEEDED, PRINTER_STATUS_ERROR, PRINTER_STATUS_INITIALIZING,
            PRINTER_STATUS_IO_ACTIVE, PRINTER_STATUS_MANUAL_FEED, PRINTER_STATUS_NOT_AVAILABLE,
            PRINTER_STATUS_NO_TONER, PRINTER_STATUS_OFFLINE, PRINTER_STATUS_OUTPUT_BIN_FULL,
            PRINTER_STATUS_OUT_OF_MEMORY, PRINTER_STATUS_PAGE_PUNT, PRINTER_STATUS_PAPER_JAM,
            PRINTER_STATUS_PAPER_OUT, PRINTER_STATUS_PAPER_PROBLEM, PRINTER_STATUS_PAUSED,
            PRINTER_STATUS_PENDING_DELETION, PRINTER_STATUS_POWER_SAVE, PRINTER_STATUS_PRINTING,
            PRINTER_STATUS_PROCESSING, PRINTER_STATUS_SERVER_OFFLINE,
            PRINTER_STATUS_SERVER_UNKNOWN, PRINTER_STATUS_TONER_LOW,
            PRINTER_STATUS_USER_INTERVENTION, PRINTER_STATUS_WAITING, PRINTER_STATUS_WARMING_UP,
        },
    },
    Storage::Xps::{
        DeviceCapabilitiesW, DC_MAXEXTENT, DC_MINEXTENT, DC_PAPERNAMES, DC_PAPERS, DC_PAPERSIZE,
    },
};

use super::backend::{
    Dpi, PaperInfo, PrintBitmapBatchJob, PrintBitmapJob, PrintJobResult, PrintJobStatus,
    PrintableArea, PrinterBackend, PrinterCapabilities, PrinterInfo, PrinterQueueJob,
    PrinterQueueJobStatus, PrinterStatus,
};

const MAX_ENUM_JOBS: u32 = 1024;

#[derive(Debug, Clone, Copy)]
struct StatusDefinition {
    bit: u32,
    name: &'static str,
    message: &'static str,
}

#[derive(Debug, Clone)]
struct PrinterQueueJobSnapshot {
    job_id: u32,
    document_name: String,
    status: u32,
    status_text: Option<String>,
    total_pages: u32,
    pages_printed: u32,
}

const PRINTER_STATUS_DEFINITIONS: &[StatusDefinition] = &[
    StatusDefinition {
        bit: PRINTER_STATUS_OFFLINE,
        name: "offline",
        message: "打印机离线",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_ERROR,
        name: "error",
        message: "打印机错误",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_PAUSED,
        name: "paused",
        message: "打印队列已暂停",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_PAPER_OUT,
        name: "paperOut",
        message: "缺纸",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_PAPER_JAM,
        name: "paperJam",
        message: "卡纸",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_PAPER_PROBLEM,
        name: "paperProblem",
        message: "纸张异常",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_USER_INTERVENTION,
        name: "userIntervention",
        message: "需要用户处理",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_DOOR_OPEN,
        name: "doorOpen",
        message: "机盖打开",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_MANUAL_FEED,
        name: "manualFeed",
        message: "等待手动进纸",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_OUTPUT_BIN_FULL,
        name: "outputBinFull",
        message: "出纸仓已满",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_NO_TONER,
        name: "noToner",
        message: "耗材用尽",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_TONER_LOW,
        name: "tonerLow",
        message: "耗材不足",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_OUT_OF_MEMORY,
        name: "outOfMemory",
        message: "打印机内存不足",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_NOT_AVAILABLE,
        name: "notAvailable",
        message: "打印机不可用",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_SERVER_OFFLINE,
        name: "serverOffline",
        message: "打印服务器离线",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_SERVER_UNKNOWN,
        name: "serverUnknown",
        message: "打印服务器状态未知",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_DRIVER_UPDATE_NEEDED,
        name: "driverUpdateNeeded",
        message: "需要更新打印机驱动",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_PENDING_DELETION,
        name: "pendingDeletion",
        message: "打印机正在删除",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_PRINTING,
        name: "printing",
        message: "正在打印",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_PROCESSING,
        name: "processing",
        message: "正在处理",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_BUSY,
        name: "busy",
        message: "打印机忙碌",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_WAITING,
        name: "waiting",
        message: "正在等待",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_INITIALIZING,
        name: "initializing",
        message: "正在初始化",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_WARMING_UP,
        name: "warmingUp",
        message: "正在预热",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_IO_ACTIVE,
        name: "ioActive",
        message: "正在传输数据",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_PAGE_PUNT,
        name: "pagePunt",
        message: "页面无法打印",
    },
    StatusDefinition {
        bit: PRINTER_STATUS_POWER_SAVE,
        name: "powerSave",
        message: "节能状态",
    },
];

const JOB_STATUS_DEFINITIONS: &[StatusDefinition] = &[
    StatusDefinition {
        bit: JOB_STATUS_ERROR,
        name: "error",
        message: "作业错误",
    },
    StatusDefinition {
        bit: JOB_STATUS_OFFLINE,
        name: "offline",
        message: "打印机离线",
    },
    StatusDefinition {
        bit: JOB_STATUS_PAPEROUT,
        name: "paperOut",
        message: "缺纸",
    },
    StatusDefinition {
        bit: JOB_STATUS_USER_INTERVENTION,
        name: "userIntervention",
        message: "需要用户处理",
    },
    StatusDefinition {
        bit: JOB_STATUS_BLOCKED_DEVQ,
        name: "blocked",
        message: "设备队列阻塞",
    },
    StatusDefinition {
        bit: JOB_STATUS_PAUSED,
        name: "paused",
        message: "作业已暂停",
    },
    StatusDefinition {
        bit: JOB_STATUS_SPOOLING,
        name: "spooling",
        message: "正在写入队列",
    },
    StatusDefinition {
        bit: JOB_STATUS_PRINTING,
        name: "printing",
        message: "正在打印",
    },
    StatusDefinition {
        bit: JOB_STATUS_RENDERING_LOCALLY,
        name: "renderingLocally",
        message: "正在本机渲染",
    },
    StatusDefinition {
        bit: JOB_STATUS_RESTART,
        name: "restart",
        message: "作业正在重启",
    },
    StatusDefinition {
        bit: JOB_STATUS_DELETING,
        name: "deleting",
        message: "作业正在删除",
    },
    StatusDefinition {
        bit: JOB_STATUS_DELETED,
        name: "deleted",
        message: "作业已删除",
    },
    StatusDefinition {
        bit: JOB_STATUS_PRINTED,
        name: "printed",
        message: "作业已打印",
    },
    StatusDefinition {
        bit: JOB_STATUS_COMPLETE,
        name: "complete",
        message: "作业已完成",
    },
    StatusDefinition {
        bit: JOB_STATUS_RETAINED,
        name: "retained",
        message: "作业已保留",
    },
];

pub struct WindowsPrinterBackend;

impl PrinterBackend for WindowsPrinterBackend {
    fn list_printers(&self) -> Result<Vec<PrinterInfo>, String> {
        list_printers()
    }

    fn get_capabilities(&self, printer_name: &str) -> Result<PrinterCapabilities, String> {
        let printers = list_printers()?;
        let printer = printers
            .iter()
            .find(|printer| printer.name == printer_name)
            .ok_or_else(|| format!("未找到打印机：{printer_name}"))?;
        let dpi = query_printer_dpi(printer_name).unwrap_or(Dpi { x: 203, y: 203 });
        let papers = query_driver_papers(printer).unwrap_or_else(|message| {
            tracing::warn!("读取打印机纸张失败，使用默认纸张：{message}");
            Vec::new()
        });
        let papers = if papers.is_empty() {
            default_papers()
        } else {
            papers
        };
        let printable_area =
            query_printable_area(printer_name, &dpi).unwrap_or_else(|| PrintableArea {
                left_mm: 0.0,
                top_mm: 0.0,
                width_mm: papers[0].width_mm,
                height_mm: papers[0].height_mm,
            });

        Ok(PrinterCapabilities {
            name: printer_name.to_string(),
            dpi,
            papers,
            printable_area,
            supports_custom_paper: query_custom_extent(printer),
        })
    }

    fn print_bitmap(&self, job: PrintBitmapJob) -> Result<PrintJobResult, String> {
        super::windows_gdi::print_bitmap(job)
    }

    fn print_bitmap_batch(&self, job: PrintBitmapBatchJob) -> Result<PrintJobResult, String> {
        super::windows_gdi::print_bitmap_batch(job)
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
                status_flags: printer_status_flags(printer.Status),
                status_messages: printer_status_messages(printer.Status),
                queue_job_count: printer.cJobs,
            }
        })
        .collect())
}

pub fn list_printer_queue_jobs(printer_name: &str) -> Result<Vec<PrinterQueueJob>, String> {
    let printer_name_wide = to_wide(printer_name);
    let mut printer = PrinterHandle::open(&printer_name_wide)?;
    let jobs = enum_jobs(&mut printer, printer_name)?;

    Ok(jobs
        .iter()
        .map(|job| PrinterQueueJob {
            printer_name: printer_name.to_string(),
            job_id: job.job_id,
            document_name: job.document_name.clone(),
            status: map_job_status(job.status),
            status_flags: job_status_flags(job.status),
            status_messages: job_status_messages(job.status, job.status_text.as_deref()),
            status_text: job.status_text.clone(),
            total_pages: job.total_pages,
            pages_printed: job.pages_printed,
            leprint_job_id: extract_leprint_job_id(&job.document_name),
        })
        .collect())
}

pub fn list_all_printer_queue_jobs() -> Result<Vec<PrinterQueueJob>, String> {
    let printers = list_printers()?;
    let mut jobs = Vec::new();
    for printer in printers {
        match list_printer_queue_jobs(&printer.name) {
            Ok(mut printer_jobs) => jobs.append(&mut printer_jobs),
            Err(error) => {
                tracing::warn!(printer_name = %printer.name, %error, "读取打印机队列失败。");
            }
        }
    }

    Ok(jobs)
}

pub fn clear_printer_queue(printer_name: &str) -> Result<u32, String> {
    let printer_name_wide = to_wide(printer_name);
    let mut printer = PrinterHandle::open(&printer_name_wide)?;
    let jobs = enum_jobs(&mut printer, printer_name)?;
    let mut deleted = 0_u32;
    let mut failures = Vec::new();
    for job in &jobs {
        let ok = unsafe {
            SetJobW(
                printer.raw(),
                job.job_id,
                0,
                ptr::null(),
                JOB_CONTROL_DELETE,
            )
        };
        if ok == 0 {
            failures.push((job.job_id, unsafe { GetLastError() }));
        } else {
            deleted += 1;
        }
    }

    if failures.is_empty() {
        Ok(deleted)
    } else {
        Err(format!(
            "已删除 {deleted} 个作业，但以下作业删除失败：{}",
            failures
                .iter()
                .map(|(job_id, error)| format!("{job_id}(错误码 {error})"))
                .collect::<Vec<_>>()
                .join(", ")
        ))
    }
}

pub fn open_printer_preferences(printer_name: &str) -> Result<(), String> {
    open_printui_dialog(printer_name, PrinterDialogKind::Preferences)
}

pub fn open_printer_properties(printer_name: &str) -> Result<(), String> {
    open_printui_dialog(printer_name, PrinterDialogKind::Properties)
}

fn open_printui_dialog(printer_name: &str, dialog: PrinterDialogKind) -> Result<(), String> {
    if printer_name.trim().is_empty() {
        return Err("打印机名称不能为空".to_string());
    }
    ensure_printer_exists(printer_name)?;

    Command::new("rundll32.exe")
        .args(printui_args(printer_name, dialog))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("打开打印机{}失败：{error}", dialog.label()))?;

    Ok(())
}

fn ensure_printer_exists(printer_name: &str) -> Result<(), String> {
    let printers = list_printers()?;
    if printers.iter().any(|printer| printer.name == printer_name) {
        Ok(())
    } else {
        Err(format!("未找到打印机：{printer_name}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrinterDialogKind {
    Preferences,
    Properties,
}

impl PrinterDialogKind {
    fn base_parameter(self) -> &'static str {
        match self {
            Self::Preferences => "/e",
            Self::Properties => "/p",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Preferences => "首选项",
            Self::Properties => "属性",
        }
    }
}

fn printui_args(printer_name: &str, dialog: PrinterDialogKind) -> Vec<String> {
    vec![
        "printui.dll,PrintUIEntry".to_string(),
        dialog.base_parameter().to_string(),
        "/n".to_string(),
        printer_name.to_string(),
    ]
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

fn optional_wide_ptr_to_string(ptr: *const u16) -> Option<String> {
    let value = wide_ptr_to_string(ptr);
    (!value.trim().is_empty()).then_some(value)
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

fn enum_jobs(
    printer: &mut PrinterHandle,
    printer_name: &str,
) -> Result<Vec<PrinterQueueJobSnapshot>, String> {
    let mut needed = 0_u32;
    let mut returned = 0_u32;

    unsafe {
        EnumJobsW(
            printer.raw(),
            0,
            MAX_ENUM_JOBS,
            1,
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
        EnumJobsW(
            printer.raw(),
            0,
            MAX_ENUM_JOBS,
            1,
            buffer.as_mut_ptr(),
            needed,
            &mut needed,
            &mut returned,
        )
    };
    if ok == 0 {
        return Err(format!("读取打印机“{printer_name}”队列失败"));
    }

    let job_size = mem::size_of::<JOB_INFO_1W>();
    if buffer.len() < returned as usize * job_size {
        return Err("Windows 返回的打印队列数据长度异常".to_string());
    }

    let jobs = unsafe {
        std::slice::from_raw_parts(buffer.as_ptr().cast::<JOB_INFO_1W>(), returned as usize)
    };
    Ok(jobs
        .iter()
        .map(|job| PrinterQueueJobSnapshot {
            job_id: job.JobId,
            document_name: wide_ptr_to_string(job.pDocument),
            status: job.Status,
            status_text: optional_wide_ptr_to_string(job.pStatus),
            total_pages: job.TotalPages,
            pages_printed: job.PagesPrinted,
        })
        .collect())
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

fn printer_status_flags(status: u32) -> Vec<String> {
    status_flag_names(status, PRINTER_STATUS_DEFINITIONS)
}

fn printer_status_messages(status: u32) -> Vec<String> {
    let mut messages = status_messages(status, PRINTER_STATUS_DEFINITIONS);
    if messages.is_empty() && status != 0 {
        messages.push("Windows 未返回详细原因".to_string());
    }
    messages
}

fn map_job_status(status: u32) -> PrinterQueueJobStatus {
    if has_any_status(
        status,
        &[
            JOB_STATUS_ERROR,
            JOB_STATUS_OFFLINE,
            JOB_STATUS_PAPEROUT,
            JOB_STATUS_USER_INTERVENTION,
        ],
    ) {
        return PrinterQueueJobStatus::Error;
    }
    if status & JOB_STATUS_BLOCKED_DEVQ != 0 {
        return PrinterQueueJobStatus::Blocked;
    }
    if status & JOB_STATUS_PAUSED != 0 {
        return PrinterQueueJobStatus::Paused;
    }
    if has_any_status(status, &[JOB_STATUS_DELETING, JOB_STATUS_DELETED]) {
        return PrinterQueueJobStatus::Deleting;
    }
    if status & JOB_STATUS_PRINTING != 0 {
        return PrinterQueueJobStatus::Printing;
    }
    if has_any_status(
        status,
        &[
            JOB_STATUS_SPOOLING,
            JOB_STATUS_RENDERING_LOCALLY,
            JOB_STATUS_RESTART,
        ],
    ) {
        return PrinterQueueJobStatus::Spooling;
    }
    if has_any_status(
        status,
        &[JOB_STATUS_PRINTED, JOB_STATUS_COMPLETE, JOB_STATUS_RETAINED],
    ) {
        return PrinterQueueJobStatus::Completed;
    }
    if status == 0 {
        return PrinterQueueJobStatus::Queued;
    }

    PrinterQueueJobStatus::Unknown
}

fn job_status_flags(status: u32) -> Vec<String> {
    status_flag_names(status, JOB_STATUS_DEFINITIONS)
}

fn job_status_messages(status: u32, status_text: Option<&str>) -> Vec<String> {
    let mut messages = status_messages(status, JOB_STATUS_DEFINITIONS);
    if let Some(status_text) = status_text {
        let trimmed = status_text.trim();
        if !trimmed.is_empty() && !messages.iter().any(|message| message == trimmed) {
            messages.push(trimmed.to_string());
        }
    }
    if messages.is_empty() && status != 0 {
        messages.push("Windows 未返回详细原因".to_string());
    }
    messages
}

fn status_flag_names(status: u32, definitions: &[StatusDefinition]) -> Vec<String> {
    definitions
        .iter()
        .filter(|definition| status & definition.bit != 0)
        .map(|definition| definition.name.to_string())
        .collect()
}

fn status_messages(status: u32, definitions: &[StatusDefinition]) -> Vec<String> {
    definitions
        .iter()
        .filter(|definition| status & definition.bit != 0)
        .map(|definition| definition.message.to_string())
        .collect()
}

fn has_any_status(status: u32, bits: &[u32]) -> bool {
    bits.iter().any(|bit| status & *bit != 0)
}

fn extract_leprint_job_id(document_name: &str) -> Option<String> {
    document_name
        .split_whitespace()
        .find(|part| part.starts_with("job_"))
        .map(ToString::to_string)
}

fn query_driver_papers(printer: &PrinterInfo) -> Result<Vec<PaperInfo>, String> {
    let count = device_capabilities(printer, DC_PAPERS, ptr::null_mut());
    if count <= 0 {
        return Err("打印机驱动未返回纸张数量".to_string());
    }

    let count = count as usize;
    let mut paper_ids = vec![0_u16; count];
    if device_capabilities(printer, DC_PAPERS, paper_ids.as_mut_ptr()) <= 0 {
        return Err("读取打印机纸张编号失败".to_string());
    }

    let mut paper_names = vec![0_u16; count * 64];
    let has_names = device_capabilities(printer, DC_PAPERNAMES, paper_names.as_mut_ptr()) > 0;

    let mut paper_sizes = vec![POINT { x: 0, y: 0 }; count];
    let has_sizes = device_capabilities(
        printer,
        DC_PAPERSIZE,
        paper_sizes.as_mut_ptr().cast::<u16>(),
    ) > 0;
    if !has_sizes {
        return Err("读取打印机纸张尺寸失败".to_string());
    }

    let mut seen = HashSet::new();
    let mut papers = Vec::new();
    for index in 0..count {
        let size = paper_sizes[index];
        let width_mm = tenths_mm_to_mm(size.x);
        let height_mm = tenths_mm_to_mm(size.y);
        if width_mm <= 0.0 || height_mm <= 0.0 {
            continue;
        }

        let code = paper_ids[index];
        let key = format!("driver_{code}_{}", paper_size_key(width_mm, height_mm));
        if !seen.insert(key.clone()) {
            continue;
        }

        let name = if has_names {
            paper_name_from_slots(&paper_names, index).unwrap_or_else(|| format!("驱动纸张 {code}"))
        } else {
            format!("驱动纸张 {code}")
        };
        papers.push(PaperInfo {
            id: key,
            name,
            width_mm,
            height_mm,
            source: "driver".to_string(),
        });
    }

    if papers.is_empty() {
        Err("打印机驱动返回的纸张尺寸不可用".to_string())
    } else {
        Ok(papers)
    }
}

fn query_printer_dpi(printer_name: &str) -> Option<Dpi> {
    with_printer_dc(printer_name, |hdc| {
        let x = unsafe { GetDeviceCaps(hdc, LOGPIXELSX as i32) };
        let y = unsafe { GetDeviceCaps(hdc, LOGPIXELSY as i32) };
        (x > 0 && y > 0).then_some(Dpi {
            x: x as u32,
            y: y as u32,
        })
    })
    .flatten()
}

fn query_printable_area(printer_name: &str, dpi: &Dpi) -> Option<PrintableArea> {
    with_printer_dc(printer_name, |hdc| {
        let left_px = unsafe { GetDeviceCaps(hdc, PHYSICALOFFSETX as i32) };
        let top_px = unsafe { GetDeviceCaps(hdc, PHYSICALOFFSETY as i32) };
        let width_px = unsafe { GetDeviceCaps(hdc, HORZRES as i32) };
        let height_px = unsafe { GetDeviceCaps(hdc, VERTRES as i32) };
        if width_px <= 0 || height_px <= 0 || dpi.x == 0 || dpi.y == 0 {
            return None;
        }

        Some(PrintableArea {
            left_mm: px_to_mm(left_px.max(0), dpi.x),
            top_mm: px_to_mm(top_px.max(0), dpi.y),
            width_mm: px_to_mm(width_px, dpi.x),
            height_mm: px_to_mm(height_px, dpi.y),
        })
    })
    .flatten()
}

fn query_custom_extent(printer: &PrinterInfo) -> bool {
    let mut min_extent = POINT { x: 0, y: 0 };
    let mut max_extent = POINT { x: 0, y: 0 };
    let has_min = device_capabilities(
        printer,
        DC_MINEXTENT,
        (&mut min_extent as *mut POINT).cast::<u16>(),
    ) > 0;
    let has_max = device_capabilities(
        printer,
        DC_MAXEXTENT,
        (&mut max_extent as *mut POINT).cast::<u16>(),
    ) > 0;

    has_min
        && has_max
        && min_extent.x > 0
        && min_extent.y > 0
        && max_extent.x >= min_extent.x
        && max_extent.y >= min_extent.y
}

fn with_printer_dc<T>(
    printer_name: &str,
    read: impl FnOnce(*mut std::ffi::c_void) -> T,
) -> Option<T> {
    let printer_name = to_wide(printer_name);
    let hdc = unsafe { CreateDCW(ptr::null(), printer_name.as_ptr(), ptr::null(), ptr::null()) };
    if hdc.is_null() {
        return None;
    }

    let result = read(hdc);
    unsafe {
        DeleteDC(hdc);
    }
    Some(result)
}

fn device_capabilities(printer: &PrinterInfo, capability: u16, output: *mut u16) -> i32 {
    let printer_name = to_wide(&printer.name);
    let port_name = to_wide(&printer.port_name);
    let port_ptr = if printer.port_name.is_empty() {
        ptr::null()
    } else {
        port_name.as_ptr()
    };

    unsafe {
        DeviceCapabilitiesW(
            printer_name.as_ptr(),
            port_ptr,
            capability,
            output,
            ptr::null(),
        )
    }
}

fn default_papers() -> Vec<PaperInfo> {
    vec![PaperInfo {
        id: "label_50x30".to_string(),
        name: "50mm x 30mm".to_string(),
        width_mm: 50.0,
        height_mm: 30.0,
        source: "default".to_string(),
    }]
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn paper_name_from_slots(names: &[u16], index: usize) -> Option<String> {
    let start = index.checked_mul(64)?;
    let end = start.checked_add(64)?;
    if end > names.len() {
        return None;
    }
    let name = wide_slice_to_string(&names[start..end]).trim().to_string();
    (!name.is_empty()).then_some(name)
}

fn tenths_mm_to_mm(value: i32) -> f64 {
    f64::from(value) / 10.0
}

fn px_to_mm(value: i32, dpi: u32) -> f64 {
    f64::from(value) / f64::from(dpi) * 25.4
}

fn paper_size_key(width_mm: f64, height_mm: f64) -> String {
    format!("{}x{}", format_mm(width_mm), format_mm(height_mm))
}

struct PrinterHandle {
    handle: PRINTER_HANDLE,
}

impl PrinterHandle {
    fn open(printer_name: &[u16]) -> Result<Self, String> {
        let defaults = PRINTER_DEFAULTSW {
            DesiredAccess: PRINTER_ACCESS_USE,
            ..PRINTER_DEFAULTSW::default()
        };
        let mut handle = PRINTER_HANDLE::default();
        let opened = unsafe { OpenPrinterW(printer_name.as_ptr(), &mut handle, &defaults) };
        if opened == 0 || handle.Value.is_null() {
            return Err(
                "打开打印机失败，请检查打印机名称、队列权限或 Windows 打印服务状态".to_string(),
            );
        }

        Ok(Self { handle })
    }

    fn raw(&mut self) -> PRINTER_HANDLE {
        self.handle
    }
}

impl Drop for PrinterHandle {
    fn drop(&mut self) {
        if !self.handle.Value.is_null() {
            unsafe {
                ClosePrinter(self.handle);
            }
        }
    }
}

fn format_mm(value: f64) -> String {
    if (value.fract()).abs() < f64::EPSILON {
        format!("{}", value as i64)
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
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

    #[test]
    fn printer_status_messages_explain_paper_errors() {
        let messages = printer_status_messages(PRINTER_STATUS_PAPER_OUT | PRINTER_STATUS_DOOR_OPEN);

        assert!(messages.contains(&"缺纸".to_string()));
        assert!(messages.contains(&"机盖打开".to_string()));
    }

    #[test]
    fn job_error_status_has_priority() {
        assert_eq!(
            map_job_status(JOB_STATUS_PRINTING | JOB_STATUS_PAPEROUT),
            PrinterQueueJobStatus::Error
        );
    }

    #[test]
    fn extracts_leprint_job_id_from_document_name() {
        assert_eq!(
            extract_leprint_job_id("LePrint job_1788888888888").as_deref(),
            Some("job_1788888888888")
        );
        assert!(extract_leprint_job_id("Windows 测试页").is_none());
    }

    #[test]
    fn reads_fixed_width_paper_name_slots() {
        let mut names = vec![0_u16; 128];
        let first: Vec<u16> = "50 x 30".encode_utf16().collect();
        let second: Vec<u16> = "A4".encode_utf16().collect();
        names[..first.len()].copy_from_slice(&first);
        names[64..64 + second.len()].copy_from_slice(&second);

        assert_eq!(paper_name_from_slots(&names, 0).as_deref(), Some("50 x 30"));
        assert_eq!(paper_name_from_slots(&names, 1).as_deref(), Some("A4"));
    }

    #[test]
    fn printui_args_use_safe_separate_arguments() {
        assert_eq!(
            printui_args("Xprinter XP-D35E", PrinterDialogKind::Preferences),
            vec!["printui.dll,PrintUIEntry", "/e", "/n", "Xprinter XP-D35E"]
        );
        assert_eq!(
            printui_args("Xprinter XP-D35E", PrinterDialogKind::Properties),
            vec!["printui.dll,PrintUIEntry", "/p", "/n", "Xprinter XP-D35E"]
        );
    }

    #[test]
    fn formats_paper_size_key_without_noisy_decimals() {
        assert_eq!(paper_size_key(50.0, 30.0), "50x30");
        assert_eq!(paper_size_key(50.25, 30.5), "50.25x30.5");
    }
}

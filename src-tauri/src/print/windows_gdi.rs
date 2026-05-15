use std::{
    fs::{self, OpenOptions},
    io::Write,
    mem, ptr,
    sync::{Mutex, OnceLock},
    thread,
    time::Duration,
};

use windows_sys::Win32::{
    Foundation::GetLastError,
    Graphics::Gdi::{
        CreateDCW, CreateFontW, DeleteDC, DeleteObject, GetDeviceCaps, GetStockObject, LineTo,
        MoveToEx, PatBlt, Rectangle, SelectObject, SetBkMode, SetMapMode, SetTextColor,
        StretchDIBits, TextOutW, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLACK_PEN,
        CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DEVMODEW,
        DIB_RGB_COLORS, DMORIENT_PORTRAIT, DMPAPER_USER, DM_IN_BUFFER, DM_ORIENTATION,
        DM_OUT_BUFFER, DM_PAPERLENGTH, DM_PAPERSIZE, DM_PAPERWIDTH, FW_BOLD, HORZRES, LOGPIXELSX,
        LOGPIXELSY, MM_TEXT, NULL_BRUSH, OUT_DEFAULT_PRECIS, PHYSICALHEIGHT, PHYSICALOFFSETX,
        PHYSICALOFFSETY, PHYSICALWIDTH, SRCCOPY, TRANSPARENT, VERTRES, WHITENESS,
    },
    Graphics::Printing::{
        ClosePrinter, DocumentPropertiesW, OpenPrinterW, PRINTER_ACCESS_USE, PRINTER_DEFAULTSW,
        PRINTER_HANDLE,
    },
    Storage::Xps::{AbortDoc, EndDoc, EndPage, StartDocW, StartPage, DOCINFOW},
};

use super::{
    backend::{
        PrintBitmapBatchJob, PrintBitmapJob, PrintBitmapPage, PrintJobResult, PrintJobStatus,
        PrintSubmitMode,
    },
    paper,
};

const DEVICE_TARGET_ROUNDING_TOLERANCE_PX: i32 = 4;
const PRINT_SUBMIT_COOLDOWN: Duration = Duration::from_millis(5000);

static PRINT_SUBMIT_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

#[allow(dead_code)]
pub fn print_bitmap(job: PrintBitmapJob) -> Result<PrintJobResult, String> {
    write_print_diagnostic(
        &job,
        "begin",
        "开始准备 GDI 打印任务，后续阶段会记录 Windows API 返回值",
    );
    if validate_bitmap(&job.bitmap).is_err() {
        let message = "位图尺寸和 RGBA 数据长度不匹配".to_string();
        write_print_diagnostic(&job, "validate_failed", &message);
        return Err(message);
    }
    write_print_diagnostic(
        &job,
        "submit_lock_wait",
        "等待全局 GDI 提交锁，避免连续作业压垮标签机驱动队列",
    );
    let _submit_guard = PRINT_SUBMIT_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .expect("打印提交锁已损坏");
    write_print_diagnostic(&job, "submit_lock_acquired", "已进入串行 GDI 提交区间");

    let printer_name = to_wide(&job.printer_name);
    let mut devmode = match job
        .paper_size
        .as_ref()
        .map(|paper_size| custom_paper_devmode(&printer_name, paper_size))
        .transpose()
    {
        Ok(value) => {
            write_print_diagnostic(&job, "devmode_ok", "打印机 DEVMODE 已准备完成");
            value
        }
        Err(error) => {
            write_print_diagnostic(&job, "devmode_failed", &error);
            return Err(error);
        }
    };
    let devmode_ptr = devmode
        .as_mut()
        .map(|value| value.as_mut_ptr().cast::<DEVMODEW>())
        .unwrap_or(ptr::null_mut());
    let driver_name = to_wide("WINSPOOL");
    let hdc = unsafe {
        CreateDCW(
            driver_name.as_ptr(),
            printer_name.as_ptr(),
            ptr::null(),
            devmode_ptr,
        )
    };
    if hdc.is_null() {
        let error_code = last_error_code();
        let message = format!(
            "GDI 创建设备上下文失败：{}，Windows 错误码：{}",
            job.printer_name, error_code
        );
        write_print_diagnostic(&job, "create_dc_failed", &message);
        return Err(message);
    }
    write_print_diagnostic(&job, "create_dc_ok", "打印 DC 创建成功");

    let result = unsafe { print_bitmap_with_hdc(hdc, &job) };
    unsafe {
        DeleteDC(hdc);
    }
    write_print_diagnostic(&job, "delete_dc", "打印 DC 已释放");
    if result.is_ok() {
        write_print_diagnostic(
            &job,
            "device_cooldown_begin",
            &format!(
                "EndDoc 只代表作业已交给 Windows 队列，等待 {}ms 给标签机驱动完成上一张处理",
                PRINT_SUBMIT_COOLDOWN.as_millis()
            ),
        );
        thread::sleep(PRINT_SUBMIT_COOLDOWN);
        write_print_diagnostic(&job, "device_cooldown_done", "设备冷却等待完成");
    }

    result.map(|_| PrintJobResult {
        job_id: job.job_id,
        status: PrintJobStatus::Completed,
    })
}

pub fn print_bitmap_batch(job: PrintBitmapBatchJob) -> Result<PrintJobResult, String> {
    if job.pages.is_empty() {
        return Err("批量打印至少需要一张标签位图".to_string());
    }
    for page in &job.pages {
        validate_bitmap(&page.bitmap)?;
    }
    let paper_size = validate_batch_paper_size(&job.pages)?;
    let first_bitmap = job.pages[0].bitmap.clone();
    let diagnostic_job = PrintBitmapJob {
        job_id: job.job_id.clone(),
        printer_name: job.printer_name.clone(),
        document_name: job.document_name.clone(),
        bitmap: first_bitmap,
        copies: job.copies.max(1),
        paper_size: Some(paper_size.clone()),
        debug_grid: job.debug_grid,
        submit_mode: job.submit_mode,
    };
    write_print_diagnostic(
        &diagnostic_job,
        "batch_begin",
        &format!(
            "准备批量 GDI 文档，共 {} 条数据，每条 {} 份，总页数 {}",
            job.pages.len(),
            job.copies.max(1),
            job.pages.len() * job.copies.max(1) as usize
        ),
    );
    write_print_diagnostic(
        &diagnostic_job,
        "submit_lock_wait",
        "等待全局 GDI 提交锁，批量任务将作为一个 Windows 打印文档提交",
    );
    let _submit_guard = PRINT_SUBMIT_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .expect("打印提交锁已损坏");
    write_print_diagnostic(
        &diagnostic_job,
        "submit_lock_acquired",
        "已进入串行 GDI 提交区间",
    );

    let printer_name = to_wide(&job.printer_name);
    let mut devmode = match custom_paper_devmode(&printer_name, &paper_size) {
        Ok(value) => {
            write_print_diagnostic(&diagnostic_job, "devmode_ok", "打印机 DEVMODE 已准备完成");
            value
        }
        Err(error) => {
            write_print_diagnostic(&diagnostic_job, "devmode_failed", &error);
            return Err(error);
        }
    };
    let driver_name = to_wide("WINSPOOL");
    let hdc = unsafe {
        CreateDCW(
            driver_name.as_ptr(),
            printer_name.as_ptr(),
            ptr::null(),
            devmode.as_mut_ptr().cast::<DEVMODEW>(),
        )
    };
    if hdc.is_null() {
        let error_code = last_error_code();
        let message = format!(
            "GDI 创建设备上下文失败：{}，Windows 错误码：{}",
            job.printer_name, error_code
        );
        write_print_diagnostic(&diagnostic_job, "create_dc_failed", &message);
        return Err(message);
    }
    write_print_diagnostic(&diagnostic_job, "create_dc_ok", "打印 DC 创建成功");

    let result = unsafe { print_bitmap_batch_with_hdc(hdc, &job, &paper_size) };
    unsafe {
        DeleteDC(hdc);
    }
    write_print_diagnostic(&diagnostic_job, "delete_dc", "打印 DC 已释放");
    if result.is_ok() {
        write_print_diagnostic(
            &diagnostic_job,
            "device_cooldown_begin",
            &format!(
                "批量 EndDoc 已交给 Windows 队列，等待 {}ms 给标签机驱动处理整批标签",
                PRINT_SUBMIT_COOLDOWN.as_millis()
            ),
        );
        thread::sleep(PRINT_SUBMIT_COOLDOWN);
        write_print_diagnostic(&diagnostic_job, "device_cooldown_done", "设备冷却等待完成");
    }

    result.map(|_| PrintJobResult {
        job_id: job.job_id,
        status: PrintJobStatus::Completed,
    })
}

pub fn print_gdi_self_test(
    printer_name: &str,
    paper_size: paper::PaperSize,
) -> Result<PrintJobResult, String> {
    let printer_name_wide = to_wide(printer_name);
    let mut devmode = custom_paper_devmode(&printer_name_wide, &paper_size)?;
    let driver_name = to_wide("WINSPOOL");
    let hdc = unsafe {
        CreateDCW(
            driver_name.as_ptr(),
            printer_name_wide.as_ptr(),
            ptr::null(),
            devmode.as_mut_ptr().cast::<DEVMODEW>(),
        )
    };
    if hdc.is_null() {
        return Err(format!("GDI 创建设备上下文失败：{printer_name}"));
    }

    let job = PrintBitmapJob {
        job_id: "gdi-self-test".to_string(),
        printer_name: printer_name.to_string(),
        document_name: "LabelPrintServer GDI 自检页".to_string(),
        bitmap: crate::render::bitmap_ops::Bitmap {
            width_px: 1,
            height_px: 1,
            dpi_x: 203,
            dpi_y: 203,
            rgba_bytes: vec![255, 255, 255, 255],
        },
        copies: 1,
        paper_size: Some(paper_size),
        debug_grid: true,
        submit_mode: PrintSubmitMode::Compatibility,
    };

    let result = unsafe { print_self_test_with_hdc(hdc, &job) };
    unsafe {
        DeleteDC(hdc);
    }

    result.map(|_| PrintJobResult {
        job_id: "gdi-self-test".to_string(),
        status: PrintJobStatus::Completed,
    })
}

#[allow(dead_code)]
unsafe fn print_bitmap_with_hdc(
    hdc: *mut std::ffi::c_void,
    job: &PrintBitmapJob,
) -> Result<(), String> {
    let document_name = to_wide(&job.document_name);
    let doc_info = DOCINFOW {
        cbSize: mem::size_of::<DOCINFOW>() as i32,
        lpszDocName: document_name.as_ptr(),
        lpszOutput: ptr::null(),
        lpszDatatype: ptr::null(),
        fwType: 0,
    };

    write_print_diagnostic(job, "start_doc_begin", "调用 StartDocW");
    let start_doc = StartDocW(hdc, &doc_info);
    if start_doc <= 0 {
        let error_code = last_error_code();
        let message = format!("GDI StartDoc 失败，Windows 错误码：{error_code}");
        write_print_diagnostic(job, "start_doc_failed", &message);
        return Err(message);
    }
    write_print_diagnostic(
        job,
        "start_doc_ok",
        &format!("StartDocW 返回系统作业编号：{start_doc}"),
    );

    let print_result = (|| {
        let copies = job.copies.max(1);
        for copy_index in 0..copies {
            write_print_diagnostic(
                job,
                "start_page_begin",
                &format!("开始第 {} 份副本", copy_index + 1),
            );
            if StartPage(hdc) <= 0 {
                let error_code = last_error_code();
                let message = format!("GDI StartPage 失败，Windows 错误码：{error_code}");
                write_print_diagnostic(job, "start_page_failed", &message);
                return Err(message);
            }
            write_print_diagnostic(job, "start_page_ok", "StartPage 成功");

            draw_bitmap(hdc, job)?;
            if EndPage(hdc) <= 0 {
                let error_code = last_error_code();
                let message = format!("GDI EndPage 失败，Windows 错误码：{error_code}");
                write_print_diagnostic(job, "end_page_failed", &message);
                return Err(message);
            }
            write_print_diagnostic(job, "end_page_ok", "EndPage 成功");
        }

        Ok(())
    })();

    match print_result {
        Ok(()) => {
            write_print_diagnostic(job, "end_doc_begin", "调用 EndDoc");
            if EndDoc(hdc) <= 0 {
                let error_code = last_error_code();
                let message = format!("GDI EndDoc 失败，Windows 错误码：{error_code}");
                write_print_diagnostic(job, "end_doc_failed", &message);
                return Err(message);
            }
            write_print_diagnostic(
                job,
                "end_doc_ok",
                "EndDoc 成功，任务已交给 Windows 打印队列",
            );
            Ok(())
        }
        Err(error) => {
            write_print_diagnostic(
                job,
                "abort_doc_begin",
                &format!("打印阶段失败，准备 AbortDoc：{error}"),
            );
            unsafe {
                AbortDoc(hdc);
            }
            write_print_diagnostic(job, "abort_doc_done", "AbortDoc 已调用");
            Err(error)
        }
    }
}

unsafe fn print_bitmap_batch_with_hdc(
    hdc: *mut std::ffi::c_void,
    job: &PrintBitmapBatchJob,
    paper_size: &paper::PaperSize,
) -> Result<(), String> {
    let document_name = to_wide(&job.document_name);
    let doc_info = DOCINFOW {
        cbSize: mem::size_of::<DOCINFOW>() as i32,
        lpszDocName: document_name.as_ptr(),
        lpszOutput: ptr::null(),
        lpszDatatype: ptr::null(),
        fwType: 0,
    };
    let first_page = &job.pages[0];
    let mut diagnostic_job = diagnostic_job_for_page(job, first_page, paper_size);

    write_print_diagnostic(&diagnostic_job, "start_doc_begin", "调用 StartDocW");
    let start_doc = StartDocW(hdc, &doc_info);
    if start_doc <= 0 {
        let error_code = last_error_code();
        let message = format!("GDI StartDoc 失败，Windows 错误码：{error_code}");
        write_print_diagnostic(&diagnostic_job, "start_doc_failed", &message);
        return Err(message);
    }
    write_print_diagnostic(
        &diagnostic_job,
        "start_doc_ok",
        &format!("StartDocW 返回系统作业编号：{start_doc}"),
    );

    let print_result = (|| {
        let copies = job.copies.max(1);
        for copy_index in 0..copies {
            for page in &job.pages {
                diagnostic_job = diagnostic_job_for_page(job, page, paper_size);
                write_print_diagnostic(
                    &diagnostic_job,
                    "start_page_begin",
                    &format!(
                        "批量任务开始第 {} 份，第 {} 条数据",
                        copy_index + 1,
                        page.item_index + 1
                    ),
                );
                if StartPage(hdc) <= 0 {
                    let error_code = last_error_code();
                    let message = format!("GDI StartPage 失败，Windows 错误码：{error_code}");
                    write_print_diagnostic(&diagnostic_job, "start_page_failed", &message);
                    return Err(message);
                }
                write_print_diagnostic(&diagnostic_job, "start_page_ok", "StartPage 成功");

                draw_bitmap(hdc, &diagnostic_job)?;
                if EndPage(hdc) <= 0 {
                    let error_code = last_error_code();
                    let message = format!("GDI EndPage 失败，Windows 错误码：{error_code}");
                    write_print_diagnostic(&diagnostic_job, "end_page_failed", &message);
                    return Err(message);
                }
                write_print_diagnostic(&diagnostic_job, "end_page_ok", "EndPage 成功");
            }
        }

        Ok(())
    })();

    match print_result {
        Ok(()) => {
            write_print_diagnostic(&diagnostic_job, "end_doc_begin", "调用 EndDoc");
            if EndDoc(hdc) <= 0 {
                let error_code = last_error_code();
                let message = format!("GDI EndDoc 失败，Windows 错误码：{error_code}");
                write_print_diagnostic(&diagnostic_job, "end_doc_failed", &message);
                return Err(message);
            }
            write_print_diagnostic(
                &diagnostic_job,
                "end_doc_ok",
                "EndDoc 成功，整批标签已作为一个 Windows 打印文档交给队列",
            );
            Ok(())
        }
        Err(error) => {
            write_print_diagnostic(
                &diagnostic_job,
                "abort_doc_begin",
                &format!("批量打印阶段失败，准备 AbortDoc：{error}"),
            );
            unsafe {
                AbortDoc(hdc);
            }
            write_print_diagnostic(&diagnostic_job, "abort_doc_done", "AbortDoc 已调用");
            Err(error)
        }
    }
}

unsafe fn print_self_test_with_hdc(
    hdc: *mut std::ffi::c_void,
    job: &PrintBitmapJob,
) -> Result<(), String> {
    let document_name = to_wide(&job.document_name);
    let doc_info = DOCINFOW {
        cbSize: mem::size_of::<DOCINFOW>() as i32,
        lpszDocName: document_name.as_ptr(),
        lpszOutput: ptr::null(),
        lpszDatatype: ptr::null(),
        fwType: 0,
    };

    if StartDocW(hdc, &doc_info) <= 0 {
        return Err("GDI StartDoc 失败".to_string());
    }

    let result = (|| {
        if StartPage(hdc) <= 0 {
            return Err("GDI StartPage 失败".to_string());
        }
        draw_self_test(hdc)?;
        if EndPage(hdc) <= 0 {
            return Err("GDI EndPage 失败".to_string());
        }
        Ok(())
    })();

    match result {
        Ok(()) => {
            if EndDoc(hdc) <= 0 {
                return Err("GDI EndDoc 失败".to_string());
            }
            Ok(())
        }
        Err(error) => {
            unsafe {
                AbortDoc(hdc);
            }
            Err(error)
        }
    }
}

fn draw_self_test(hdc: *mut std::ffi::c_void) -> Result<(), String> {
    let metrics = device_metrics(hdc)?;
    let width = metrics.printable_width_px.max(1);
    let height = metrics.printable_height_px.max(1);
    unsafe {
        PatBlt(hdc, 0, 0, width, height, WHITENESS);
        let brush = GetStockObject(NULL_BRUSH);
        let old_brush = SelectObject(hdc, brush);
        let pen = GetStockObject(BLACK_PEN);
        let old_pen = SelectObject(hdc, pen);
        Rectangle(hdc, 4, 4, width.saturating_sub(4), height.saturating_sub(4));
        let mid_x = width / 2;
        let mid_y = height / 2;
        MoveToEx(hdc, 8, mid_y, ptr::null_mut());
        LineTo(hdc, width.saturating_sub(8), mid_y);
        MoveToEx(hdc, mid_x, 8, ptr::null_mut());
        LineTo(hdc, mid_x, height.saturating_sub(8));
        MoveToEx(hdc, 8, 8, ptr::null_mut());
        LineTo(hdc, width.saturating_sub(8), height.saturating_sub(8));
        MoveToEx(hdc, width.saturating_sub(8), 8, ptr::null_mut());
        LineTo(hdc, 8, height.saturating_sub(8));
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);

        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, 0);
        let font_name = to_wide("Microsoft YaHei");
        let font = CreateFontW(
            -48,
            0,
            0,
            0,
            FW_BOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.into(),
            OUT_DEFAULT_PRECIS.into(),
            CLIP_DEFAULT_PRECIS.into(),
            CLEARTYPE_QUALITY.into(),
            DEFAULT_PITCH.into(),
            font_name.as_ptr(),
        );
        let old_font = SelectObject(hdc, font);
        let text = to_wide("GDI TEST 80x40");
        TextOutW(hdc, 24, 24, text.as_ptr(), (text.len() - 1) as i32);
        SelectObject(hdc, old_font);
        DeleteObject(font);
    }
    Ok(())
}

fn draw_bitmap(hdc: *mut std::ffi::c_void, job: &PrintBitmapJob) -> Result<(), String> {
    let bitmap = &job.bitmap;
    let metrics = device_metrics(hdc)?;
    let target = target_device_rect(&metrics, bitmap)?;
    let device_bitmap = scale_bitmap_to_device_dpi(bitmap, &target)?;
    let dib = rgba_to_bgra_dib_section_bytes(
        device_bitmap.width_px,
        device_bitmap.height_px,
        &device_bitmap.rgba_bytes,
    )?;
    let bitmap_info = dib_bitmap_info(
        device_bitmap.width_px,
        device_bitmap.height_px,
        dib.bytes.len(),
    );
    let whiteness = bitmap_whiteness(bitmap);
    let runs = monochrome_black_runs(&device_bitmap, 210)?;
    tracing::info!(
        "提交 GDI 位图：模式 {}，源 {}x{}px @ {}x{}dpi，目标 {}x{}px，打印机 {}x{}dpi，可打印 {}x{}px，物理 {}x{}px，近似白度 {:.2}%，黑色 run {} 段",
        job.submit_mode.as_str(),
        bitmap.width_px,
        bitmap.height_px,
        bitmap.dpi_x,
        bitmap.dpi_y,
        target.width_px,
        target.height_px,
        metrics.dpi_x,
        metrics.dpi_y,
        metrics.printable_width_px,
        metrics.printable_height_px,
        metrics.physical_width_px,
        metrics.physical_height_px,
        whiteness * 100.0,
        runs.len()
    );
    write_print_diagnostic(
        job,
        "draw_bitmap_begin",
        &format!(
            "模式 {}，源 {}x{}px @ {}x{}dpi，目标 {}x{}px，打印机 {}x{}dpi，可打印 {}x{}px，物理 {}x{}px，近似白度 {:.2}%，黑色 run {} 段",
            job.submit_mode.as_str(),
            bitmap.width_px,
            bitmap.height_px,
            bitmap.dpi_x,
            bitmap.dpi_y,
            target.width_px,
            target.height_px,
            metrics.dpi_x,
            metrics.dpi_y,
            metrics.printable_width_px,
            metrics.printable_height_px,
            metrics.physical_width_px,
            metrics.physical_height_px,
            whiteness * 100.0,
            runs.len()
        ),
    );

    unsafe {
        PatBlt(hdc, 0, 0, target.width_px, target.height_px, WHITENESS);
        SetMapMode(hdc, MM_TEXT);
    }

    if matches!(
        job.submit_mode,
        PrintSubmitMode::Compatibility | PrintSubmitMode::BitmapOnly
    ) {
        let lines = unsafe {
            StretchDIBits(
                hdc,
                0,
                0,
                target.width_px,
                target.height_px,
                0,
                0,
                device_bitmap.width_px as i32,
                device_bitmap.height_px as i32,
                dib.bytes.as_ptr().cast(),
                &bitmap_info,
                DIB_RGB_COLORS,
                SRCCOPY,
            )
        };

        if lines <= 0 {
            let error_code = last_error_code();
            write_print_diagnostic(
                job,
                "stretch_dibits_failed",
                &format!(
                    "StretchDIBits 返回 {lines}，Windows 错误码：{error_code}，提交模式：{}",
                    job.submit_mode.as_str()
                ),
            );
            if matches!(job.submit_mode, PrintSubmitMode::BitmapOnly) {
                return Err(format!(
                    "GDI StretchDIBits 提交失败，Windows 错误码：{error_code}"
                ));
            }
            tracing::warn!("GDI StretchDIBits 返回失败，继续使用基础 GDI 黑白线条绘制");
        } else {
            tracing::info!("GDI StretchDIBits 已提交 {lines} 行");
            write_print_diagnostic(
                job,
                "stretch_dibits_ok",
                &format!("StretchDIBits 已提交 {lines} 行"),
            );
        }
    } else {
        write_print_diagnostic(
            job,
            "stretch_dibits_skipped",
            "当前为仅黑白线段模式，跳过 StretchDIBits 位图提交",
        );
    }

    if matches!(
        job.submit_mode,
        PrintSubmitMode::Compatibility | PrintSubmitMode::MonochromeOnly
    ) {
        draw_monochrome_runs(hdc, &device_bitmap, Some(runs))?;
        write_print_diagnostic(job, "monochrome_runs_ok", "黑白线条绘制完成");
    } else {
        write_print_diagnostic(
            job,
            "monochrome_runs_skipped",
            "当前为仅位图模式，跳过黑白线段绘制",
        );
    }
    if job.debug_grid {
        draw_diagnostic_frame(hdc, &target)?;
        write_print_diagnostic(job, "diagnostic_frame_ok", "调试诊断框绘制完成");
    }

    Ok(())
}

fn validate_bitmap(bitmap: &crate::render::bitmap_ops::Bitmap) -> Result<(), String> {
    if bitmap.rgba_bytes.len() != bitmap.width_px as usize * bitmap.height_px as usize * 4 {
        return Err("位图尺寸和 RGBA 数据长度不匹配".to_string());
    }
    Ok(())
}

fn validate_batch_paper_size(pages: &[PrintBitmapPage]) -> Result<paper::PaperSize, String> {
    let first = pages
        .first()
        .ok_or_else(|| "批量打印至少需要一张标签位图".to_string())?
        .paper_size
        .clone();
    for page in pages.iter().skip(1) {
        if (page.paper_size.width_mm - first.width_mm).abs() > 0.01
            || (page.paper_size.height_mm - first.height_mm).abs() > 0.01
        {
            return Err("同一个批量打印任务暂不支持混用不同纸张尺寸".to_string());
        }
    }
    Ok(first)
}

fn diagnostic_job_for_page(
    job: &PrintBitmapBatchJob,
    page: &PrintBitmapPage,
    paper_size: &paper::PaperSize,
) -> PrintBitmapJob {
    PrintBitmapJob {
        job_id: format!("{}_{}", job.job_id, page.item_index),
        printer_name: job.printer_name.clone(),
        document_name: job.document_name.clone(),
        bitmap: page.bitmap.clone(),
        copies: job.copies.max(1),
        paper_size: Some(paper_size.clone()),
        debug_grid: job.debug_grid,
        submit_mode: job.submit_mode,
    }
}

fn last_error_code() -> u32 {
    unsafe { GetLastError() }
}

fn write_print_diagnostic(job: &PrintBitmapJob, stage: &str, message: &str) {
    if let Some(logs_dir) = print_diagnostic_logs_dir() {
        let _ = fs::create_dir_all(&logs_dir);
        let path = logs_dir.join("print-diagnostics.log");
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let paper = job
                .paper_size
                .as_ref()
                .map(|value| format!("{:.2}x{:.2}mm", value.width_mm, value.height_mm))
                .unwrap_or_else(|| "未指定".to_string());
            let _ = writeln!(
                file,
                "{}\tstage={}\tjobId={}\tprinter={}\tcopies={}\tpaper={}\tbitmap={}x{}px@{}x{}dpi\tsubmitMode={}\t{}",
                chrono::Utc::now().to_rfc3339(),
                stage,
                job.job_id,
                job.printer_name,
                job.copies,
                paper,
                job.bitmap.width_px,
                job.bitmap.height_px,
                job.bitmap.dpi_x,
                job.bitmap.dpi_y,
                job.submit_mode.as_str(),
                message
            );
        }
    }
}

fn print_diagnostic_logs_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .map(|path| path.join("LabelPrintServer").join("logs"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DeviceRect {
    width_px: i32,
    height_px: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DeviceMetrics {
    dpi_x: u32,
    dpi_y: u32,
    origin_x_px: i32,
    origin_y_px: i32,
    printable_width_px: i32,
    printable_height_px: i32,
    physical_width_px: i32,
    physical_height_px: i32,
}

fn device_metrics(hdc: *mut std::ffi::c_void) -> Result<DeviceMetrics, String> {
    let dpi_x = unsafe { GetDeviceCaps(hdc, LOGPIXELSX as i32) };
    let dpi_y = unsafe { GetDeviceCaps(hdc, LOGPIXELSY as i32) };
    if dpi_x <= 0 || dpi_y <= 0 {
        return Err("读取打印机 DPI 失败".to_string());
    }

    let origin_x_px = unsafe { GetDeviceCaps(hdc, PHYSICALOFFSETX as i32) }.max(0);
    let origin_y_px = unsafe { GetDeviceCaps(hdc, PHYSICALOFFSETY as i32) }.max(0);
    let printable_width_px = unsafe { GetDeviceCaps(hdc, HORZRES as i32) };
    let printable_height_px = unsafe { GetDeviceCaps(hdc, VERTRES as i32) };
    let physical_width_px = unsafe { GetDeviceCaps(hdc, PHYSICALWIDTH as i32) };
    let physical_height_px = unsafe { GetDeviceCaps(hdc, PHYSICALHEIGHT as i32) };
    if printable_width_px <= 0 || printable_height_px <= 0 {
        return Err("读取打印机可打印区域失败".to_string());
    }

    Ok(DeviceMetrics {
        dpi_x: dpi_x as u32,
        dpi_y: dpi_y as u32,
        origin_x_px,
        origin_y_px,
        printable_width_px,
        printable_height_px,
        physical_width_px,
        physical_height_px,
    })
}

fn target_device_rect(
    metrics: &DeviceMetrics,
    bitmap: &crate::render::bitmap_ops::Bitmap,
) -> Result<DeviceRect, String> {
    let mut target = target_device_rect_for_dpi(
        bitmap.width_px,
        bitmap.height_px,
        bitmap.dpi_x,
        bitmap.dpi_y,
        metrics.dpi_x,
        metrics.dpi_y,
    );
    target.width_px = clamp_rounding_overflow_to_physical_paper(
        "宽度",
        target.width_px,
        metrics.physical_width_px,
    );
    target.height_px = clamp_rounding_overflow_to_physical_paper(
        "高度",
        target.height_px,
        metrics.physical_height_px,
    );

    if target.width_px > metrics.physical_width_px || target.height_px > metrics.physical_height_px
    {
        tracing::warn!(
            "目标位图超过驱动报告的物理纸张，仍继续提交绘制以避免 StartPage 后提前失败造成白纸：目标 {} x {}px，物理 {} x {}px",
            target.width_px,
            target.height_px,
            metrics.physical_width_px,
            metrics.physical_height_px
        );
    }
    if target.width_px > metrics.printable_width_px
        || target.height_px > metrics.printable_height_px
    {
        tracing::warn!(
            "目标位图超过驱动可打印区域，可能被驱动裁切：目标 {} x {}px，可打印 {} x {}px，物理偏移 {} x {}px。GDI 打印坐标仍从 0,0 绘制，因为打印 DC 的原点通常已经是可打印区域原点。",
            target.width_px,
            target.height_px,
            metrics.printable_width_px,
            metrics.printable_height_px,
            metrics.origin_x_px,
            metrics.origin_y_px
        );
    }

    Ok(target)
}

fn clamp_rounding_overflow_to_physical_paper(axis: &str, target_px: i32, physical_px: i32) -> i32 {
    if physical_px <= 0 || target_px <= physical_px {
        return target_px;
    }

    let overflow = target_px - physical_px;
    if overflow <= DEVICE_TARGET_ROUNDING_TOLERANCE_PX {
        tracing::warn!(
            "目标位图{}因 DPI 换算舍入超过驱动物理纸张 {}px，已收敛到 {}px，避免标签机驱动把作业标记为错误",
            axis,
            overflow,
            physical_px
        );
        physical_px.max(1)
    } else {
        target_px
    }
}

fn target_device_rect_for_dpi(
    bitmap_width_px: u32,
    bitmap_height_px: u32,
    bitmap_dpi_x: u32,
    bitmap_dpi_y: u32,
    printer_dpi_x: u32,
    printer_dpi_y: u32,
) -> DeviceRect {
    DeviceRect {
        width_px: scale_device_px(bitmap_width_px, bitmap_dpi_x, printer_dpi_x),
        height_px: scale_device_px(bitmap_height_px, bitmap_dpi_y, printer_dpi_y),
    }
}

fn scale_device_px(bitmap_px: u32, bitmap_dpi: u32, printer_dpi: u32) -> i32 {
    (f64::from(bitmap_px) / f64::from(bitmap_dpi.max(1)) * f64::from(printer_dpi.max(1)))
        .round()
        .max(1.0) as i32
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BgraDibSectionBytes {
    bytes: Vec<u8>,
    stride: usize,
}

fn rgba_to_bgra_dib_section_bytes(
    width_px: u32,
    height_px: u32,
    rgba: &[u8],
) -> Result<BgraDibSectionBytes, String> {
    let expected = width_px as usize * height_px as usize * 4;
    if rgba.len() != expected {
        return Err("位图尺寸和 RGBA 数据长度不匹配".to_string());
    }

    let row_bytes = width_px as usize * 4;
    let stride = row_bytes.div_ceil(4) * 4;
    let mut bytes = vec![255_u8; stride * height_px as usize];
    for y in 0..height_px as usize {
        let source_row = y * width_px as usize * 4;
        let target_row = y * stride;
        for x in 0..width_px as usize {
            let source = source_row + x * 4;
            let target = target_row + x * 4;
            let alpha = rgba[source + 3];
            let red = composite_on_white(rgba[source], alpha);
            let green = composite_on_white(rgba[source + 1], alpha);
            let blue = composite_on_white(rgba[source + 2], alpha);
            bytes[target] = blue;
            bytes[target + 1] = green;
            bytes[target + 2] = red;
            bytes[target + 3] = 0;
        }
    }

    Ok(BgraDibSectionBytes { bytes, stride })
}

fn dib_bitmap_info(width_px: u32, height_px: u32, byte_len: usize) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width_px as i32,
            biHeight: -(height_px as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: byte_len as u32,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [Default::default()],
    }
}

fn scale_bitmap_to_device_dpi(
    bitmap: &crate::render::bitmap_ops::Bitmap,
    target: &DeviceRect,
) -> Result<crate::render::bitmap_ops::Bitmap, String> {
    if target.width_px <= 0 || target.height_px <= 0 {
        return Err("目标打印位图尺寸必须大于 0".to_string());
    }

    let width_px = target.width_px as u32;
    let height_px = target.height_px as u32;
    let mut rgba_bytes = vec![255_u8; width_px as usize * height_px as usize * 4];
    for y in 0..height_px {
        let source_y = ((u64::from(y) * u64::from(bitmap.height_px)) / u64::from(height_px))
            .min(u64::from(bitmap.height_px.saturating_sub(1))) as u32;
        for x in 0..width_px {
            let source_x = ((u64::from(x) * u64::from(bitmap.width_px)) / u64::from(width_px))
                .min(u64::from(bitmap.width_px.saturating_sub(1)))
                as u32;
            let source = ((source_y * bitmap.width_px + source_x) * 4) as usize;
            let target_index = ((y * width_px + x) * 4) as usize;
            rgba_bytes[target_index..target_index + 4]
                .copy_from_slice(&bitmap.rgba_bytes[source..source + 4]);
        }
    }

    Ok(crate::render::bitmap_ops::Bitmap {
        width_px,
        height_px,
        dpi_x: bitmap.dpi_x,
        dpi_y: bitmap.dpi_y,
        rgba_bytes,
    })
}

fn draw_diagnostic_frame(hdc: *mut std::ffi::c_void, target: &DeviceRect) -> Result<(), String> {
    let brush = unsafe { GetStockObject(NULL_BRUSH) };
    if brush.is_null() {
        return Err("获取 GDI 空心画刷失败".to_string());
    }
    let pen = unsafe { GetStockObject(BLACK_PEN) };
    if pen.is_null() {
        return Err("获取 GDI 诊断画笔失败".to_string());
    }
    let old_brush = unsafe { SelectObject(hdc, brush) };
    if old_brush.is_null() {
        return Err("选择 GDI 空心画刷失败".to_string());
    }
    let old_pen = unsafe { SelectObject(hdc, pen) };
    if old_pen.is_null() {
        unsafe {
            SelectObject(hdc, old_brush);
        }
        return Err("选择 GDI 诊断画笔失败".to_string());
    }
    let width = target.width_px.max(1);
    let height = target.height_px.max(1);
    // 诊断框在位图和黑白兜底之后绘制，避免被白底位图覆盖。
    // 若它仍不出现在纸上，说明问题集中在打印 DC 坐标、DEVMODE 或驱动裁剪。
    let ok = unsafe {
        Rectangle(hdc, 4, 4, width.saturating_sub(4), height.saturating_sub(4));
        let mid_x = width / 2;
        let mid_y = height / 2;
        MoveToEx(hdc, 8, mid_y, ptr::null_mut()) != 0
            && LineTo(hdc, width.saturating_sub(8), mid_y) != 0
            && MoveToEx(hdc, mid_x, 8, ptr::null_mut()) != 0
            && LineTo(hdc, mid_x, height.saturating_sub(8)) != 0
            && MoveToEx(hdc, 8, 8, ptr::null_mut()) != 0
            && LineTo(hdc, width.saturating_sub(8), height.saturating_sub(8)) != 0
            && MoveToEx(hdc, width.saturating_sub(8), 8, ptr::null_mut()) != 0
            && LineTo(hdc, 8, height.saturating_sub(8)) != 0
    };
    unsafe {
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
    }
    if !ok {
        return Err("GDI 诊断边框绘制失败".to_string());
    }
    unsafe {
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, 0);
        let font_name = to_wide("Microsoft YaHei");
        let font = CreateFontW(
            -32,
            0,
            0,
            0,
            FW_BOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.into(),
            OUT_DEFAULT_PRECIS.into(),
            CLIP_DEFAULT_PRECIS.into(),
            CLEARTYPE_QUALITY.into(),
            DEFAULT_PITCH.into(),
            font_name.as_ptr(),
        );
        if !font.is_null() {
            let old_font = SelectObject(hdc, font);
            let text = to_wide("BITMAP PATH");
            TextOutW(hdc, 24, 24, text.as_ptr(), (text.len() - 1) as i32);
            SelectObject(hdc, old_font);
            DeleteObject(font);
        }
    }
    Ok(())
}

fn draw_monochrome_runs(
    hdc: *mut std::ffi::c_void,
    bitmap: &crate::render::bitmap_ops::Bitmap,
    runs: Option<Vec<BlackRun>>,
) -> Result<(), String> {
    let runs = runs.unwrap_or(monochrome_black_runs(bitmap, 210)?);
    tracing::info!("使用基础 GDI 线条绘制黑色 run：{} 段", runs.len());
    let pen = unsafe { GetStockObject(BLACK_PEN) };
    if pen.is_null() {
        return Err("获取 GDI 黑色画笔失败".to_string());
    }
    let old_pen = unsafe { SelectObject(hdc, pen) };
    if old_pen.is_null() {
        return Err("选择 GDI 黑色画笔失败".to_string());
    }
    // Xprinter XP-D35E 已实测逐 run 的 PatBlt 小矩形会丢块；
    // 这里恢复已验证稳定的 LineTo 双行绘制，优先保证连续打印完整性。
    let stroke_height = 2;
    for run in runs {
        for dy in 0..stroke_height {
            let y = run.y + dy;
            if y >= bitmap.height_px as i32 {
                continue;
            }
            let moved = unsafe { MoveToEx(hdc, run.x, y, ptr::null_mut()) };
            let drawn = unsafe { LineTo(hdc, run.x + run.width, y) };
            if moved == 0 || drawn == 0 {
                unsafe {
                    SelectObject(hdc, old_pen);
                }
                return Err("GDI 黑白线条绘制失败".to_string());
            }
        }
    }
    unsafe {
        SelectObject(hdc, old_pen);
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BlackRun {
    x: i32,
    y: i32,
    width: i32,
}

fn monochrome_black_runs(
    bitmap: &crate::render::bitmap_ops::Bitmap,
    threshold: u16,
) -> Result<Vec<BlackRun>, String> {
    if bitmap.rgba_bytes.len() != bitmap.width_px as usize * bitmap.height_px as usize * 4 {
        return Err("位图尺寸和 RGBA 数据长度不匹配".to_string());
    }

    let mut runs = Vec::new();
    for y in 0..bitmap.height_px {
        let mut run_start: Option<u32> = None;
        for x in 0..bitmap.width_px {
            let index = ((y * bitmap.width_px + x) * 4) as usize;
            let red = composite_on_white(bitmap.rgba_bytes[index], bitmap.rgba_bytes[index + 3]);
            let green =
                composite_on_white(bitmap.rgba_bytes[index + 1], bitmap.rgba_bytes[index + 3]);
            let blue =
                composite_on_white(bitmap.rgba_bytes[index + 2], bitmap.rgba_bytes[index + 3]);
            let luminance =
                (u32::from(red) * 299 + u32::from(green) * 587 + u32::from(blue) * 114) / 1000;
            let is_black = luminance < u32::from(threshold);
            match (run_start, is_black) {
                (None, true) => run_start = Some(x),
                (Some(start), false) => {
                    runs.push(BlackRun {
                        x: start as i32,
                        y: y as i32,
                        width: (x - start) as i32,
                    });
                    run_start = None;
                }
                _ => {}
            }
        }
        if let Some(start) = run_start {
            runs.push(BlackRun {
                x: start as i32,
                y: y as i32,
                width: (bitmap.width_px - start) as i32,
            });
        }
    }

    Ok(runs)
}

fn composite_on_white(channel: u8, alpha: u8) -> u8 {
    let alpha = u16::from(alpha);
    let channel = u16::from(channel);
    ((channel * alpha + 255 * (255 - alpha) + 127) / 255) as u8
}

fn bitmap_whiteness(bitmap: &crate::render::bitmap_ops::Bitmap) -> f64 {
    let pixels = bitmap.width_px as usize * bitmap.height_px as usize;
    if pixels == 0 {
        return 1.0;
    }

    let white_like = bitmap
        .rgba_bytes
        .chunks_exact(4)
        .filter(|pixel| pixel[0] >= 248 && pixel[1] >= 248 && pixel[2] >= 248)
        .count();
    white_like as f64 / pixels as f64
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn custom_paper_devmode(
    printer_name: &[u16],
    paper_size: &paper::PaperSize,
) -> Result<Vec<u8>, String> {
    let width = paper::mm_to_devmode_tenths(paper_size.width_mm)?;
    let length = paper::mm_to_devmode_tenths(paper_size.height_mm)?;
    let mut printer = PrinterHandle::open(printer_name)?;
    let needed = unsafe {
        DocumentPropertiesW(
            ptr::null_mut(),
            printer.raw(),
            printer_name.as_ptr(),
            ptr::null_mut(),
            ptr::null(),
            0,
        )
    };
    if needed < mem::size_of::<DEVMODEW>() as i32 {
        return Err(format!("读取打印机 DEVMODE 大小失败：返回 {needed}"));
    }

    let mut buffer = vec![0_u8; needed as usize];
    let devmode_ptr = buffer.as_mut_ptr().cast::<DEVMODEW>();
    let output = unsafe {
        DocumentPropertiesW(
            ptr::null_mut(),
            printer.raw(),
            printer_name.as_ptr(),
            devmode_ptr,
            ptr::null(),
            DM_OUT_BUFFER,
        )
    };
    if output < 0 {
        return Err(format!("读取打印机默认 DEVMODE 失败：返回 {output}"));
    }

    unsafe {
        let devmode = &mut *devmode_ptr;
        apply_custom_paper_fields(devmode, width, length);
    }

    let merged = unsafe {
        DocumentPropertiesW(
            ptr::null_mut(),
            printer.raw(),
            printer_name.as_ptr(),
            devmode_ptr,
            devmode_ptr,
            DM_IN_BUFFER | DM_OUT_BUFFER,
        )
    };
    if merged < 0 {
        return Err(format!("打印机驱动拒绝自定义纸张 DEVMODE：返回 {merged}"));
    }

    Ok(buffer)
}

fn apply_custom_paper_fields(devmode: &mut DEVMODEW, width_tenths_mm: i16, length_tenths_mm: i16) {
    unsafe {
        let printer_fields = &mut devmode.Anonymous1.Anonymous1;
        // 标签位图已经在 BitmapOps 中完成旋转，DEVMODE 只负责声明纸张尺寸。
        // 固定为 portrait 可以避免部分驱动在横向纸张上再次旋转坐标系，抵消内容旋转。
        printer_fields.dmOrientation = DMORIENT_PORTRAIT as i16;
        printer_fields.dmPaperSize = DMPAPER_USER as i16;
        printer_fields.dmPaperWidth = width_tenths_mm;
        printer_fields.dmPaperLength = length_tenths_mm;
    }
    devmode.dmFields |= DM_ORIENTATION | DM_PAPERSIZE | DM_PAPERWIDTH | DM_PAPERLENGTH;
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
            return Err("打开打印机失败，无法读取驱动 DEVMODE".to_string());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_paper_devmode_uses_tenths_of_millimeters() {
        let mut devmode = DEVMODEW {
            dmSize: mem::size_of::<DEVMODEW>() as u16,
            ..DEVMODEW::default()
        };
        apply_custom_paper_fields(&mut devmode, 500, 300);

        assert_eq!(devmode.dmSize, mem::size_of::<DEVMODEW>() as u16);
        assert_eq!(
            devmode.dmFields,
            DM_ORIENTATION | DM_PAPERSIZE | DM_PAPERWIDTH | DM_PAPERLENGTH
        );
        unsafe {
            let printer_fields = devmode.Anonymous1.Anonymous1;
            assert_eq!(printer_fields.dmOrientation, DMORIENT_PORTRAIT as i16);
            assert_eq!(printer_fields.dmPaperSize, DMPAPER_USER as i16);
            assert_eq!(printer_fields.dmPaperWidth, 500);
            assert_eq!(printer_fields.dmPaperLength, 300);
        }
    }

    #[test]
    fn custom_paper_devmode_sets_portrait_orientation() {
        let mut devmode = DEVMODEW::default();
        apply_custom_paper_fields(&mut devmode, 400, 800);

        unsafe {
            let printer_fields = devmode.Anonymous1.Anonymous1;
            assert_eq!(printer_fields.dmOrientation, DMORIENT_PORTRAIT as i16);
            assert_eq!(printer_fields.dmPaperSize, DMPAPER_USER as i16);
            assert_eq!(printer_fields.dmPaperWidth, 400);
            assert_eq!(printer_fields.dmPaperLength, 800);
        }
    }

    #[test]
    fn target_device_rect_uses_printer_dpi() {
        let target = target_device_rect_for_dpi(640, 320, 203, 203, 300, 300);

        assert_eq!(target.width_px, 946);
        assert_eq!(target.height_px, 473);
    }

    #[test]
    fn target_device_rect_clamps_small_rounding_overflow_to_physical_paper() {
        assert_eq!(
            clamp_rounding_overflow_to_physical_paper("高度", 473, 472),
            472
        );
        assert_eq!(
            clamp_rounding_overflow_to_physical_paper("宽度", 949, 945),
            945
        );
    }

    #[test]
    fn target_device_rect_keeps_large_overflow_for_diagnostics() {
        assert_eq!(
            clamp_rounding_overflow_to_physical_paper("高度", 520, 472),
            520
        );
    }

    #[test]
    fn rgba_to_bgra_dib_section_bytes_removes_alpha() {
        let rgba = vec![
            255, 0, 0, 255, 0, 128, 0, 128, 0, 0, 255, 0, 10, 20, 30, 255,
        ];
        let dib = rgba_to_bgra_dib_section_bytes(2, 2, &rgba).expect("转换 DIBSection 数据失败");

        assert_eq!(dib.stride, 8);
        assert_eq!(
            dib.bytes,
            vec![0, 0, 255, 0, 127, 191, 127, 0, 255, 255, 255, 0, 30, 20, 10, 0,]
        );
    }

    #[test]
    fn bitmap_whiteness_detects_mostly_blank_bitmap() {
        let bitmap = crate::render::bitmap_ops::Bitmap {
            width_px: 2,
            height_px: 2,
            dpi_x: 203,
            dpi_y: 203,
            rgba_bytes: vec![
                255, 255, 255, 255, 250, 250, 250, 255, 0, 0, 0, 255, 10, 20, 30, 255,
            ],
        };

        assert_eq!(bitmap_whiteness(&bitmap), 0.5);
    }

    #[test]
    fn scale_bitmap_to_device_dpi_uses_nearest_neighbor() {
        let bitmap = crate::render::bitmap_ops::Bitmap {
            width_px: 2,
            height_px: 2,
            dpi_x: 203,
            dpi_y: 203,
            rgba_bytes: vec![10, 0, 0, 255, 20, 0, 0, 255, 30, 0, 0, 255, 40, 0, 0, 255],
        };
        let scaled = scale_bitmap_to_device_dpi(
            &bitmap,
            &DeviceRect {
                width_px: 4,
                height_px: 2,
            },
        )
        .expect("缩放到目标设备像素失败");

        let red_values = scaled
            .rgba_bytes
            .chunks_exact(4)
            .map(|pixel| pixel[0])
            .collect::<Vec<_>>();
        assert_eq!(scaled.width_px, 4);
        assert_eq!(scaled.height_px, 2);
        assert_eq!(red_values, vec![10, 10, 20, 20, 30, 30, 40, 40]);
    }

    #[test]
    fn batch_paper_size_must_be_consistent() {
        let bitmap = crate::render::bitmap_ops::Bitmap {
            width_px: 1,
            height_px: 1,
            dpi_x: 203,
            dpi_y: 203,
            rgba_bytes: vec![255, 255, 255, 255],
        };
        let pages = vec![
            PrintBitmapPage {
                item_index: 0,
                bitmap: bitmap.clone(),
                paper_size: paper::PaperSize {
                    width_mm: 80.0,
                    height_mm: 40.0,
                },
            },
            PrintBitmapPage {
                item_index: 1,
                bitmap,
                paper_size: paper::PaperSize {
                    width_mm: 50.0,
                    height_mm: 30.0,
                },
            },
        ];

        let error = validate_batch_paper_size(&pages).expect_err("混用纸张应被拒绝");

        assert!(error.contains("不同纸张"));
    }

    #[test]
    fn monochrome_black_runs_merges_contiguous_black_pixels() {
        let bitmap = crate::render::bitmap_ops::Bitmap {
            width_px: 5,
            height_px: 2,
            dpi_x: 203,
            dpi_y: 203,
            rgba_bytes: vec![
                255, 255, 255, 255, 0, 0, 0, 255, 20, 20, 20, 255, 255, 255, 255, 255, 0, 0, 0,
                255, 30, 30, 30, 255, 30, 30, 30, 255, 255, 255, 255, 255, 255, 255, 255, 255, 40,
                40, 40, 255,
            ],
        };
        let runs = monochrome_black_runs(&bitmap, 210).expect("生成黑色 run 失败");

        assert_eq!(
            runs,
            vec![
                BlackRun {
                    x: 1,
                    y: 0,
                    width: 2,
                },
                BlackRun {
                    x: 4,
                    y: 0,
                    width: 1,
                },
                BlackRun {
                    x: 0,
                    y: 1,
                    width: 2,
                },
                BlackRun {
                    x: 4,
                    y: 1,
                    width: 1,
                },
            ]
        );
    }
}

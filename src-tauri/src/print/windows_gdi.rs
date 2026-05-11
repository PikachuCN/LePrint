use std::{mem, ptr};

use windows_sys::Win32::{
    Graphics::Gdi::{
        CreateDCW, DeleteDC, GetDeviceCaps, SetStretchBltMode, StretchDIBits, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DEVMODEW, DIB_RGB_COLORS, DMORIENT_LANDSCAPE, DMORIENT_PORTRAIT,
        DM_IN_BUFFER, DM_ORIENTATION, DM_OUT_BUFFER, DM_PAPERLENGTH, DM_PAPERWIDTH, HORZRES,
        LOGPIXELSX, LOGPIXELSY, PHYSICALHEIGHT, PHYSICALOFFSETX, PHYSICALOFFSETY, PHYSICALWIDTH,
        SRCCOPY, STRETCH_HALFTONE, VERTRES,
    },
    Graphics::Printing::{
        ClosePrinter, DocumentPropertiesW, OpenPrinterW, PRINTER_ACCESS_USE, PRINTER_DEFAULTSW,
        PRINTER_HANDLE,
    },
    Storage::Xps::{EndDoc, EndPage, StartDocW, StartPage, DOCINFOW},
};

use super::{
    backend::{PrintBitmapJob, PrintJobResult, PrintJobStatus},
    paper,
};

pub fn print_bitmap(job: PrintBitmapJob) -> Result<PrintJobResult, String> {
    if job.bitmap.rgba_bytes.len()
        != job.bitmap.width_px as usize * job.bitmap.height_px as usize * 4
    {
        return Err("位图尺寸和 RGBA 数据长度不匹配".to_string());
    }

    let printer_name = to_wide(&job.printer_name);
    let mut devmode = job
        .paper_size
        .as_ref()
        .map(|paper_size| custom_paper_devmode(&printer_name, paper_size))
        .transpose()?;
    let devmode_ptr = devmode
        .as_mut()
        .map(|value| value.as_mut_ptr().cast::<DEVMODEW>())
        .unwrap_or(ptr::null_mut());
    let hdc = unsafe { CreateDCW(ptr::null(), printer_name.as_ptr(), ptr::null(), devmode_ptr) };
    if hdc.is_null() {
        return Err(format!("GDI 创建设备上下文失败：{}", job.printer_name));
    }

    let result = unsafe { print_bitmap_with_hdc(hdc, &job) };
    unsafe {
        DeleteDC(hdc);
    }

    result.map(|_| PrintJobResult {
        job_id: job.job_id,
        status: PrintJobStatus::Completed,
    })
}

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

    let start_doc = StartDocW(hdc, &doc_info);
    if start_doc <= 0 {
        return Err("GDI StartDoc 失败".to_string());
    }

    let print_result = (|| {
        let copies = job.copies.max(1);
        for _ in 0..copies {
            if StartPage(hdc) <= 0 {
                return Err("GDI StartPage 失败".to_string());
            }

            draw_bitmap(hdc, job)?;

            if EndPage(hdc) <= 0 {
                return Err("GDI EndPage 失败".to_string());
            }
        }

        Ok(())
    })();

    if EndDoc(hdc) <= 0 {
        return Err("GDI EndDoc 失败".to_string());
    }

    print_result
}

fn draw_bitmap(hdc: *mut std::ffi::c_void, job: &PrintBitmapJob) -> Result<(), String> {
    let bitmap = &job.bitmap;
    let bgra = rgba_to_bgra(&bitmap.rgba_bytes);
    let metrics = device_metrics(hdc)?;
    let target = target_device_rect(&metrics, bitmap)?;
    let bitmap_info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: bitmap.width_px as i32,
            biHeight: -(bitmap.height_px as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: bitmap.width_px * bitmap.height_px * 4,
            biXPelsPerMeter: dpi_to_pels_per_meter(bitmap.dpi_x),
            biYPelsPerMeter: dpi_to_pels_per_meter(bitmap.dpi_y),
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [Default::default()],
    };

    unsafe {
        SetStretchBltMode(hdc, STRETCH_HALFTONE);
    }
    let drawn = unsafe {
        StretchDIBits(
            hdc,
            0,
            0,
            target.width_px,
            target.height_px,
            0,
            0,
            bitmap.width_px as i32,
            bitmap.height_px as i32,
            bgra.as_ptr().cast(),
            &bitmap_info,
            DIB_RGB_COLORS,
            SRCCOPY,
        )
    };

    if drawn == 0 {
        return Err("GDI StretchDIBits 绘制失败".to_string());
    }

    Ok(())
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
    let target = target_device_rect_for_dpi(
        bitmap.width_px,
        bitmap.height_px,
        bitmap.dpi_x,
        bitmap.dpi_y,
        metrics.dpi_x,
        metrics.dpi_y,
    );

    if target.width_px > metrics.physical_width_px || target.height_px > metrics.physical_height_px
    {
        return Err(format!(
            "目标位图尺寸超出打印机物理纸张：目标 {} x {}px，物理 {} x {}px",
            target.width_px,
            target.height_px,
            metrics.physical_width_px,
            metrics.physical_height_px
        ));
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

fn dpi_to_pels_per_meter(dpi: u32) -> i32 {
    (f64::from(dpi) / 0.0254).round() as i32
}

fn rgba_to_bgra(rgba: &[u8]) -> Vec<u8> {
    let mut bgra = Vec::with_capacity(rgba.len());
    for pixel in rgba.chunks_exact(4) {
        bgra.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
    }
    bgra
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
        apply_custom_paper_fields(devmode, width, length, paper_orientation(paper_size));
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

fn apply_custom_paper_fields(
    devmode: &mut DEVMODEW,
    width_tenths_mm: i16,
    length_tenths_mm: i16,
    orientation: u32,
) {
    unsafe {
        let printer_fields = &mut devmode.Anonymous1.Anonymous1;
        printer_fields.dmOrientation = orientation as i16;
        printer_fields.dmPaperWidth = width_tenths_mm;
        printer_fields.dmPaperLength = length_tenths_mm;
    }
    devmode.dmFields |= DM_ORIENTATION | DM_PAPERWIDTH | DM_PAPERLENGTH;
}

fn paper_orientation(paper_size: &paper::PaperSize) -> u32 {
    if paper_size.width_mm > paper_size.height_mm {
        DMORIENT_LANDSCAPE
    } else {
        DMORIENT_PORTRAIT
    }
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
        apply_custom_paper_fields(&mut devmode, 500, 300, DMORIENT_LANDSCAPE);

        assert_eq!(devmode.dmSize, mem::size_of::<DEVMODEW>() as u16);
        assert_eq!(
            devmode.dmFields,
            DM_ORIENTATION | DM_PAPERWIDTH | DM_PAPERLENGTH
        );
        unsafe {
            let printer_fields = devmode.Anonymous1.Anonymous1;
            assert_eq!(printer_fields.dmOrientation, DMORIENT_LANDSCAPE as i16);
            assert_eq!(printer_fields.dmPaperSize, 0);
            assert_eq!(printer_fields.dmPaperWidth, 500);
            assert_eq!(printer_fields.dmPaperLength, 300);
        }
    }

    #[test]
    fn custom_paper_devmode_sets_portrait_orientation() {
        let mut devmode = DEVMODEW::default();
        apply_custom_paper_fields(&mut devmode, 400, 800, DMORIENT_PORTRAIT);

        unsafe {
            let printer_fields = devmode.Anonymous1.Anonymous1;
            assert_eq!(printer_fields.dmOrientation, DMORIENT_PORTRAIT as i16);
            assert_eq!(printer_fields.dmPaperSize, 0);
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
}

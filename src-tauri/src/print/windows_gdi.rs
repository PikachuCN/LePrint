use std::{mem, ptr};

use windows_sys::Win32::{
    Graphics::Gdi::{
        CreateDCW, DeleteDC, StretchDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
        SRCCOPY,
    },
    Storage::Xps::{EndDoc, EndPage, StartDocW, StartPage, DOCINFOW},
};

use super::backend::{PrintBitmapJob, PrintJobResult, PrintJobStatus};

pub fn print_bitmap(job: PrintBitmapJob) -> Result<PrintJobResult, String> {
    if job.bitmap.rgba_bytes.len()
        != job.bitmap.width_px as usize * job.bitmap.height_px as usize * 4
    {
        return Err("位图尺寸和 RGBA 数据长度不匹配".to_string());
    }

    let printer_name = to_wide(&job.printer_name);
    let hdc = unsafe { CreateDCW(ptr::null(), printer_name.as_ptr(), ptr::null(), ptr::null()) };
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
    let bitmap_info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: bitmap.width_px as i32,
            biHeight: -(bitmap.height_px as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: bitmap.width_px * bitmap.height_px * 4,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [Default::default()],
    };

    let drawn = unsafe {
        StretchDIBits(
            hdc,
            0,
            0,
            bitmap.width_px as i32,
            bitmap.height_px as i32,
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

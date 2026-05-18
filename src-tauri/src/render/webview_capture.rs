#![allow(dead_code)]

use std::{ffi::c_void, io::Cursor, mem, ptr, sync::mpsc, time::Duration};

use image::ImageReader;
use qrcodegen::{QrCode, QrCodeEcc};
use serde_json::Value;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
#[cfg(windows)]
use webview2_com::{
    CapturePreviewCompletedHandler, CoTaskMemPWSTR, ExecuteScriptCompletedHandler,
    Microsoft::Web::WebView2::Win32::COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
};
#[cfg(windows)]
use windows::Win32::{
    Foundation::{HGLOBAL, RECT as WinRect},
    System::Com::{
        IStream, StructuredStorage::CreateStreamOnHGlobal, STATFLAG_NONAME, STREAM_SEEK_SET,
    },
};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::Gdi::{
        BitBlt, CreateCompatibleDC, CreateDIBSection, CreateFontW, CreatePen, CreateSolidBrush,
        DeleteDC, DeleteObject, DrawTextW, FillRect, GetDC, GetDIBits, GetStockObject, LineTo,
        MoveToEx, Rectangle, ReleaseDC, SelectObject, SetBkMode, SetTextColor, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET,
        DEFAULT_PITCH, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_RIGHT,
        DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, FW_BOLD, FW_NORMAL, NULL_BRUSH,
        OUT_DEFAULT_PRECIS, PS_SOLID, TRANSPARENT, WHITENESS,
    },
};

use crate::{
    render::{
        barcode,
        bitmap_ops::{mm_to_px, Bitmap},
    },
    template::{
        schema::{
            BorderStyle, CodeStyle, ComponentBase, LabelComponent, LabelTemplate, TemplateMode,
        },
        variable,
    },
};

const RENDER_TIMEOUT: Duration = Duration::from_secs(15);
const CAPTURE_WINDOW_LABEL: &str = "label-print-hidden-renderer";

pub fn render_template_bitmap(
    app_handle: &tauri::AppHandle,
    template: &LabelTemplate,
    data: &Value,
    debug_grid: bool,
) -> Result<Bitmap, String> {
    render_template_bitmap_with_dpi(app_handle, template, data, debug_grid, template.size.dpi)
}

pub fn render_template_bitmap_with_dpi(
    app_handle: &tauri::AppHandle,
    template: &LabelTemplate,
    data: &Value,
    debug_grid: bool,
    dpi: u32,
) -> Result<Bitmap, String> {
    let mut render_template = template.clone();
    render_template.size.dpi = dpi;
    let html = crate::render::html_builder::build_label_html(&render_template, data, debug_grid)?;
    let width_px = mm_to_px(render_template.size.width_mm, dpi);
    let height_px = mm_to_px(render_template.size.height_mm, dpi);
    capture_html_bitmap(app_handle, html, width_px, height_px, dpi)
}

fn capture_html_bitmap(
    app_handle: &tauri::AppHandle,
    html: String,
    width_px: u32,
    height_px: u32,
    dpi: u32,
) -> Result<Bitmap, String> {
    #[cfg(windows)]
    {
        capture_html_bitmap_windows(app_handle, html, width_px, height_px, dpi)
    }

    #[cfg(not(windows))]
    {
        let _ = (app_handle, html, width_px, height_px, dpi);
        Err("当前平台暂未实现 WebView2 位图捕获".to_string())
    }
}

#[cfg(windows)]
fn capture_html_bitmap_windows(
    app_handle: &tauri::AppHandle,
    html: String,
    width_px: u32,
    height_px: u32,
    dpi: u32,
) -> Result<Bitmap, String> {
    let (tx, rx) = mpsc::channel();
    let handle = app_handle.clone();
    app_handle
        .run_on_main_thread(move || {
            start_html_render_on_main_thread(&handle, html, width_px, height_px, tx);
        })
        .map_err(|error| format!("调度 WebView2 渲染任务失败：{error}"))?;

    rx.recv_timeout(RENDER_TIMEOUT).map_err(|error| {
        format!("WEBVIEW_CAPTURE_FAILED: 等待 WebView2 导航启动失败：{error}")
    })??;

    wait_for_label_ready(app_handle, RENDER_TIMEOUT)?;
    let png_bytes = capture_preview_png(app_handle)?;
    png_to_bitmap(&png_bytes, dpi)
}

#[cfg(windows)]
fn start_html_render_on_main_thread(
    app_handle: &tauri::AppHandle,
    html: String,
    width_px: u32,
    height_px: u32,
    tx: mpsc::Sender<Result<(), String>>,
) {
    let window = if let Some(window) = app_handle.get_webview_window(CAPTURE_WINDOW_LABEL) {
        if let Err(error) = window.hide() {
            tracing::warn!("隐藏复用的 WebView2 渲染窗口失败：{error}");
        }
        window
    } else {
        let Ok(blank_url) = "about:blank".parse() else {
            let _ = tx.send(Err("创建 WebView2 空白地址失败".to_string()));
            return;
        };

        match WebviewWindowBuilder::new(
            app_handle,
            CAPTURE_WINDOW_LABEL,
            WebviewUrl::External(blank_url),
        )
        .title("LePrint Hidden Renderer")
        .inner_size(width_px as f64, height_px as f64)
        .position(-32000.0, -32000.0)
        .resizable(false)
        .skip_taskbar(true)
        .decorations(false)
        .visible(false)
        .build()
        {
            Ok(window) => window,
            Err(error) => {
                let _ = tx.send(Err(format!("创建隐藏 WebView2 渲染窗口失败：{error}")));
                return;
            }
        }
    };

    if let Err(error) = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
        width: width_px,
        height: height_px,
    })) {
        let _ = tx.send(Err(format!("设置 WebView2 渲染视口失败：{error}")));
        return;
    }

    let tx_for_handle = tx.clone();
    if let Err(error) = window.with_webview(move |platform_webview| {
        let result = (|| {
            let controller = platform_webview.controller();
            unsafe {
                controller
                    .SetBounds(WinRect {
                        left: 0,
                        top: 0,
                        right: width_px as i32,
                        bottom: height_px as i32,
                    })
                    .map_err(|error| format!("设置 WebView2 控制器尺寸失败：{error}"))?;
                controller
                    .SetIsVisible(true)
                    .map_err(|error| format!("显示 WebView2 控制器失败：{error}"))?;
                let webview = controller
                    .CoreWebView2()
                    .map_err(|error| format!("获取 WebView2 核心对象失败：{error}"))?;
                let html_wide = CoTaskMemPWSTR::from(html.as_str());
                webview
                    .NavigateToString(*html_wide.as_ref().as_pcwstr())
                    .map_err(|error| format!("注入标签 HTML 失败：{error}"))?;
            }
            Ok(())
        })();
        let _ = tx_for_handle.send(result);
    }) {
        let _ = tx.send(Err(format!("访问 WebView2 句柄失败：{error}")));
    }
}

#[cfg(windows)]
fn wait_for_label_ready(app_handle: &tauri::AppHandle, timeout: Duration) -> Result<(), String> {
    let deadline = std::time::Instant::now() + timeout;

    loop {
        if std::time::Instant::now() > deadline {
            return Err("RENDER_TIMEOUT: 等待 window.__LABEL_READY__ 超时".to_string());
        }

        if evaluate_label_ready(app_handle)? {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(windows)]
fn evaluate_label_ready(app_handle: &tauri::AppHandle) -> Result<bool, String> {
    let (tx, rx) = mpsc::channel();
    let handle = app_handle.clone();
    app_handle
        .run_on_main_thread(move || {
            evaluate_label_ready_on_main_thread(&handle, tx);
        })
        .map_err(|error| format!("调度 WebView2 ready 检测失败：{error}"))?;

    rx.recv_timeout(Duration::from_secs(1))
        .map_err(|error| format!("接收 WebView2 ready 检测结果失败：{error}"))?
}

#[cfg(windows)]
fn evaluate_label_ready_on_main_thread(
    app_handle: &tauri::AppHandle,
    tx: mpsc::Sender<Result<bool, String>>,
) {
    let Some(window) = app_handle.get_webview_window(CAPTURE_WINDOW_LABEL) else {
        let _ = tx.send(Err("隐藏 WebView2 渲染窗口不存在".to_string()));
        return;
    };

    let tx_for_handle = tx.clone();
    if let Err(error) = window.with_webview(move |platform_webview| {
        let tx_for_callback = tx_for_handle.clone();
        let result = (|| {
            let controller = platform_webview.controller();
            unsafe {
                let webview = controller
                    .CoreWebView2()
                    .map_err(|error| format!("获取 WebView2 核心对象失败：{error}"))?;
                let script = CoTaskMemPWSTR::from("Boolean(window.__LABEL_READY__)");
                let handler =
                    ExecuteScriptCompletedHandler::create(Box::new(move |error_code, result| {
                        let ready = error_code.is_ok() && result.trim_matches('"') == "true";
                        let _ = tx_for_callback.send(Ok(ready));
                        Ok(())
                    }));
                webview
                    .ExecuteScript(*script.as_ref().as_pcwstr(), &handler)
                    .map_err(|error| format!("执行 WebView2 ready 检测失败：{error}"))?;
            }
            Ok::<(), String>(())
        })();
        if let Err(error) = result {
            let _ = tx_for_handle.send(Err(error));
        }
    }) {
        let _ = tx.send(Err(format!("访问 WebView2 句柄失败：{error}")));
    }
}

#[cfg(windows)]
fn capture_preview_png(app_handle: &tauri::AppHandle) -> Result<Vec<u8>, String> {
    let (tx, rx) = mpsc::channel();
    let handle = app_handle.clone();
    app_handle
        .run_on_main_thread(move || {
            capture_preview_png_on_main_thread(&handle, tx);
        })
        .map_err(|error| format!("调度 WebView2 PNG 捕获失败：{error}"))?;

    rx.recv_timeout(RENDER_TIMEOUT)
        .map_err(|error| format!("WEBVIEW_CAPTURE_FAILED: 等待 WebView2 PNG 捕获失败：{error}"))?
}

#[cfg(windows)]
fn capture_preview_png_on_main_thread(
    app_handle: &tauri::AppHandle,
    tx: mpsc::Sender<Result<Vec<u8>, String>>,
) {
    let Some(window) = app_handle.get_webview_window(CAPTURE_WINDOW_LABEL) else {
        let _ = tx.send(Err("隐藏 WebView2 渲染窗口不存在".to_string()));
        return;
    };

    let tx_for_handle = tx.clone();
    if let Err(error) = window.with_webview(move |platform_webview| {
        let tx_for_callback = tx_for_handle.clone();
        let result = (|| {
            let controller = platform_webview.controller();
            let stream = unsafe { CreateStreamOnHGlobal(HGLOBAL(std::ptr::null_mut()), true) }
                .map_err(|error| format!("创建 WebView2 PNG 内存流失败：{error}"))?;
            let stream_for_read = stream.clone();
            let handler = CapturePreviewCompletedHandler::create(Box::new(move |error_code| {
                let result = error_code
                    .map_err(|error| {
                        format!("WEBVIEW_CAPTURE_FAILED: WebView2 PNG 捕获失败：{error}")
                    })
                    .and_then(|()| read_stream_bytes(&stream_for_read));
                let _ = tx_for_callback.send(result);
                Ok(())
            }));
            unsafe {
                controller
                    .CoreWebView2()
                    .map_err(|error| format!("获取 WebView2 核心对象失败：{error}"))?
                    .CapturePreview(
                        COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
                        &stream,
                        &handler,
                    )
                    .map_err(|error| format!("调用 WebView2 CapturePreview 失败：{error}"))?;
            }
            Ok::<(), String>(())
        })();
        if let Err(error) = result {
            let _ = tx_for_handle.send(Err(error));
        }
    }) {
        let _ = tx.send(Err(format!("访问 WebView2 句柄失败：{error}")));
    }
}

#[cfg(windows)]
fn read_stream_bytes(stream: &IStream) -> Result<Vec<u8>, String> {
    let mut stat = Default::default();
    unsafe {
        stream
            .Stat(&mut stat, STATFLAG_NONAME)
            .map_err(|error| format!("读取 PNG 内存流大小失败：{error}"))?;
        stream
            .Seek(0, STREAM_SEEK_SET, None)
            .map_err(|error| format!("重置 PNG 内存流位置失败：{error}"))?;
    }

    let mut bytes = vec![0_u8; stat.cbSize as usize];
    let mut total_read = 0_usize;
    while total_read < bytes.len() {
        let mut read = 0_u32;
        let chunk = (bytes.len() - total_read).min(u32::MAX as usize) as u32;
        let result = unsafe {
            stream.Read(
                bytes[total_read..].as_mut_ptr().cast(),
                chunk,
                Some(&mut read),
            )
        };
        if result.is_err() {
            return Err(format!("读取 PNG 内存流失败：{result:?}"));
        }
        if read == 0 {
            break;
        }
        total_read += read as usize;
    }
    bytes.truncate(total_read);
    Ok(bytes)
}

fn png_to_bitmap(png_bytes: &[u8], dpi: u32) -> Result<Bitmap, String> {
    let image = ImageReader::new(Cursor::new(png_bytes))
        .with_guessed_format()
        .map_err(|error| format!("识别 WebView2 PNG 格式失败：{error}"))?
        .decode()
        .map_err(|error| format!("解码 WebView2 PNG 失败：{error}"))?
        .to_rgba8();

    Ok(Bitmap {
        width_px: image.width(),
        height_px: image.height(),
        dpi_x: dpi,
        dpi_y: dpi,
        rgba_bytes: image.into_raw(),
    })
}

pub fn render_preview_bitmap(
    template: &LabelTemplate,
    data: &Value,
    debug_grid: bool,
) -> Result<Bitmap, String> {
    if !matches!(template.mode, TemplateMode::Structured) {
        return render_html_placeholder_bitmap(template);
    }

    let width_px = mm_to_px(template.size.width_mm, template.size.dpi);
    let height_px = mm_to_px(template.size.height_mm, template.size.dpi);

    let canvas = GdiCanvas::new(width_px, height_px, template.size.dpi)?;
    canvas.clear_white()?;
    if debug_grid {
        canvas.draw_debug_grid(template.size.width_mm, template.size.height_mm)?;
    }

    for component in &template.components {
        canvas.draw_component(component, data)?;
    }

    canvas.finish()
}

fn render_html_placeholder_bitmap(template: &LabelTemplate) -> Result<Bitmap, String> {
    let width_px = mm_to_px(template.size.width_mm, template.size.dpi);
    let height_px = mm_to_px(template.size.height_mm, template.size.dpi);
    let canvas = GdiCanvas::new(width_px, height_px, template.size.dpi)?;
    canvas.clear_white()?;
    canvas.draw_text_box(
        &ComponentBase {
            id: "html-placeholder".to_string(),
            x_mm: 2.0,
            y_mm: 2.0,
            width_mm: template.size.width_mm - 4.0,
            height_mm: template.size.height_mm - 4.0,
            name: None,
            rotate: None,
            visible: None,
            z_index: None,
            locked: None,
        },
        "HTML 模板预览将在 WebView2 捕获里程碑接入",
        None,
        9.0,
        false,
        false,
        false,
        None,
        None,
        None,
        Some("center"),
        Some("middle"),
        None,
        None,
        false,
        true,
    )?;
    canvas.finish()
}

struct GdiCanvas {
    screen_dc: *mut c_void,
    memory_dc: *mut c_void,
    bitmap: *mut c_void,
    old_bitmap: *mut c_void,
    width_px: u32,
    height_px: u32,
    dpi: u32,
}

impl GdiCanvas {
    fn new(width_px: u32, height_px: u32, dpi: u32) -> Result<Self, String> {
        let screen_dc = unsafe { GetDC(HWND::default()) };
        if screen_dc.is_null() {
            return Err("创建屏幕 DC 失败".to_string());
        }

        let memory_dc = unsafe { CreateCompatibleDC(screen_dc) };
        if memory_dc.is_null() {
            unsafe {
                ReleaseDC(HWND::default(), screen_dc);
            }
            return Err("创建内存 DC 失败".to_string());
        }

        let mut bits: *mut c_void = ptr::null_mut();
        let bitmap_info = bitmap_info(width_px, height_px);
        let bitmap = unsafe {
            CreateDIBSection(
                memory_dc,
                &bitmap_info,
                DIB_RGB_COLORS,
                &mut bits,
                ptr::null_mut(),
                0,
            )
        };

        if bitmap.is_null() {
            unsafe {
                DeleteDC(memory_dc);
                ReleaseDC(HWND::default(), screen_dc);
            }
            return Err("创建 DIB 位图失败".to_string());
        }

        let old_bitmap = unsafe { SelectObject(memory_dc, bitmap) };

        Ok(Self {
            screen_dc,
            memory_dc,
            bitmap,
            old_bitmap,
            width_px,
            height_px,
            dpi,
        })
    }

    fn clear_white(&self) -> Result<(), String> {
        let ok = unsafe {
            BitBlt(
                self.memory_dc,
                0,
                0,
                self.width_px as i32,
                self.height_px as i32,
                ptr::null_mut(),
                0,
                0,
                WHITENESS,
            )
        };
        if ok == 0 {
            return Err("填充白色背景失败".to_string());
        }
        Ok(())
    }

    fn draw_debug_grid(&self, width_mm: f64, height_mm: f64) -> Result<(), String> {
        let ten_mm = mm_to_px(10.0, self.dpi).max(1) as i32;
        let grid_color = rgb(178, 191, 230);

        for x in (0..=mm_to_px(width_mm, self.dpi) as i32).step_by(ten_mm as usize) {
            self.draw_line(x, 0, x, self.height_px as i32, grid_color, 1)?;
        }
        for y in (0..=mm_to_px(height_mm, self.dpi) as i32).step_by(ten_mm as usize) {
            self.draw_line(0, y, self.width_px as i32, y, grid_color, 1)?;
        }

        Ok(())
    }

    fn draw_component(&self, component: &LabelComponent, data: &Value) -> Result<(), String> {
        match component {
            LabelComponent::Text(component) => {
                if component.base.visible == Some(false) {
                    return Ok(());
                }
                let text = component
                    .binding
                    .as_deref()
                    .and_then(|binding| variable::resolve_binding(data, binding))
                    .or_else(|| {
                        component
                            .text
                            .as_deref()
                            .map(|text| variable::interpolate_text(text, data))
                    })
                    .unwrap_or_default();
                self.draw_text_box(
                    &component.base,
                    &if component.binding.is_some() {
                        text
                    } else {
                        rich_text_to_plain_text(&text)
                    },
                    component.style.font_family.as_deref(),
                    component.style.font_size_pt.unwrap_or(9.0),
                    component.style.bold.unwrap_or(false),
                    component.style.italic.unwrap_or(false),
                    component.style.reverse.unwrap_or(false),
                    component.style.background.as_deref(),
                    component.style.color.as_deref(),
                    component.style.border.as_ref(),
                    component.style.align.as_deref(),
                    component.style.vertical_align.as_deref(),
                    component.style.min_font_size_pt,
                    component.style.max_font_size_pt,
                    component.style.auto_fit.unwrap_or(false),
                    component.style.multiline.unwrap_or(false),
                )
            }
            LabelComponent::Qrcode(component) => {
                if component.base.visible == Some(false) {
                    return Ok(());
                }
                let value = component
                    .binding
                    .as_deref()
                    .and_then(|binding| variable::resolve_binding(data, binding))
                    .or_else(|| {
                        component
                            .value
                            .as_deref()
                            .map(|value| variable::interpolate_text(value, data))
                    })
                    .unwrap_or_default();
                self.draw_qrcode(
                    &component.base,
                    &value,
                    component.error_correction.as_deref(),
                    component.style.as_ref(),
                )
            }
            LabelComponent::Barcode(component) => {
                if component.base.visible == Some(false) {
                    return Ok(());
                }
                let value = component
                    .binding
                    .as_deref()
                    .and_then(|binding| variable::resolve_binding(data, binding))
                    .or_else(|| {
                        component
                            .value
                            .as_deref()
                            .map(|value| variable::interpolate_text(value, data))
                    })
                    .unwrap_or_default();
                self.draw_barcode(
                    &component.base,
                    &value,
                    component.format.as_deref(),
                    component.show_text.unwrap_or(false),
                    component.style.as_ref(),
                )
            }
            LabelComponent::Rect(component) => {
                if component.base.visible == Some(false) {
                    return Ok(());
                }
                self.draw_rect_component(
                    &component.base,
                    component.style.background.as_deref(),
                    component.style.border.as_ref(),
                )
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text_box(
        &self,
        base: &ComponentBase,
        text: &str,
        font_family: Option<&str>,
        font_size_pt: f64,
        bold: bool,
        italic: bool,
        reverse: bool,
        background: Option<&str>,
        color: Option<&str>,
        border: Option<&BorderStyle>,
        align: Option<&str>,
        vertical_align: Option<&str>,
        min_font_size_pt: Option<f64>,
        max_font_size_pt: Option<f64>,
        auto_fit: bool,
        multiline: bool,
    ) -> Result<(), String> {
        let rect = self.base_rect(base);
        let background_color = if reverse {
            Some(rgb(0, 0, 0))
        } else {
            background.and_then(parse_color)
        };
        if let Some(color) = background_color {
            self.fill_rect(rect, color)?;
        }

        if let Some(border) = border {
            self.stroke_border(rect, border)?;
        }

        let mut text_rect = inset_rect(rect, 2);
        let resolved_font_size_pt = if auto_fit {
            self.fit_font_size(
                text_rect,
                text,
                font_size_pt,
                min_font_size_pt,
                max_font_size_pt,
                font_family,
                bold,
                italic,
                align,
                multiline,
            )?
        } else {
            font_size_pt
        };

        let font = create_font(font_family, resolved_font_size_pt, self.dpi, bold, italic)?;
        let old_font = unsafe { SelectObject(self.memory_dc, font) };
        unsafe {
            SetBkMode(self.memory_dc, TRANSPARENT as i32);
            SetTextColor(
                self.memory_dc,
                if reverse {
                    rgb(255, 255, 255)
                } else {
                    color.and_then(parse_color).unwrap_or_else(|| rgb(0, 0, 0))
                },
            );
        }

        if vertical_align == Some("middle") || vertical_align == Some("bottom") {
            let mut measure_rect = text_rect;
            let mut text_utf16 = to_wide(text);
            let format = draw_text_flags(align, false, multiline) | DT_CALCRECT;
            unsafe {
                DrawTextW(
                    self.memory_dc,
                    text_utf16.as_mut_ptr(),
                    (text_utf16.len().saturating_sub(1)) as i32,
                    &mut measure_rect,
                    format,
                );
            }
            let text_height = measure_rect.bottom - measure_rect.top;
            if vertical_align == Some("middle") {
                let top =
                    text_rect.top + ((text_rect.bottom - text_rect.top - text_height) / 2).max(0);
                text_rect.top = top;
            } else {
                text_rect.top = (text_rect.bottom - text_height).max(text_rect.top);
            }
        }

        let mut text_utf16 = to_wide(text);
        let draw_result = unsafe {
            DrawTextW(
                self.memory_dc,
                text_utf16.as_mut_ptr(),
                (text_utf16.len().saturating_sub(1)) as i32,
                &mut text_rect,
                draw_text_flags(align, true, multiline),
            )
        };

        unsafe {
            SelectObject(self.memory_dc, old_font);
            DeleteObject(font);
        }

        if draw_result == 0 {
            return Err(format!("绘制文本组件失败：{}", base.id));
        }

        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn fit_font_size(
        &self,
        rect: RECT,
        text: &str,
        font_size_pt: f64,
        min_font_size_pt: Option<f64>,
        max_font_size_pt: Option<f64>,
        font_family: Option<&str>,
        bold: bool,
        italic: bool,
        align: Option<&str>,
        multiline: bool,
    ) -> Result<f64, String> {
        if text.trim().is_empty() {
            return Ok(font_size_pt);
        }

        let min = min_font_size_pt.unwrap_or(6.0).max(1.0);
        let max = max_font_size_pt.unwrap_or(font_size_pt).max(min);
        let mut low = min.min(max);
        let mut high = max.max(min);

        for _ in 0..12 {
            let mid = (low + high) / 2.0;
            if self.text_fits(rect, text, font_family, mid, bold, italic, align, multiline)? {
                low = mid;
            } else {
                high = mid;
            }
        }

        Ok(low)
    }

    #[allow(clippy::too_many_arguments)]
    fn text_fits(
        &self,
        rect: RECT,
        text: &str,
        font_family: Option<&str>,
        font_size_pt: f64,
        bold: bool,
        italic: bool,
        align: Option<&str>,
        multiline: bool,
    ) -> Result<bool, String> {
        let measured = self.measure_text_rect(
            rect,
            text,
            font_family,
            font_size_pt,
            bold,
            italic,
            align,
            multiline,
        )?;
        let available_width = rect.right - rect.left;
        let available_height = rect.bottom - rect.top;
        let measured_width = measured.right - measured.left;
        let measured_height = measured.bottom - measured.top;

        Ok(measured_width <= available_width && measured_height <= available_height)
    }

    #[allow(clippy::too_many_arguments)]
    fn measure_text_rect(
        &self,
        rect: RECT,
        text: &str,
        font_family: Option<&str>,
        font_size_pt: f64,
        bold: bool,
        italic: bool,
        align: Option<&str>,
        multiline: bool,
    ) -> Result<RECT, String> {
        let font = create_font(font_family, font_size_pt, self.dpi, bold, italic)?;
        let old_font = unsafe { SelectObject(self.memory_dc, font) };
        let mut measure_rect = rect;
        let mut text_utf16 = to_wide(text);
        let draw_result = unsafe {
            DrawTextW(
                self.memory_dc,
                text_utf16.as_mut_ptr(),
                (text_utf16.len().saturating_sub(1)) as i32,
                &mut measure_rect,
                draw_text_flags(align, false, multiline) | DT_CALCRECT,
            )
        };
        unsafe {
            SelectObject(self.memory_dc, old_font);
            DeleteObject(font);
        }

        if draw_result == 0 {
            return Err("测量文本尺寸失败".to_string());
        }

        Ok(measure_rect)
    }

    fn draw_rect_component(
        &self,
        base: &ComponentBase,
        background: Option<&str>,
        border: Option<&BorderStyle>,
    ) -> Result<(), String> {
        let rect = self.base_rect(base);
        if let Some(color) = background.and_then(parse_color) {
            self.fill_rect(rect, color)?;
        }
        if let Some(border) = border {
            self.stroke_border(rect, border)?;
        }
        Ok(())
    }

    fn draw_qrcode(
        &self,
        base: &ComponentBase,
        value: &str,
        error_correction: Option<&str>,
        style: Option<&CodeStyle>,
    ) -> Result<(), String> {
        let ecc = match error_correction.unwrap_or("M") {
            "L" => QrCodeEcc::Low,
            "Q" => QrCodeEcc::Quartile,
            "H" => QrCodeEcc::High,
            _ => QrCodeEcc::Medium,
        };
        let code =
            QrCode::encode_text(value, ecc).map_err(|_| format!("生成二维码失败：{}", base.id))?;
        let rect = self.base_rect(base);
        self.fill_rect(rect, code_background(style))?;
        self.stroke_code_border(rect, style)?;

        let content_rect = content_rect_after_border(rect, style);
        let size = code.size();
        let width = (content_rect.right - content_rect.left)
            .min(content_rect.bottom - content_rect.top)
            .max(1);
        let scale = (width / size).max(1);
        let qr_width = size * scale;
        let start_x =
            content_rect.left + ((content_rect.right - content_rect.left - qr_width) / 2).max(0);
        let start_y =
            content_rect.top + ((content_rect.bottom - content_rect.top - qr_width) / 2).max(0);

        for y in 0..size {
            for x in 0..size {
                if code.get_module(x, y) {
                    self.fill_rect(
                        RECT {
                            left: start_x + x * scale,
                            top: start_y + y * scale,
                            right: start_x + (x + 1) * scale,
                            bottom: start_y + (y + 1) * scale,
                        },
                        rgb(0, 0, 0),
                    )?;
                }
            }
        }
        Ok(())
    }

    fn draw_barcode(
        &self,
        base: &ComponentBase,
        value: &str,
        format: Option<&str>,
        show_text: bool,
        style: Option<&CodeStyle>,
    ) -> Result<(), String> {
        let encoded = barcode::encode_barcode(value, format)?;
        let rect = self.base_rect(base);
        self.fill_rect(rect, code_background(style))?;
        self.stroke_code_border(rect, style)?;

        let content_rect = content_rect_after_border(rect, style);
        let text_height = if show_text {
            mm_to_px(3.0, self.dpi) as i32
        } else {
            0
        };
        let barcode_rect = RECT {
            left: content_rect.left,
            top: content_rect.top,
            right: content_rect.right,
            bottom: (content_rect.bottom - text_height).max(content_rect.top + 1),
        };

        draw_modules(self, barcode_rect, &encoded.modules)?;

        if show_text {
            let text_base = ComponentBase {
                id: format!("{}_text", base.id),
                x_mm: base.x_mm,
                y_mm: base.y_mm + base.height_mm - 3.0,
                width_mm: base.width_mm,
                height_mm: 3.0,
                name: None,
                rotate: None,
                visible: None,
                z_index: None,
                locked: None,
            };
            self.draw_text_box(
                &text_base,
                value,
                None,
                6.0,
                false,
                false,
                false,
                None,
                None,
                None,
                Some("center"),
                Some("middle"),
                None,
                None,
                false,
                false,
            )?;
        }

        Ok(())
    }

    fn stroke_border(&self, rect: RECT, border: &BorderStyle) -> Result<(), String> {
        if border.width_px == 0 {
            return Ok(());
        }

        self.stroke_rect(
            rect,
            parse_color(&border.color).unwrap_or_else(|| rgb(0, 0, 0)),
            border.width_px,
        )
    }

    fn stroke_code_border(&self, rect: RECT, style: Option<&CodeStyle>) -> Result<(), String> {
        if let Some(border) = style.and_then(|style| style.border.as_ref()) {
            self.stroke_border(rect, border)?;
        }
        Ok(())
    }

    fn fill_rect(&self, rect: RECT, color: u32) -> Result<(), String> {
        let brush = unsafe { CreateSolidBrush(color) };
        if brush.is_null() {
            return Err("创建画刷失败".to_string());
        }
        let ok = unsafe { FillRect(self.memory_dc, &rect, brush) };
        unsafe {
            DeleteObject(brush);
        }
        if ok == 0 {
            return Err("填充矩形失败".to_string());
        }
        Ok(())
    }

    fn stroke_rect(&self, rect: RECT, color: u32, width_px: u32) -> Result<(), String> {
        let pen = unsafe { CreatePen(PS_SOLID, width_px.max(1) as i32, color) };
        if pen.is_null() {
            return Err("创建画笔失败".to_string());
        }
        let old_pen = unsafe { SelectObject(self.memory_dc, pen) };
        let old_brush = unsafe { SelectObject(self.memory_dc, GetStockObject(NULL_BRUSH)) };
        let ok = unsafe { Rectangle(self.memory_dc, rect.left, rect.top, rect.right, rect.bottom) };
        unsafe {
            SelectObject(self.memory_dc, old_brush);
            SelectObject(self.memory_dc, old_pen);
            DeleteObject(pen);
        }
        if ok == 0 {
            return Err("绘制矩形边框失败".to_string());
        }
        Ok(())
    }

    fn draw_line(
        &self,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: u32,
        width_px: u32,
    ) -> Result<(), String> {
        let pen = unsafe { CreatePen(PS_SOLID, width_px.max(1) as i32, color) };
        if pen.is_null() {
            return Err("创建网格画笔失败".to_string());
        }
        let old_pen = unsafe { SelectObject(self.memory_dc, pen) };
        let ok = unsafe {
            MoveToEx(self.memory_dc, x1, y1, ptr::null_mut()) != 0
                && LineTo(self.memory_dc, x2, y2) != 0
        };
        unsafe {
            SelectObject(self.memory_dc, old_pen);
            DeleteObject(pen);
        }
        if !ok {
            return Err("绘制网格线失败".to_string());
        }
        Ok(())
    }

    fn base_rect(&self, base: &ComponentBase) -> RECT {
        let left = mm_to_px(base.x_mm, self.dpi) as i32;
        let top = mm_to_px(base.y_mm, self.dpi) as i32;
        let width = mm_to_px(base.width_mm, self.dpi) as i32;
        let height = mm_to_px(base.height_mm, self.dpi) as i32;
        RECT {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    fn finish(self) -> Result<Bitmap, String> {
        let mut bitmap_info = bitmap_info(self.width_px, self.height_px);
        let mut bgra = vec![0_u8; (self.width_px * self.height_px * 4) as usize];
        let result = unsafe {
            GetDIBits(
                self.memory_dc,
                self.bitmap,
                0,
                self.height_px,
                bgra.as_mut_ptr().cast(),
                &mut bitmap_info,
                DIB_RGB_COLORS,
            )
        };

        if result == 0 {
            return Err("读取 DIB 位图失败".to_string());
        }

        let mut rgba = Vec::with_capacity(bgra.len());
        for pixel in bgra.chunks_exact(4) {
            rgba.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 255]);
        }

        Ok(Bitmap {
            width_px: self.width_px,
            height_px: self.height_px,
            dpi_x: self.dpi,
            dpi_y: self.dpi,
            rgba_bytes: rgba,
        })
    }
}

fn draw_modules(canvas: &GdiCanvas, rect: RECT, modules: &[u8]) -> Result<(), String> {
    if modules.is_empty() {
        return Err("条形码编码结果为空".to_string());
    }
    let width = (rect.right - rect.left).max(1);
    let height = (rect.bottom - rect.top).max(1);
    let module_count = modules.len() as i32;

    for (index, module) in modules.iter().enumerate() {
        if *module != 1 {
            continue;
        }
        let left = rect.left + ((index as i32 * width) / module_count);
        let right = rect.left + (((index as i32 + 1) * width) / module_count).max(1);
        canvas.fill_rect(
            RECT {
                left,
                top: rect.top,
                right: right.max(left + 1),
                bottom: rect.top + height,
            },
            rgb(0, 0, 0),
        )?;
    }

    Ok(())
}

impl Drop for GdiCanvas {
    fn drop(&mut self) {
        unsafe {
            if !self.memory_dc.is_null() && !self.old_bitmap.is_null() {
                SelectObject(self.memory_dc, self.old_bitmap);
            }
            if !self.bitmap.is_null() {
                DeleteObject(self.bitmap);
            }
            if !self.memory_dc.is_null() {
                DeleteDC(self.memory_dc);
            }
            if !self.screen_dc.is_null() {
                ReleaseDC(HWND::default(), self.screen_dc);
            }
        }
    }
}

fn bitmap_info(width_px: u32, height_px: u32) -> BITMAPINFO {
    BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width_px as i32,
            biHeight: -(height_px as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: width_px * height_px * 4,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [Default::default()],
    }
}

fn create_font(
    font_family: Option<&str>,
    font_size_pt: f64,
    dpi: u32,
    bold: bool,
    italic: bool,
) -> Result<*mut c_void, String> {
    let height = -(font_size_pt / 72.0 * f64::from(dpi)).round() as i32;
    let face_name = to_wide(safe_font_family(font_family));
    let font = unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            if bold { FW_BOLD } else { FW_NORMAL } as i32,
            u32::from(italic),
            0,
            0,
            DEFAULT_CHARSET.into(),
            OUT_DEFAULT_PRECIS.into(),
            CLIP_DEFAULT_PRECIS.into(),
            CLEARTYPE_QUALITY.into(),
            DEFAULT_PITCH as u32,
            face_name.as_ptr(),
        )
    };
    if font.is_null() {
        return Err("创建字体失败".to_string());
    }
    Ok(font)
}

fn safe_font_family(font_family: Option<&str>) -> &str {
    let Some(font_family) = font_family.map(str::trim).filter(|value| !value.is_empty()) else {
        return "Microsoft YaHei";
    };
    if font_family
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '-' | '_' | ','))
    {
        font_family
    } else {
        "Microsoft YaHei"
    }
}

fn draw_text_flags(align: Option<&str>, ellipsis: bool, multiline: bool) -> u32 {
    let mut flags = if multiline {
        DT_WORDBREAK
    } else {
        DT_SINGLELINE | DT_VCENTER
    };
    flags |= match align {
        Some("center") => DT_CENTER,
        Some("right") => DT_RIGHT,
        _ => DT_LEFT,
    };
    if ellipsis && !multiline {
        flags |= DT_END_ELLIPSIS;
    }
    flags
}

fn inset_rect(rect: RECT, value: i32) -> RECT {
    RECT {
        left: rect.left + value,
        top: rect.top + value,
        right: rect.right - value,
        bottom: rect.bottom - value,
    }
}

fn code_background(style: Option<&CodeStyle>) -> u32 {
    style
        .and_then(|style| style.background.as_deref())
        .and_then(parse_color)
        .unwrap_or_else(|| rgb(255, 255, 255))
}

fn content_rect_after_border(rect: RECT, style: Option<&CodeStyle>) -> RECT {
    let inset = style
        .and_then(|style| style.border.as_ref())
        .map(|border| border.width_px as i32)
        .unwrap_or(0)
        .max(0);
    if inset == 0 {
        return rect;
    }
    inset_rect(rect, inset)
}

fn rich_text_to_plain_text(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut output = String::new();
    let mut index = 0_usize;

    while index < chars.len() {
        if chars[index] == '\\' {
            if let Some(next) = chars.get(index + 1) {
                output.push(*next);
                index += 2;
            } else {
                output.push('\\');
                index += 1;
            }
            continue;
        }

        let markers = ["++", "~~", "^", "~"];
        if let Some((marker, end)) = markers.iter().find_map(|marker| {
            starts_with_marker(&chars, index, marker)
                .then(|| find_closing_marker(&chars, index + marker.chars().count(), marker))
                .flatten()
                .map(|end| (*marker, end))
        }) {
            let marker_len = marker.chars().count();
            output.extend(chars[index + marker_len..end].iter());
            index = end + marker_len;
            continue;
        }

        output.push(chars[index]);
        index += 1;
    }

    output
}

fn starts_with_marker(chars: &[char], index: usize, marker: &str) -> bool {
    let marker_chars: Vec<char> = marker.chars().collect();
    chars
        .get(index..index + marker_chars.len())
        .is_some_and(|slice| slice == marker_chars.as_slice())
}

fn find_closing_marker(chars: &[char], start: usize, marker: &str) -> Option<usize> {
    let mut index = start;
    while index < chars.len() {
        if chars[index] == '\\' {
            index += 2;
            continue;
        }
        if starts_with_marker(chars, index, marker) {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn parse_color(value: &str) -> Option<u32> {
    let value = value.trim();
    let hex = value.strip_prefix('#')?;
    let (red, green, blue) = match hex.len() {
        3 => {
            let red = u8::from_str_radix(&hex[0..1].repeat(2), 16).ok()?;
            let green = u8::from_str_radix(&hex[1..2].repeat(2), 16).ok()?;
            let blue = u8::from_str_radix(&hex[2..3].repeat(2), 16).ok()?;
            (red, green, blue)
        }
        6 => {
            let red = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let green = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let blue = u8::from_str_radix(&hex[4..6], 16).ok()?;
            (red, green, blue)
        }
        _ => return None,
    };
    Some(rgb(red, green, blue))
}

fn rgb(red: u8, green: u8, blue: u8) -> u32 {
    u32::from(red) | (u32::from(green) << 8) | (u32::from(blue) << 16)
}

fn to_wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

use std::{
    sync::mpsc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use webview2_com::{
    CoTaskMemPWSTR, ExecuteScriptCompletedHandler,
    Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Environment6, ICoreWebView2PrintSettings2, ICoreWebView2_16,
        COREWEBVIEW2_PRINT_MEDIA_SIZE_CUSTOM, COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT,
        COREWEBVIEW2_PRINT_STATUS, COREWEBVIEW2_PRINT_STATUS_OTHER_ERROR,
        COREWEBVIEW2_PRINT_STATUS_PRINTER_UNAVAILABLE, COREWEBVIEW2_PRINT_STATUS_SUCCEEDED,
    },
    PrintCompletedHandler,
};
use windows::Win32::Foundation::RECT as WinRect;
use windows_core::Interface;

use super::{
    backend::{PrintBitmapBatchJob, PrintJobResult, PrintJobStatus},
    paper::PaperSize,
};
use crate::render::bitmap_ops::bitmap_to_png_data_url;

const PRINT_TIMEOUT: Duration = Duration::from_secs(60);
const CHROMIUM_PRINT_WINDOW_LABEL: &str = "label-print-hidden-chromium-printer";

pub fn print_bitmap_batch(
    app_handle: &tauri::AppHandle,
    job: PrintBitmapBatchJob,
) -> Result<PrintJobResult, String> {
    if job.pages.is_empty() {
        return Err("Chromium 打印至少需要一张标签位图".to_string());
    }
    let copies = job.copies.max(1);
    tracing::info!(
        "准备 Chromium 位图打印：任务 {}，共 {} 条数据，每条 {} 份",
        job.job_id,
        job.pages.len(),
        copies
    );

    for page in &job.pages {
        let ready_token = ready_token(&job.job_id, page.item_index);
        let html = chromium_bitmap_html(&page.bitmap, &page.paper_size, &ready_token)?;
        for copy_index in 0..copies {
            tracing::info!(
                "提交 Chromium 位图打印页：任务 {}，数据序号 {}，副本 {}",
                job.job_id,
                page.item_index + 1,
                copy_index + 1
            );
            print_html_page(
                app_handle,
                html.clone(),
                &job.printer_name,
                &page.paper_size,
                &format!(
                    "{}-{}-{}",
                    job.document_name,
                    page.item_index + 1,
                    copy_index + 1
                ),
                &ready_token,
            )?;
        }
    }

    Ok(PrintJobResult {
        job_id: job.job_id,
        status: PrintJobStatus::Completed,
    })
}

fn chromium_bitmap_html(
    bitmap: &crate::render::bitmap_ops::Bitmap,
    paper_size: &PaperSize,
    ready_token: &str,
) -> Result<String, String> {
    let data_url = bitmap_to_png_data_url(bitmap)?;
    let ready_token_json =
        serde_json::to_string(ready_token).map_err(|error| format!("生成打印令牌失败：{error}"))?;
    let width_mm = paper_size.width_mm;
    let height_mm = paper_size.height_mm;
    Ok(format!(
        r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<style>
@page {{ size: {width_mm:.3}mm {height_mm:.3}mm; margin: 0; }}
* {{ box-sizing: border-box; }}
html, body {{
  width: {width_mm:.3}mm;
  height: {height_mm:.3}mm;
  margin: 0;
  padding: 0;
  background: #fff;
  overflow: hidden;
}}
img {{
  display: block;
  width: {width_mm:.3}mm;
  height: {height_mm:.3}mm;
  object-fit: fill;
}}
</style>
</head>
<body>
<img alt="label" src="{data_url}">
<script>
window.__LABEL_PRINT_TOKEN__ = {ready_token_json};
window.__LABEL_READY__ = false;
const image = document.querySelector('img');
const markReady = () => {{
  window.__LABEL_READY__ = true;
}};
if (image.complete) {{
  markReady();
}} else {{
  image.addEventListener('load', markReady, {{ once: true }});
  image.addEventListener('error', markReady, {{ once: true }});
}}
</script>
</body>
</html>"#
    ))
}

fn print_html_page(
    app_handle: &tauri::AppHandle,
    html: String,
    printer_name: &str,
    paper_size: &PaperSize,
    document_name: &str,
    ready_token: &str,
) -> Result<(), String> {
    let width_px = mm_to_css_px(paper_size.width_mm);
    let height_px = mm_to_css_px(paper_size.height_mm);
    navigate_print_window(app_handle, html, width_px, height_px)?;
    wait_for_label_ready(app_handle, ready_token, PRINT_TIMEOUT)?;
    print_ready_window(app_handle, printer_name, paper_size, document_name)
}

fn navigate_print_window(
    app_handle: &tauri::AppHandle,
    html: String,
    width_px: u32,
    height_px: u32,
) -> Result<(), String> {
    let (tx, rx) = mpsc::channel();
    let handle = app_handle.clone();
    app_handle
        .run_on_main_thread(move || {
            navigate_print_window_on_main_thread(&handle, html, width_px, height_px, tx);
        })
        .map_err(|error| format!("调度 Chromium 打印页面失败：{error}"))?;

    rx.recv_timeout(PRINT_TIMEOUT)
        .map_err(|error| format!("CHROMIUM_PRINT_FAILED: 等待打印页面导航失败：{error}"))?
}

fn navigate_print_window_on_main_thread(
    app_handle: &tauri::AppHandle,
    html: String,
    width_px: u32,
    height_px: u32,
    tx: mpsc::Sender<Result<(), String>>,
) {
    let window = if let Some(window) = app_handle.get_webview_window(CHROMIUM_PRINT_WINDOW_LABEL) {
        if let Err(error) = window.hide() {
            tracing::warn!("隐藏复用的 Chromium 打印窗口失败：{error}");
        }
        window
    } else {
        let Ok(blank_url) = "about:blank".parse() else {
            let _ = tx.send(Err("创建 Chromium 打印空白地址失败".to_string()));
            return;
        };

        match WebviewWindowBuilder::new(
            app_handle,
            CHROMIUM_PRINT_WINDOW_LABEL,
            WebviewUrl::External(blank_url),
        )
        .title("LePrint Chromium Printer")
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
                let _ = tx.send(Err(format!("创建隐藏 Chromium 打印窗口失败：{error}")));
                return;
            }
        }
    };

    if let Err(error) = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
        width: width_px,
        height: height_px,
    })) {
        let _ = tx.send(Err(format!("设置 Chromium 打印视口失败：{error}")));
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
                    .map_err(|error| format!("设置 Chromium 打印控制器尺寸失败：{error}"))?;
                controller
                    .SetIsVisible(true)
                    .map_err(|error| format!("显示 Chromium 打印控制器失败：{error}"))?;
                let webview = controller
                    .CoreWebView2()
                    .map_err(|error| format!("获取 Chromium 打印 WebView2 失败：{error}"))?;
                let html_wide = CoTaskMemPWSTR::from(html.as_str());
                webview
                    .NavigateToString(*html_wide.as_ref().as_pcwstr())
                    .map_err(|error| format!("注入 Chromium 打印 HTML 失败：{error}"))?;
            }
            Ok(())
        })();
        let _ = tx_for_handle.send(result);
    }) {
        let _ = tx.send(Err(format!("访问 Chromium 打印 WebView2 失败：{error}")));
    }
}

fn wait_for_label_ready(
    app_handle: &tauri::AppHandle,
    ready_token: &str,
    timeout: Duration,
) -> Result<(), String> {
    let deadline = std::time::Instant::now() + timeout;

    loop {
        if std::time::Instant::now() > deadline {
            return Err("CHROMIUM_PRINT_TIMEOUT: 等待打印图片加载超时".to_string());
        }

        if evaluate_label_ready(app_handle, ready_token)? {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn evaluate_label_ready(app_handle: &tauri::AppHandle, ready_token: &str) -> Result<bool, String> {
    let (tx, rx) = mpsc::channel();
    let handle = app_handle.clone();
    let ready_token = ready_token.to_string();
    app_handle
        .run_on_main_thread(move || {
            evaluate_label_ready_on_main_thread(&handle, &ready_token, tx);
        })
        .map_err(|error| format!("调度 Chromium 打印 ready 检测失败：{error}"))?;

    rx.recv_timeout(Duration::from_secs(1))
        .map_err(|error| format!("接收 Chromium 打印 ready 检测结果失败：{error}"))?
}

fn evaluate_label_ready_on_main_thread(
    app_handle: &tauri::AppHandle,
    ready_token: &str,
    tx: mpsc::Sender<Result<bool, String>>,
) {
    let Some(window) = app_handle.get_webview_window(CHROMIUM_PRINT_WINDOW_LABEL) else {
        let _ = tx.send(Err("隐藏 Chromium 打印窗口不存在".to_string()));
        return;
    };

    let tx_for_handle = tx.clone();
    let ready_token = ready_token.to_string();
    if let Err(error) = window.with_webview(move |platform_webview| {
        let tx_for_callback = tx_for_handle.clone();
        let result = (|| {
            let controller = platform_webview.controller();
            unsafe {
                let webview = controller
                    .CoreWebView2()
                    .map_err(|error| format!("获取 Chromium 打印 WebView2 失败：{error}"))?;
                let ready_token_json = serde_json::to_string(&ready_token)
                    .map_err(|error| format!("生成打印 ready 检测脚本失败：{error}"))?;
                let script = CoTaskMemPWSTR::from(
                    format!(
                        "Boolean(window.__LABEL_READY__) && window.__LABEL_PRINT_TOKEN__ === {ready_token_json}"
                    )
                    .as_str(),
                );
                let handler =
                    ExecuteScriptCompletedHandler::create(Box::new(move |error_code, result| {
                        let ready = error_code.is_ok() && result.trim_matches('"') == "true";
                        let _ = tx_for_callback.send(Ok(ready));
                        Ok(())
                    }));
                webview
                    .ExecuteScript(*script.as_ref().as_pcwstr(), &handler)
                    .map_err(|error| format!("执行 Chromium 打印 ready 检测失败：{error}"))?;
            }
            Ok::<(), String>(())
        })();
        if let Err(error) = result {
            let _ = tx_for_handle.send(Err(error));
        }
    }) {
        let _ = tx.send(Err(format!("访问 Chromium 打印 WebView2 失败：{error}")));
    }
}

fn print_ready_window(
    app_handle: &tauri::AppHandle,
    printer_name: &str,
    paper_size: &PaperSize,
    document_name: &str,
) -> Result<(), String> {
    let (tx, rx) = mpsc::channel();
    let handle = app_handle.clone();
    let printer_name = printer_name.to_string();
    let paper_size = paper_size.clone();
    let document_name = document_name.to_string();
    app_handle
        .run_on_main_thread(move || {
            print_ready_window_on_main_thread(
                &handle,
                &printer_name,
                &paper_size,
                &document_name,
                tx,
            );
        })
        .map_err(|error| format!("调度 Chromium 打印失败：{error}"))?;

    rx.recv_timeout(PRINT_TIMEOUT)
        .map_err(|error| format!("CHROMIUM_PRINT_FAILED: 等待 Chromium 打印完成失败：{error}"))?
}

fn print_ready_window_on_main_thread(
    app_handle: &tauri::AppHandle,
    printer_name: &str,
    paper_size: &PaperSize,
    document_name: &str,
    tx: mpsc::Sender<Result<(), String>>,
) {
    let Some(window) = app_handle.get_webview_window(CHROMIUM_PRINT_WINDOW_LABEL) else {
        let _ = tx.send(Err("隐藏 Chromium 打印窗口不存在".to_string()));
        return;
    };

    let printer_name = printer_name.to_string();
    let paper_size = paper_size.clone();
    let document_name = document_name.to_string();
    let tx_for_handle = tx.clone();
    if let Err(error) = window.with_webview(move |platform_webview| {
        let tx_for_callback = tx_for_handle.clone();
        let result = (|| {
            let controller = platform_webview.controller();
            unsafe {
                let webview = controller
                    .CoreWebView2()
                    .map_err(|error| format!("获取 Chromium 打印 WebView2 失败：{error}"))?;
                let webview16: ICoreWebView2_16 = webview.cast().map_err(|error| {
                    format!("当前 WebView2 Runtime 不支持 Chromium 打印 API：{error}")
                })?;
                let environment: ICoreWebView2Environment6 = webview16
                    .Environment()
                    .and_then(|environment| environment.cast())
                    .map_err(|error| format!("创建 Chromium 打印设置失败：{error}"))?;
                let settings = environment
                    .CreatePrintSettings()
                    .map_err(|error| format!("创建 Chromium 打印设置失败：{error}"))?;
                let settings2: ICoreWebView2PrintSettings2 = settings
                    .cast()
                    .map_err(|error| format!("当前 WebView2 Runtime 不支持打印机设置：{error}"))?;
                settings
                    .SetOrientation(COREWEBVIEW2_PRINT_ORIENTATION_PORTRAIT)
                    .map_err(|error| format!("设置 Chromium 打印方向失败：{error}"))?;
                settings
                    .SetScaleFactor(1.0)
                    .map_err(|error| format!("设置 Chromium 打印缩放失败：{error}"))?;
                settings
                    .SetMarginTop(0.0)
                    .and_then(|_| settings.SetMarginBottom(0.0))
                    .and_then(|_| settings.SetMarginLeft(0.0))
                    .and_then(|_| settings.SetMarginRight(0.0))
                    .map_err(|error| format!("设置 Chromium 打印边距失败：{error}"))?;
                settings
                    .SetShouldPrintBackgrounds(true)
                    .map_err(|error| format!("设置 Chromium 打印背景失败：{error}"))?;
                settings
                    .SetPageWidth(mm_to_inch(paper_size.width_mm))
                    .and_then(|_| settings.SetPageHeight(mm_to_inch(paper_size.height_mm)))
                    .map_err(|error| format!("设置 Chromium 打印纸张尺寸失败：{error}"))?;
                settings2
                    .SetMediaSize(COREWEBVIEW2_PRINT_MEDIA_SIZE_CUSTOM)
                    .map_err(|error| format!("设置 Chromium 自定义纸张失败：{error}"))?;
                settings2
                    .SetPagesPerSide(1)
                    .map_err(|error| format!("设置 Chromium 单页打印失败：{error}"))?;
                settings2
                    .SetCopies(1)
                    .map_err(|error| format!("设置 Chromium 打印份数失败：{error}"))?;
                let page_ranges = CoTaskMemPWSTR::from("1");
                settings2
                    .SetPageRanges(*page_ranges.as_ref().as_pcwstr())
                    .map_err(|error| format!("设置 Chromium 打印页码失败：{error}"))?;
                let printer_name_wide = CoTaskMemPWSTR::from(printer_name.as_str());
                settings2
                    .SetPrinterName(*printer_name_wide.as_ref().as_pcwstr())
                    .map_err(|error| format!("设置 Chromium 打印机失败：{error}"))?;

                let handler = PrintCompletedHandler::create(Box::new(move |error_code, status| {
                    let result = match error_code {
                        Ok(()) => chromium_print_status_result(status, &document_name),
                        Err(error) => Err(format!("Chromium 打印调用失败：{error}")),
                    };
                    let _ = tx_for_callback.send(result);
                    Ok(())
                }));
                webview16
                    .Print(&settings, &handler)
                    .map_err(|error| format!("调用 Chromium 打印失败：{error}"))?;
            }
            Ok::<(), String>(())
        })();
        if let Err(error) = result {
            let _ = tx_for_handle.send(Err(error));
        }
    }) {
        let _ = tx.send(Err(format!("访问 Chromium 打印 WebView2 失败：{error}")));
    }
}

fn chromium_print_status_result(
    status: COREWEBVIEW2_PRINT_STATUS,
    document_name: &str,
) -> Result<(), String> {
    if status == COREWEBVIEW2_PRINT_STATUS_SUCCEEDED {
        tracing::info!("Chromium 打印完成：{document_name}");
        return Ok(());
    }

    if status == COREWEBVIEW2_PRINT_STATUS_PRINTER_UNAVAILABLE {
        return Err("Chromium 打印失败：打印机不可用".to_string());
    }
    if status == COREWEBVIEW2_PRINT_STATUS_OTHER_ERROR {
        return Err("Chromium 打印失败：WebView2 返回未知打印错误".to_string());
    }
    Err(format!("Chromium 打印失败：未知状态 {}", status.0))
}

fn mm_to_inch(mm: f64) -> f64 {
    mm / 25.4
}

fn mm_to_css_px(mm: f64) -> u32 {
    (mm / 25.4 * 96.0).round().max(1.0) as u32
}

fn ready_token(job_id: &str, item_index: usize) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{job_id}-{item_index}-{nanos}")
}

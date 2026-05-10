mod api;
mod app_state;
mod config;
mod error;
mod logging;
mod portable;
mod print;
mod render;
mod security;
mod storage;
mod template;
mod tray;
mod webview2_runtime;

use tracing::info;

pub fn run() {
    logging::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            info!("检测到重复启动请求，已交由现有实例处理。");
            tray::show_main_window(app);
        }))
        .setup(|app| {
            // 本阶段先启动最小本地 API；后续会在这里接入托盘、配置和 WebView2 检测。
            api::service::spawn_local_api();
            tray::create_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // 本地打印服务需要常驻以便第三方系统调用 API，点击关闭时默认隐藏到托盘。
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("启动标签打印服务失败");
}

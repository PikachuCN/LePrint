#![recursion_limit = "512"]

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
mod url_scheme;
mod webview2_runtime;

use tracing::info;

pub fn run() {
    let started_at = chrono::Utc::now().to_rfc3339();
    let paths = portable::ensure_portable_paths().expect("创建便携模式目录失败");
    let _log_guard = logging::init(&paths.logs_dir);
    info!(app_data_dir = %paths.app_data_dir.display(), "便携模式目录已准备完成。");
    let app_config = config::load_or_create(&paths.config_path).expect("读取或创建配置文件失败");
    let database = storage::db::Database::new(paths.database_path.clone());
    database.initialize().expect("初始化 SQLite 数据库失败");
    let events = api::websocket::channel();
    let job_queue = api::job_queue::JobQueue::default();
    let render_limiter = api::render_limiter::RenderLimiter::default();
    if let Err(error) = webview2_runtime::ensure_webview2_runtime() {
        tracing::error!(%error, "WebView2 Runtime 检测失败。");
        panic!("{error}");
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            info!("检测到重复启动请求，已交由现有实例处理。");
            tray::show_main_window(app);
        }))
        .setup(move |app| {
            // 本阶段先启动最小本地 API；后续会在这里接入托盘、配置和 WebView2 检测。
            api::service::spawn_local_api(api::routes::ApiState {
                app_handle: app.handle().clone(),
                security: app_config.security.clone(),
                ai: app_config.ai.clone(),
                config_path: paths.config_path.clone(),
                database: database.clone(),
                events: events.clone(),
                temp_dir: paths.temp_dir.clone(),
                job_queue: job_queue.clone(),
                render_limiter: render_limiter.clone(),
                started_at: started_at.clone(),
            });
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
        .expect("启动 LePrint 失败");
}

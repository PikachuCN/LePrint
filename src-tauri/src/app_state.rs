// 阶段性应用状态会在配置、存储和打印队列接入后挂到 Tauri/Axum 共享状态中。
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct AppState {
    pub app_name: &'static str,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            app_name: "label-print-server",
        }
    }
}

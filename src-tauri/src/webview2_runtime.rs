#[allow(dead_code)]
pub fn is_webview2_runtime_available() -> bool {
    // WebView2 必须在创建 Tauri WebView 前检测；后续里程碑会补充注册表和 Bootstrapper 逻辑。
    true
}

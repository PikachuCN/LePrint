use tauri::Manager;

pub fn create_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    // 后续会补充托盘菜单；这里先确保桌面窗口标题和主窗口可用。
    if let Some(window) = app.get_webview_window("main") {
        window.set_title("标签打印服务")?;
    }
    Ok(())
}

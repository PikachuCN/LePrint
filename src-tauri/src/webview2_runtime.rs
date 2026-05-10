#[cfg(target_os = "windows")]
use std::{path::Path, process::Command};

#[cfg(target_os = "windows")]
use winreg::{enums::*, RegKey};

#[cfg(target_os = "windows")]
const WEBVIEW2_CLIENT_GUID: &str =
    r"Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

#[cfg(target_os = "windows")]
const WEBVIEW2_BOOTSTRAPPER_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

pub fn ensure_webview2_runtime() -> Result<(), String> {
    if is_webview2_runtime_available() {
        return Ok(());
    }

    bootstrap_webview2_runtime()
}

#[cfg(target_os = "windows")]
pub fn is_webview2_runtime_available() -> bool {
    registry_runtime_version().is_some() || common_runtime_path_exists()
}

#[cfg(not(target_os = "windows"))]
pub fn is_webview2_runtime_available() -> bool {
    true
}

#[cfg(target_os = "windows")]
fn registry_runtime_version() -> Option<String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Some(version) = read_runtime_version(&hkcu, WEBVIEW2_CLIENT_GUID, 0) {
        return Some(version);
    }

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    read_runtime_version(&hklm, WEBVIEW2_CLIENT_GUID, KEY_WOW64_32KEY)
        .or_else(|| read_runtime_version(&hklm, WEBVIEW2_CLIENT_GUID, KEY_WOW64_64KEY))
}

#[cfg(target_os = "windows")]
fn read_runtime_version(root: &RegKey, subkey: &str, sam: u32) -> Option<String> {
    let key = root.open_subkey_with_flags(subkey, KEY_READ | sam).ok()?;
    let version: String = key.get_value("pv").ok()?;
    let version = version.trim().to_string();
    if version.is_empty() || version == "0.0.0.0" {
        return None;
    }

    Some(version)
}

#[cfg(target_os = "windows")]
fn common_runtime_path_exists() -> bool {
    [
        r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application",
        r"C:\Program Files\Microsoft\EdgeWebView\Application",
    ]
    .iter()
    .any(|path| Path::new(path).exists())
}

#[cfg(target_os = "windows")]
fn bootstrap_webview2_runtime() -> Result<(), String> {
    // 这里必须早于 Tauri 创建 WebView 窗口，否则缺失 Runtime 时用户只能看到启动失败。
    let status = Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", WEBVIEW2_BOOTSTRAPPER_URL])
        .status()
        .map_err(|error| format!("打开 WebView2 Evergreen Bootstrapper 下载页失败：{error}"))?;

    if status.success() {
        Err(format!(
            "未检测到 WebView2 Runtime。已打开微软 Evergreen Bootstrapper 下载页，请安装后重新启动本程序：{WEBVIEW2_BOOTSTRAPPER_URL}"
        ))
    } else {
        Err(format!(
            "未检测到 WebView2 Runtime，且自动打开安装引导失败，退出码：{status}"
        ))
    }
}

#[cfg(not(target_os = "windows"))]
fn bootstrap_webview2_runtime() -> Result<(), String> {
    Ok(())
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn empty_runtime_version_is_ignored() {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let missing = read_runtime_version(&hkcu, r"Software\LabelPrintServer\MissingWebView2", 0);

        assert!(missing.is_none());
    }
}

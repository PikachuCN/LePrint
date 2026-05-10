use serde::Serialize;

const SCHEME: &str = "labelprint";
const DEEP_LINK: &str = "labelprint://open";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UrlSchemeStatus {
    pub scheme: String,
    pub deep_link: String,
    pub registered: bool,
    pub command_matches_current_executable: bool,
    pub command: Option<String>,
    pub expected_command: Option<String>,
    pub executable_path: Option<String>,
    pub supported: bool,
}

pub fn status() -> Result<UrlSchemeStatus, String> {
    platform::status()
}

pub fn register() -> Result<UrlSchemeStatus, String> {
    platform::register()
}

pub fn unregister() -> Result<UrlSchemeStatus, String> {
    platform::unregister()
}

#[cfg(windows)]
mod platform {
    use std::io::ErrorKind;

    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    use super::{UrlSchemeStatus, DEEP_LINK, SCHEME};

    const REGISTRY_PATH: &str = r"Software\Classes\labelprint";
    const COMMAND_PATH: &str = r"Software\Classes\labelprint\shell\open\command";

    pub fn status() -> Result<UrlSchemeStatus, String> {
        let (executable_path, expected_command) = expected_command()?;
        let (has_protocol_flag, command) = read_registry_status()?;
        let command_matches_current_executable = command
            .as_deref()
            .map(|value| value.eq_ignore_ascii_case(&expected_command))
            .unwrap_or(false);

        Ok(UrlSchemeStatus {
            scheme: SCHEME.to_string(),
            deep_link: DEEP_LINK.to_string(),
            registered: has_protocol_flag && command.is_some(),
            command_matches_current_executable,
            command,
            expected_command: Some(expected_command),
            executable_path: Some(executable_path),
            supported: true,
        })
    }

    pub fn register() -> Result<UrlSchemeStatus, String> {
        let (_, expected_command) = expected_command()?;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (scheme_key, _) = hkcu
            .create_subkey(REGISTRY_PATH)
            .map_err(|error| format!("创建 URL Scheme 注册表项失败：{error}"))?;
        scheme_key
            .set_value("", &"URL:LabelPrintServer Protocol")
            .map_err(|error| format!("写入 URL Scheme 名称失败：{error}"))?;
        scheme_key
            .set_value("URL Protocol", &"")
            .map_err(|error| format!("写入 URL Protocol 标记失败：{error}"))?;

        let (command_key, _) = hkcu
            .create_subkey(COMMAND_PATH)
            .map_err(|error| format!("创建 URL Scheme 启动命令失败：{error}"))?;
        command_key
            .set_value("", &expected_command)
            .map_err(|error| format!("写入 URL Scheme 启动命令失败：{error}"))?;

        status()
    }

    pub fn unregister() -> Result<UrlSchemeStatus, String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        match hkcu.delete_subkey_all(REGISTRY_PATH) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(format!("删除 URL Scheme 注册表项失败：{error}")),
        }

        status()
    }

    fn read_registry_status() -> Result<(bool, Option<String>), String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let has_protocol_flag = match hkcu.open_subkey(REGISTRY_PATH) {
            Ok(key) => key.get_raw_value("URL Protocol").is_ok(),
            Err(error) if error.kind() == ErrorKind::NotFound => false,
            Err(error) => return Err(format!("读取 URL Scheme 注册表项失败：{error}")),
        };

        let command = match hkcu.open_subkey(COMMAND_PATH) {
            Ok(key) => match key.get_value::<String, _>("") {
                Ok(value) => Some(value),
                Err(error) if error.kind() == ErrorKind::NotFound => None,
                Err(error) => return Err(format!("读取 URL Scheme 启动命令失败：{error}")),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(format!("读取 URL Scheme 启动命令注册表项失败：{error}")),
        };

        Ok((has_protocol_flag, command))
    }

    fn expected_command() -> Result<(String, String), String> {
        let executable_path = std::env::current_exe()
            .map_err(|error| format!("读取当前可执行文件路径失败：{error}"))?
            .display()
            .to_string();
        let command = format!("\"{executable_path}\" \"%1\"");
        Ok((executable_path, command))
    }
}

#[cfg(not(windows))]
mod platform {
    use super::{UrlSchemeStatus, DEEP_LINK, SCHEME};

    pub fn status() -> Result<UrlSchemeStatus, String> {
        Ok(unsupported_status())
    }

    pub fn register() -> Result<UrlSchemeStatus, String> {
        Err("当前平台不支持注册 Windows URL Scheme".to_string())
    }

    pub fn unregister() -> Result<UrlSchemeStatus, String> {
        Err("当前平台不支持注销 Windows URL Scheme".to_string())
    }

    fn unsupported_status() -> UrlSchemeStatus {
        UrlSchemeStatus {
            scheme: SCHEME.to_string(),
            deep_link: DEEP_LINK.to_string(),
            registered: false,
            command_matches_current_executable: false,
            command: None,
            expected_command: None,
            executable_path: None,
            supported: false,
        }
    }
}

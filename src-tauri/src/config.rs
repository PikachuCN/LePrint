use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub http: HttpConfig,
    pub https: HttpsConfig,
    pub ws: ProtocolSwitch,
    pub wss: ProtocolSwitch,
    pub security: SecurityConfig,
    #[serde(default)]
    pub ai: AiConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpsConfig {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub cert_path: String,
    pub key_path: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolSwitch {
    pub enabled: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityConfig {
    pub token: String,
    pub allow_origins: Vec<String>,
    pub allow_lan: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiConfig {
    pub enabled: bool,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub timeout_secs: u64,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            base_url: "https://api.openai.com/v1".to_string(),
            model: "gpt-4.1-mini".to_string(),
            api_key: String::new(),
            timeout_secs: 30,
        }
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            http: HttpConfig {
                enabled: true,
                host: "127.0.0.1".to_string(),
                port: 17888,
            },
            https: HttpsConfig {
                enabled: false,
                host: "127.0.0.1".to_string(),
                port: 17889,
                cert_path: String::new(),
                key_path: String::new(),
            },
            ws: ProtocolSwitch { enabled: true },
            wss: ProtocolSwitch { enabled: false },
            security: SecurityConfig {
                token: String::new(),
                allow_origins: vec![
                    "http://localhost".to_string(),
                    "http://127.0.0.1".to_string(),
                ],
                allow_lan: false,
            },
            ai: AiConfig::default(),
        }
    }
}

pub fn load_or_create(path: &Path) -> io::Result<AppConfig> {
    if path.exists() {
        let content = fs::read_to_string(path)?;
        let config = serde_json::from_str(&content).map_err(io::Error::other)?;
        return Ok(config);
    }

    let config = AppConfig::default();
    save(path, &config)?;
    Ok(config)
}

pub fn save(path: &Path, config: &AppConfig) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let content = serde_json::to_string_pretty(config).map_err(io::Error::other)?;
    fs::write(path, content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_localhost_only() {
        let config = AppConfig::default();

        assert_eq!(config.http.host, "127.0.0.1");
        assert_eq!(config.http.port, 17888);
        assert!(!config.security.allow_lan);
        assert!(config.security.token.is_empty());
        assert!(!config.ai.enabled);
    }
}

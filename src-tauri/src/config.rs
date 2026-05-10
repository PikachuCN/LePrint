use serde::{Deserialize, Serialize};

// 配置读写会在便携存储里程碑接入，当前先固定默认端口和字段命名。
#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerConfig {
    pub http_host: String,
    pub http_port: u16,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            http_host: "127.0.0.1".to_string(),
            http_port: 17888,
        }
    }
}

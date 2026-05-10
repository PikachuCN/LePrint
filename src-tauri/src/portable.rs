use std::path::PathBuf;

#[allow(dead_code)]
pub fn app_data_dir() -> PathBuf {
    // 当前阶段仅提供路径约定；后续会在启动时创建目录并迁移配置。
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("LabelPrintServer")
}

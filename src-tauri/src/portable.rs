use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortablePaths {
    pub app_data_dir: PathBuf,
    pub logs_dir: PathBuf,
    pub config_path: PathBuf,
    pub data_dir: PathBuf,
    pub database_path: PathBuf,
    pub certs_dir: PathBuf,
    pub temp_dir: PathBuf,
}

pub fn app_data_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("LabelPrintServer")
}

pub fn temp_dir() -> PathBuf {
    std::env::temp_dir().join("LabelPrintServer")
}

pub fn portable_paths() -> PortablePaths {
    portable_paths_from(app_data_dir(), temp_dir())
}

pub fn ensure_portable_paths() -> io::Result<PortablePaths> {
    let paths = portable_paths();
    ensure_dir(&paths.app_data_dir)?;
    ensure_dir(&paths.logs_dir)?;
    ensure_dir(&paths.data_dir)?;
    ensure_dir(&paths.certs_dir)?;
    ensure_dir(&paths.temp_dir)?;
    Ok(paths)
}

fn portable_paths_from(app_data_dir: PathBuf, temp_dir: PathBuf) -> PortablePaths {
    let logs_dir = app_data_dir.join("logs");
    let config_path = app_data_dir.join("config.json");
    let data_dir = app_data_dir.join("data");
    let certs_dir = app_data_dir.join("certs");
    let database_path = data_dir.join("label_print.db");

    PortablePaths {
        app_data_dir,
        logs_dir,
        config_path,
        data_dir,
        database_path,
        certs_dir,
        temp_dir,
    }
}

fn ensure_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_paths_follow_required_layout() {
        let paths = portable_paths_from(
            PathBuf::from(r"C:\Users\tester\AppData\Roaming\LabelPrintServer"),
            PathBuf::from(r"C:\Temp\LabelPrintServer"),
        );

        assert_eq!(
            paths.logs_dir,
            PathBuf::from(r"C:\Users\tester\AppData\Roaming\LabelPrintServer\logs")
        );
        assert_eq!(
            paths.database_path,
            PathBuf::from(r"C:\Users\tester\AppData\Roaming\LabelPrintServer\data\label_print.db")
        );
        assert_eq!(
            paths.config_path,
            PathBuf::from(r"C:\Users\tester\AppData\Roaming\LabelPrintServer\config.json")
        );
        assert_eq!(paths.temp_dir, PathBuf::from(r"C:\Temp\LabelPrintServer"));
    }
}

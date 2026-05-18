use std::{
    fmt,
    path::{Path, PathBuf},
};

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::{
    print::backend::PrintJobStatus,
    template::{defaults, schema::LabelTemplate, validator},
};

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "001_initial",
        sql: include_str!("migrations/001_initial.sql"),
    },
    Migration {
        version: 2,
        name: "002_calibration_placement",
        sql: include_str!("migrations/002_calibration_placement.sql"),
    },
];

#[derive(Debug, Clone, Copy)]
struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

#[derive(Debug)]
pub enum DbError {
    Sqlite(rusqlite::Error),
    Serde(serde_json::Error),
    Validation(String),
}

impl fmt::Display for DbError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbError::Sqlite(error) => write!(formatter, "{error}"),
            DbError::Serde(error) => write!(formatter, "{error}"),
            DbError::Validation(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for DbError {}

impl From<rusqlite::Error> for DbError {
    fn from(value: rusqlite::Error) -> Self {
        DbError::Sqlite(value)
    }
}

impl From<serde_json::Error> for DbError {
    fn from(value: serde_json::Error) -> Self {
        DbError::Serde(value)
    }
}

#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf,
}

impl Database {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn initialize(&self) -> Result<(), DbError> {
        initialize(&self.path)
    }

    pub fn list_templates(&self) -> Result<Vec<LabelTemplate>, DbError> {
        let connection = open_configured(&self.path)?;
        list_templates(&connection)
    }

    pub fn get_template(&self, template_id: &str) -> Result<Option<LabelTemplate>, DbError> {
        let connection = open_configured(&self.path)?;
        get_template(&connection, template_id)
    }

    pub fn upsert_template(&self, template: &LabelTemplate) -> Result<(), DbError> {
        let connection = open_configured(&self.path)?;
        upsert_template(&connection, template)
    }

    pub fn delete_template(&self, template_id: &str) -> Result<bool, DbError> {
        let connection = open_configured(&self.path)?;
        delete_template(&connection, template_id)
    }

    pub fn insert_print_job(&self, job: &StoredPrintJob) -> Result<(), DbError> {
        let connection = open_configured(&self.path)?;
        insert_print_job(&connection, job)
    }

    pub fn insert_print_history(&self, job: &StoredPrintJob) -> Result<(), DbError> {
        let connection = open_configured(&self.path)?;
        insert_print_history(&connection, job)
    }

    pub fn get_print_job(&self, job_id: &str) -> Result<Option<StoredPrintJob>, DbError> {
        let connection = open_configured(&self.path)?;
        get_print_job(&connection, job_id)
    }

    pub fn get_print_job_by_history_id(
        &self,
        history_id: i64,
    ) -> Result<Option<StoredPrintJob>, DbError> {
        let connection = open_configured(&self.path)?;
        get_print_job_by_history_id(&connection, history_id)
    }

    pub fn list_print_history(
        &self,
        page: u32,
        page_size: u32,
    ) -> Result<Vec<PrintHistoryItem>, DbError> {
        let connection = open_configured(&self.path)?;
        list_print_history(&connection, page, page_size)
    }

    pub fn print_history_overview(
        &self,
        day_prefix: &str,
    ) -> Result<PrintHistoryOverview, DbError> {
        let connection = open_configured(&self.path)?;
        print_history_overview(&connection, day_prefix)
    }

    pub fn delete_print_history(&self, history_id: i64) -> Result<bool, DbError> {
        let connection = open_configured(&self.path)?;
        delete_print_history(&connection, history_id)
    }

    pub fn clear_print_history(&self) -> Result<usize, DbError> {
        let connection = open_configured(&self.path)?;
        clear_print_history(&connection)
    }

    pub fn get_printer_calibration(
        &self,
        printer_name: &str,
        paper_key: &str,
        dpi: u32,
    ) -> Result<Option<PrinterCalibration>, DbError> {
        let connection = open_configured(&self.path)?;
        get_printer_calibration(&connection, printer_name, paper_key, dpi)
    }

    pub fn upsert_printer_calibration(
        &self,
        calibration: &PrinterCalibration,
    ) -> Result<(), DbError> {
        let connection = open_configured(&self.path)?;
        upsert_printer_calibration(&connection, calibration)
    }
}

#[derive(Debug, Clone)]
pub struct StoredPrintJob {
    pub id: String,
    pub printer_name: String,
    pub status: PrintJobStatus,
    pub total_items: usize,
    pub rendered_items: usize,
    pub printed_items: usize,
    pub copies: u32,
    pub request_json: String,
    pub error_json: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintHistoryItem {
    pub id: i64,
    pub job_id: String,
    pub printer_name: String,
    pub template_id: Option<String>,
    pub status: PrintJobStatus,
    pub summary_json: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintHistoryOverview {
    pub today_total: u32,
    pub today_completed: u32,
    pub today_failed: u32,
    pub today_cancelled: u32,
    pub success_rate: f64,
    pub recent_failures: Vec<PrintHistoryItem>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterCalibration {
    pub printer_name: String,
    pub paper_key: String,
    pub dpi: u32,
    pub offset_x_mm: f64,
    pub offset_y_mm: f64,
    pub scale_x: f64,
    pub scale_y: f64,
    pub placement: String,
    pub rotation: u16,
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub updated_at: String,
}

impl PrinterCalibration {
    pub fn default_for(printer_name: String, paper_key: String, dpi: u32) -> Self {
        Self {
            printer_name,
            paper_key,
            dpi,
            offset_x_mm: 0.0,
            offset_y_mm: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            placement: "topLeft".to_string(),
            rotation: 0,
            mirror_x: false,
            mirror_y: false,
            updated_at: Utc::now().to_rfc3339(),
        }
    }
}

pub fn initialize(database_path: &Path) -> Result<(), DbError> {
    let connection = open_configured(database_path)?;
    ensure_default_templates(&connection)?;
    Ok(())
}

fn open_configured(database_path: &Path) -> Result<Connection, DbError> {
    let mut connection = Connection::open(database_path)?;
    configure_connection(&connection)?;
    apply_migrations(&mut connection)?;
    Ok(connection)
}

fn configure_connection(connection: &Connection) -> Result<(), DbError> {
    connection.pragma_update(None, "journal_mode", "WAL")?;
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.pragma_update(None, "busy_timeout", 5000)?;
    Ok(())
}

fn ensure_default_templates(connection: &Connection) -> Result<(), DbError> {
    let template = defaults::asset_50x30_template();
    if get_template(connection, &template.id)?.is_none() {
        upsert_template(connection, &template)?;
    }
    Ok(())
}

fn list_templates(connection: &Connection) -> Result<Vec<LabelTemplate>, DbError> {
    let mut statement = connection
        .prepare("SELECT content_json FROM templates ORDER BY updated_at DESC, created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut templates = Vec::new();

    for row in rows {
        let content = row?;
        templates.push(serde_json::from_str(&content)?);
    }

    Ok(templates)
}

fn get_template(
    connection: &Connection,
    template_id: &str,
) -> Result<Option<LabelTemplate>, DbError> {
    let content = connection
        .query_row(
            "SELECT content_json FROM templates WHERE id = ?1",
            params![template_id],
            |row| row.get::<_, String>(0),
        )
        .optional()?;

    content
        .map(|content| serde_json::from_str(&content).map_err(DbError::from))
        .transpose()
}

fn upsert_template(connection: &Connection, template: &LabelTemplate) -> Result<(), DbError> {
    validator::validate_template(template).map_err(DbError::Validation)?;
    let content = serde_json::to_string(template)?;
    let mode = serde_json::to_value(&template.mode)?
        .as_str()
        .unwrap_or("structured")
        .to_string();

    connection.execute(
        "INSERT INTO templates (id, name, mode, version, content_json, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
           name = excluded.name,
           mode = excluded.mode,
           version = excluded.version,
           content_json = excluded.content_json,
           updated_at = excluded.updated_at",
        params![
            template.id,
            template.name,
            mode,
            template.version,
            content,
            template.created_at,
            template.updated_at
        ],
    )?;

    Ok(())
}

fn delete_template(connection: &Connection, template_id: &str) -> Result<bool, DbError> {
    let affected =
        connection.execute("DELETE FROM templates WHERE id = ?1", params![template_id])?;
    Ok(affected > 0)
}

fn insert_print_job(connection: &Connection, job: &StoredPrintJob) -> Result<(), DbError> {
    let status = serde_json::to_value(&job.status)?
        .as_str()
        .unwrap_or("failed")
        .to_string();
    connection.execute(
        "INSERT INTO print_jobs (
            id, printer_name, status, total_items, rendered_items, printed_items, copies,
            request_json, error_json, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT(id) DO UPDATE SET
            status = excluded.status,
            rendered_items = excluded.rendered_items,
            printed_items = excluded.printed_items,
            error_json = excluded.error_json,
            updated_at = excluded.updated_at",
        params![
            job.id,
            job.printer_name,
            status,
            job.total_items as i64,
            job.rendered_items as i64,
            job.printed_items as i64,
            job.copies as i64,
            job.request_json,
            job.error_json,
            job.created_at,
            job.updated_at,
        ],
    )?;

    Ok(())
}

fn insert_print_history(connection: &Connection, job: &StoredPrintJob) -> Result<(), DbError> {
    let status = serde_json::to_value(&job.status)?
        .as_str()
        .unwrap_or("failed")
        .to_string();
    let summary = serde_json::json!({
        "totalItems": job.total_items,
        "renderedItems": job.rendered_items,
        "printedItems": job.printed_items,
        "copies": job.copies
    })
    .to_string();

    connection.execute(
        "INSERT INTO print_history (job_id, printer_name, template_id, status, summary_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            job.id,
            job.printer_name,
            extract_template_id(&job.request_json),
            status,
            summary,
            job.created_at,
        ],
    )?;

    Ok(())
}

fn get_print_job(connection: &Connection, job_id: &str) -> Result<Option<StoredPrintJob>, DbError> {
    connection
        .query_row(
            "SELECT id, printer_name, status, total_items, rendered_items, printed_items, copies,
                    request_json, error_json, created_at, updated_at
             FROM print_jobs WHERE id = ?1",
            params![job_id],
            |row| {
                let status: String = row.get(2)?;
                Ok(StoredPrintJob {
                    id: row.get(0)?,
                    printer_name: row.get(1)?,
                    status: parse_job_status(&status),
                    total_items: row.get::<_, i64>(3)? as usize,
                    rendered_items: row.get::<_, i64>(4)? as usize,
                    printed_items: row.get::<_, i64>(5)? as usize,
                    copies: row.get::<_, i64>(6)? as u32,
                    request_json: row.get(7)?,
                    error_json: row.get(8)?,
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            },
        )
        .optional()
        .map_err(DbError::from)
}

fn get_print_job_by_history_id(
    connection: &Connection,
    history_id: i64,
) -> Result<Option<StoredPrintJob>, DbError> {
    let job_id = connection
        .query_row(
            "SELECT job_id FROM print_history WHERE id = ?1",
            params![history_id],
            |row| row.get::<_, String>(0),
        )
        .optional()?;

    job_id
        .map(|job_id| get_print_job(connection, &job_id))
        .transpose()
        .map(Option::flatten)
}

fn list_print_history(
    connection: &Connection,
    page: u32,
    page_size: u32,
) -> Result<Vec<PrintHistoryItem>, DbError> {
    let page = page.max(1);
    let page_size = page_size.clamp(1, 100);
    let offset = (page - 1) * page_size;
    let mut statement = connection.prepare(
        "SELECT id, job_id, printer_name, template_id, status, summary_json, created_at
         FROM print_history ORDER BY id DESC LIMIT ?1 OFFSET ?2",
    )?;
    let rows = statement.query_map(params![page_size as i64, offset as i64], |row| {
        let status: String = row.get(4)?;
        Ok(PrintHistoryItem {
            id: row.get(0)?,
            job_id: row.get(1)?,
            printer_name: row.get(2)?,
            template_id: row.get(3)?,
            status: parse_job_status(&status),
            summary_json: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

fn print_history_overview(
    connection: &Connection,
    day_prefix: &str,
) -> Result<PrintHistoryOverview, DbError> {
    let mut overview = PrintHistoryOverview::default();
    let like_pattern = format!("{day_prefix}%");
    let mut statement = connection.prepare(
        "SELECT status, COUNT(*)
         FROM print_history
         WHERE created_at LIKE ?1
         GROUP BY status",
    )?;
    let rows = statement.query_map(params![like_pattern], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;

    for row in rows {
        let (status, count) = row?;
        let count = count.max(0) as u32;
        overview.today_total += count;
        match parse_job_status(&status) {
            PrintJobStatus::Completed => overview.today_completed += count,
            PrintJobStatus::Failed => overview.today_failed += count,
            PrintJobStatus::Cancelled => overview.today_cancelled += count,
            _ => {}
        }
    }

    if overview.today_total > 0 {
        overview.success_rate =
            f64::from(overview.today_completed) / f64::from(overview.today_total);
    }
    overview.recent_failures = recent_failed_history(connection, 5)?;
    Ok(overview)
}

fn recent_failed_history(
    connection: &Connection,
    limit: u32,
) -> Result<Vec<PrintHistoryItem>, DbError> {
    let mut statement = connection.prepare(
        "SELECT id, job_id, printer_name, template_id, status, summary_json, created_at
         FROM print_history
         WHERE status = 'failed'
         ORDER BY id DESC
         LIMIT ?1",
    )?;
    let rows = statement.query_map(params![limit as i64], |row| {
        let status: String = row.get(4)?;
        Ok(PrintHistoryItem {
            id: row.get(0)?,
            job_id: row.get(1)?,
            printer_name: row.get(2)?,
            template_id: row.get(3)?,
            status: parse_job_status(&status),
            summary_json: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?;

    let mut items = Vec::new();
    for row in rows {
        items.push(row?);
    }
    Ok(items)
}

fn delete_print_history(connection: &Connection, history_id: i64) -> Result<bool, DbError> {
    let affected = connection.execute(
        "DELETE FROM print_history WHERE id = ?1",
        params![history_id],
    )?;
    Ok(affected > 0)
}

fn clear_print_history(connection: &Connection) -> Result<usize, DbError> {
    let affected = connection.execute("DELETE FROM print_history", [])?;
    Ok(affected)
}

fn get_printer_calibration(
    connection: &Connection,
    printer_name: &str,
    paper_key: &str,
    dpi: u32,
) -> Result<Option<PrinterCalibration>, DbError> {
    connection
        .query_row(
            "SELECT printer_name, paper_key, dpi, offset_x_mm, offset_y_mm, scale_x, scale_y,
                    placement, rotation, mirror_x, mirror_y, updated_at
             FROM printer_calibrations
             WHERE printer_name = ?1 AND paper_key = ?2 AND dpi = ?3",
            params![printer_name, paper_key, dpi as i64],
            |row| {
                Ok(PrinterCalibration {
                    printer_name: row.get(0)?,
                    paper_key: row.get(1)?,
                    dpi: row.get::<_, i64>(2)? as u32,
                    offset_x_mm: row.get(3)?,
                    offset_y_mm: row.get(4)?,
                    scale_x: row.get(5)?,
                    scale_y: row.get(6)?,
                    placement: row.get(7)?,
                    rotation: row.get::<_, i64>(8)? as u16,
                    mirror_x: row.get::<_, i64>(9)? != 0,
                    mirror_y: row.get::<_, i64>(10)? != 0,
                    updated_at: row.get(11)?,
                })
            },
        )
        .optional()
        .map_err(DbError::from)
}

fn upsert_printer_calibration(
    connection: &Connection,
    calibration: &PrinterCalibration,
) -> Result<(), DbError> {
    validate_calibration(calibration).map_err(DbError::Validation)?;
    connection.execute(
        "INSERT INTO printer_calibrations (
            printer_name, paper_key, dpi, offset_x_mm, offset_y_mm, scale_x, scale_y,
            placement, rotation, mirror_x, mirror_y, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT(printer_name, paper_key, dpi) DO UPDATE SET
            offset_x_mm = excluded.offset_x_mm,
            offset_y_mm = excluded.offset_y_mm,
            scale_x = excluded.scale_x,
            scale_y = excluded.scale_y,
            placement = excluded.placement,
            rotation = excluded.rotation,
            mirror_x = excluded.mirror_x,
            mirror_y = excluded.mirror_y,
            updated_at = excluded.updated_at",
        params![
            calibration.printer_name,
            calibration.paper_key,
            calibration.dpi as i64,
            calibration.offset_x_mm,
            calibration.offset_y_mm,
            calibration.scale_x,
            calibration.scale_y,
            calibration.placement,
            calibration.rotation as i64,
            i64::from(calibration.mirror_x),
            i64::from(calibration.mirror_y),
            calibration.updated_at,
        ],
    )?;

    Ok(())
}

fn validate_calibration(calibration: &PrinterCalibration) -> Result<(), String> {
    if calibration.printer_name.trim().is_empty() {
        return Err("打印机名称不能为空".to_string());
    }
    if calibration.paper_key.trim().is_empty() {
        return Err("纸张标识不能为空".to_string());
    }
    if !matches!(calibration.dpi, 203 | 300 | 600) {
        return Err("校准 DPI 仅支持 203、300、600".to_string());
    }
    if calibration.scale_x <= 0.0 || calibration.scale_y <= 0.0 {
        return Err("校准缩放比例必须大于 0".to_string());
    }
    if !matches!(
        calibration.placement.as_str(),
        "topLeft"
            | "topCenter"
            | "topRight"
            | "middleLeft"
            | "center"
            | "middleRight"
            | "bottomLeft"
            | "bottomCenter"
            | "bottomRight"
    ) {
        return Err("校准贴放位置无效".to_string());
    }
    if !matches!(calibration.rotation, 0 | 90 | 180 | 270) {
        return Err("校准旋转角度仅支持 0、90、180、270".to_string());
    }

    Ok(())
}

fn parse_job_status(status: &str) -> PrintJobStatus {
    match status {
        "queued" => PrintJobStatus::Queued,
        "rendering" => PrintJobStatus::Rendering,
        "spooling" => PrintJobStatus::Spooling,
        "printing" => PrintJobStatus::Printing,
        "completed" => PrintJobStatus::Completed,
        "cancelled" => PrintJobStatus::Cancelled,
        _ => PrintJobStatus::Failed,
    }
}

fn extract_template_id(request_json: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(request_json)
        .ok()
        .and_then(|value| {
            value
                .get("templateId")
                .and_then(|value| value.as_str())
                .map(ToString::to_string)
        })
}

fn apply_migrations(connection: &mut Connection) -> Result<(), DbError> {
    ensure_migration_table(connection)?;

    for migration in MIGRATIONS {
        if migration_already_applied(connection, migration.version)? {
            continue;
        }

        let transaction = connection.transaction()?;
        if migration.version == 2
            && column_exists(&transaction, "printer_calibrations", "placement")?
        {
            // 兼容开发期或早期构建中已经随 001 创建 placement 的数据库，避免重复 ADD COLUMN 阻断启动。
        } else {
            transaction.execute_batch(migration.sql)?;
        }
        transaction.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
            params![migration.version, migration.name, Utc::now().to_rfc3339()],
        )?;
        transaction.commit()?;
    }

    Ok(())
}

fn column_exists(
    connection: &Connection,
    table_name: &str,
    column_name: &str,
) -> Result<bool, DbError> {
    let mut statement = connection.prepare(&format!("PRAGMA table_info({table_name})"))?;
    let rows = statement.query_map([], |row| row.get::<_, String>(1))?;
    for row in rows {
        if row? == column_name {
            return Ok(true);
        }
    }
    Ok(false)
}

fn ensure_migration_table(connection: &Connection) -> Result<(), DbError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;
    Ok(())
}

fn migration_already_applied(connection: &Connection, version: i64) -> Result<bool, DbError> {
    let applied = connection
        .query_row(
            "SELECT 1 FROM schema_migrations WHERE version = ?1",
            params![version],
            |_| Ok(()),
        )
        .optional()?;

    Ok(applied.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_schema_in_memory() {
        let mut connection = Connection::open_in_memory().expect("打开内存数据库失败");
        configure_connection(&connection).expect("配置数据库失败");
        apply_migrations(&mut connection).expect("应用 migration 失败");
        ensure_default_templates(&connection).expect("写入默认模板失败");

        let count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'templates'",
                [],
                |row| row.get(0),
            )
            .expect("查询模板表失败");

        assert_eq!(count, 1);
    }

    #[test]
    fn migrations_are_idempotent() {
        let mut connection = Connection::open_in_memory().expect("打开内存数据库失败");
        configure_connection(&connection).expect("配置数据库失败");

        apply_migrations(&mut connection).expect("首次 migration 失败");
        apply_migrations(&mut connection).expect("重复 migration 失败");

        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("查询 migration 记录失败");

        assert_eq!(count, MIGRATIONS.len() as i64);
    }

    #[test]
    fn default_template_is_inserted() {
        let mut connection = Connection::open_in_memory().expect("打开内存数据库失败");
        configure_connection(&connection).expect("配置数据库失败");
        apply_migrations(&mut connection).expect("应用 migration 失败");
        ensure_default_templates(&connection).expect("写入默认模板失败");

        let template = get_template(&connection, "asset-50x30")
            .expect("读取模板失败")
            .expect("默认模板不存在");

        assert_eq!(template.name, "固定资产标签 50x30");
    }
}

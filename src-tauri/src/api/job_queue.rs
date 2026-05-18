use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use chrono::Utc;
use serde::Serialize;

use crate::print::backend::PrintJobStatus;

#[derive(Debug, Clone, Default)]
pub struct JobQueue {
    jobs: Arc<Mutex<HashMap<String, QueuedPrintJob>>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueuedPrintJob {
    pub job_id: String,
    pub status: PrintJobStatus,
    pub rendered: usize,
    pub printed: usize,
    pub total: usize,
    pub printer_name: String,
    pub created_at: String,
    pub updated_at: String,
    pub cancel_requested: bool,
    pub message: Option<String>,
}

impl JobQueue {
    pub fn insert(&self, job_id: String, printer_name: String, total: usize) -> QueuedPrintJob {
        let now = Utc::now().to_rfc3339();
        let job = QueuedPrintJob {
            job_id: job_id.clone(),
            status: PrintJobStatus::Queued,
            rendered: 0,
            printed: 0,
            total,
            printer_name,
            created_at: now.clone(),
            updated_at: now,
            cancel_requested: false,
            message: None,
        };
        self.jobs
            .lock()
            .expect("打印队列锁已损坏")
            .insert(job_id, job.clone());
        job
    }

    pub fn update(
        &self,
        job_id: &str,
        status: PrintJobStatus,
        rendered: usize,
        printed: usize,
        message: Option<String>,
    ) -> Option<QueuedPrintJob> {
        let mut jobs = self.jobs.lock().expect("打印队列锁已损坏");
        let job = jobs.get_mut(job_id)?;
        job.status = status;
        job.rendered = rendered;
        job.printed = printed;
        job.updated_at = Utc::now().to_rfc3339();
        job.message = message;
        Some(job.clone())
    }

    pub fn get(&self, job_id: &str) -> Option<QueuedPrintJob> {
        self.jobs
            .lock()
            .expect("打印队列锁已损坏")
            .get(job_id)
            .cloned()
    }

    pub fn list(&self) -> Vec<QueuedPrintJob> {
        self.jobs
            .lock()
            .expect("打印队列锁已损坏")
            .values()
            .cloned()
            .collect()
    }

    pub fn request_cancel(&self, job_id: &str) -> Option<QueuedPrintJob> {
        let mut jobs = self.jobs.lock().expect("打印队列锁已损坏");
        let job = jobs.get_mut(job_id)?;
        job.cancel_requested = true;
        job.status = PrintJobStatus::Cancelled;
        job.updated_at = Utc::now().to_rfc3339();
        job.message = Some("用户请求取消打印任务".to_string());
        Some(job.clone())
    }

    pub fn is_cancel_requested(&self, job_id: &str) -> bool {
        self.jobs
            .lock()
            .expect("打印队列锁已损坏")
            .get(job_id)
            .map(|job| job.cancel_requested)
            .unwrap_or(false)
    }

    pub fn remove_finished(&self, job_id: &str) {
        let mut jobs = self.jobs.lock().expect("打印队列锁已损坏");
        if matches!(
            jobs.get(job_id).map(|job| &job.status),
            Some(PrintJobStatus::Completed | PrintJobStatus::Failed | PrintJobStatus::Cancelled)
        ) {
            jobs.remove(job_id);
        }
    }
}

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TransferOp {
    Copy,
    Move,
    Duplicate,
    Delete,
    DeletePermanent,
}

impl TransferOp {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Copy => "copy",
            Self::Move => "move",
            Self::Duplicate => "duplicate",
            Self::Delete => "delete",
            Self::DeletePermanent => "deletePermanent",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "copy" => Some(Self::Copy),
            "move" => Some(Self::Move),
            "duplicate" => Some(Self::Duplicate),
            "delete" => Some(Self::Delete),
            "deletePermanent" => Some(Self::DeletePermanent),
            _ => None,
        }
    }

    pub fn is_delete(&self) -> bool {
        matches!(self, Self::Delete | Self::DeletePermanent)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ConflictPolicy {
    Rename,
    SkipIdentical,
    Overwrite,
}

impl Default for ConflictPolicy {
    fn default() -> Self {
        Self::Rename
    }
}

impl ConflictPolicy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rename => "rename",
            Self::SkipIdentical => "skipIdentical",
            Self::Overwrite => "overwrite",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "skipIdentical" => Self::SkipIdentical,
            "overwrite" => Self::Overwrite,
            _ => Self::Rename,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum JobStatus {
    Queued,
    Scanning,
    Running,
    DeletingSource,
    Paused,
    Interrupted,
    Completed,
    CompletedWithErrors,
    Failed,
    Cancelled,
}

impl JobStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Scanning => "scanning",
            Self::Running => "running",
            Self::DeletingSource => "deletingSource",
            Self::Paused => "paused",
            Self::Interrupted => "interrupted",
            Self::Completed => "completed",
            Self::CompletedWithErrors => "completedWithErrors",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "queued" => Self::Queued,
            "scanning" => Self::Scanning,
            "running" => Self::Running,
            "deletingSource" => Self::DeletingSource,
            "paused" => Self::Paused,
            "interrupted" => Self::Interrupted,
            "completed" => Self::Completed,
            "completedWithErrors" => Self::CompletedWithErrors,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Failed,
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self,
            Self::Queued | Self::Scanning | Self::Running | Self::DeletingSource
        )
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Completed | Self::CompletedWithErrors | Self::Failed | Self::Cancelled
        )
    }

    pub fn can_resume(&self) -> bool {
        matches!(self, Self::Paused | Self::Interrupted)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ItemStatus {
    Pending,
    Copying,
    Copied,
    Done,
    Skipped,
    Failed,
    Cancelled,
}

impl ItemStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Copying => "copying",
            Self::Copied => "copied",
            Self::Done => "done",
            Self::Skipped => "skipped",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "pending" => Self::Pending,
            "copying" => Self::Copying,
            "copied" => Self::Copied,
            "done" => Self::Done,
            "skipped" => Self::Skipped,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Pending,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransferJobOptions {
    #[serde(default)]
    pub conflict_policy: ConflictPolicy,
    #[serde(default)]
    pub verify_checksum: bool,
    #[serde(default = "default_true")]
    pub sanitize_fat_names: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CreateJobRequest {
    pub op: TransferOp,
    pub sources: Vec<PathBuf>,
    pub dest_dir: Option<PathBuf>,
    pub pane_id: Option<String>,
    #[serde(default)]
    pub options: TransferJobOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransferItemError {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TransferJobSummary {
    pub job_id: String,
    pub op: TransferOp,
    pub status: JobStatus,
    pub sources: Vec<String>,
    pub dest_dir: String,
    pub dest_label: String,
    pub pane_id: Option<String>,
    pub options: TransferJobOptions,
    pub total_files: u64,
    pub done_files: u64,
    pub skipped_files: u64,
    pub failed_files: u64,
    pub total_bytes: u64,
    pub done_bytes: u64,
    pub speed_bps: u64,
    pub eta_sec: Option<u64>,
    pub current_file: Option<String>,
    pub current_file_bytes: u64,
    pub current_file_total_bytes: u64,
    pub error_message: Option<String>,
    pub warnings: Vec<String>,
    pub recent_errors: Vec<TransferItemError>,
    pub created_at: i64,
    pub updated_at: i64,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
    pub ui_synced: bool,
    pub can_resume: bool,
    pub missing_volume: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SyncBatch {
    pub job_id: String,
    pub op: TransferOp,
    pub pairs: Vec<(String, String)>,
    pub deleted: Vec<String>,
    pub finished: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum IpcRequest {
    SubmitJob {
        request: CreateJobRequest,
    },
    ListJobs,
    PauseJob {
        #[serde(rename = "jobId")]
        job_id: String,
    },
    ResumeJob {
        #[serde(rename = "jobId")]
        job_id: String,
    },
    CancelJob {
        #[serde(rename = "jobId")]
        job_id: String,
        #[serde(rename = "cleanupPartial", default)]
        cleanup_partial: bool,
    },
    RetryFailed {
        #[serde(rename = "jobId")]
        job_id: String,
    },
    PrioritizeJob {
        #[serde(rename = "jobId")]
        job_id: String,
    },
    DismissJob {
        #[serde(rename = "jobId")]
        job_id: String,
    },
    ClearFinished,
    MarkUiSynced {
        #[serde(rename = "jobId")]
        job_id: String,
    },
    Subscribe,
    Ping,
    ShutdownIfIdle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum WorkerEvent {
    Snapshot {
        jobs: Vec<TransferJobSummary>,
    },
    JobUpdated {
        job: TransferJobSummary,
    },
    BatchSynced {
        batch: SyncBatch,
    },
    JobRemoved {
        #[serde(rename = "jobId")]
        job_id: String,
    },
    Ack {
        #[serde(rename = "jobId")]
        job_id: Option<String>,
        ok: bool,
        message: Option<String>,
    },
    Error {
        message: String,
    },
}

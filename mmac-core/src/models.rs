use crate::quoting::PathReject;
use crate::text::{AppError, I18n};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Single source of truth for what may happen to a candidate.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum CleanupAction {
    /// Reversible move to macOS Trash via native `NSFileManager` API.
    Trash,
    /// Review only: reveal in Finder, never moved by m&mac.
    ReviewOnly,
    /// Reminder only (Parallels VM): instructions only, never moved.
    ReminderOnly,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    Caches,
    Leftovers,
    Duplicates,
    Protected,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Badge {
    Safe,
    Review,
    Reminder,
    Protected,
    Survivor,
}

/// What the WebView sees for one candidate. It never contains anything that
/// grants filesystem authority — only an opaque id and display strings.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateView {
    pub id: String,
    pub category: Category,
    pub group_key: String,
    pub title: I18n,
    pub subtitle: I18n,
    pub path: String,
    pub size_bytes: u64,
    pub is_dir: bool,
    pub action: CleanupAction,
    pub badge: Badge,
    pub selected_by_default: bool,
    pub selectable: bool,
    pub is_survivor: bool,
    pub immutable: bool,
    pub note: Option<I18n>,
    pub warning: Option<I18n>,
    pub app_name: Option<String>,
}

/// Internal, Rust-owned candidate. `path`, `dev`, `ino` and `policy` are never
/// serialized to the WebView directly.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub view: CandidateView,
    pub path: PathBuf,
    pub dev: u64,
    pub ino: u64,
    pub policy: Option<TrashPolicy>,
    /// Exact allowed root (leaf equals this directory, or scan root for duplicates).
    pub allowed_root: PathBuf,
    pub duplicate_group: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrashPolicy {
    BrowserCache { browser: crate::paths::BrowserKind },
    MistCache,
    OrphanAppSupport,
    OrphanCaches,
    DuplicateFile,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub id: String,
    /// "info" | "warning" | "skipped" | "success"
    pub level: String,
    pub text: I18n,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl Notice {
    pub fn info(id: impl Into<String>, fa: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            level: "info".into(),
            text: I18n::new(fa, en),
            detail: None,
        }
    }
    pub fn warning(id: impl Into<String>, fa: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            level: "warning".into(),
            text: I18n::new(fa, en),
            detail: None,
        }
    }
    pub fn skipped(id: impl Into<String>, fa: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            level: "skipped".into(),
            text: I18n::new(fa, en),
            detail: None,
        }
    }
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub used_bytes: u64,
    pub free_percent: f64,
    pub mount_point: String,
    pub snapshots_count: u32,
    pub snapshots_note: Option<I18n>,
    pub available: bool,
    pub platform: String,
}

impl Default for DiskInfo {
    fn default() -> Self {
        Self {
            total_bytes: 0,
            free_bytes: 0,
            used_bytes: 0,
            free_percent: 0.0,
            mount_point: "/".into(),
            snapshots_count: 0,
            snapshots_note: None,
            available: false,
            platform: if cfg!(target_os = "macos") {
                "macos".into()
            } else {
                "other".into()
            },
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTotals {
    pub caches_bytes: u64,
    pub leftovers_bytes: u64,
    pub duplicates_bytes: u64,
    pub protected_bytes: u64,
    pub safe_selected_bytes: u64,
    pub total_safe_bytes: u64,
    pub caches_selected_bytes: u64,
    pub leftovers_selected_bytes: u64,
    pub duplicates_selected_bytes: u64,
    pub candidate_count: usize,
    pub duplicate_groups: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub plan_id: String,
    pub expires_in_secs: u64,
    pub scanned_at_unix: u64,
    pub scanned_at_iso: String,
    pub candidates: Vec<CandidateView>,
    pub notices: Vec<Notice>,
    pub disk: DiskInfo,
    pub totals: CategoryTotals,
    pub duplicate_folders: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreviewItem {
    pub id: String,
    pub group_key: String,
    pub title: I18n,
    pub path: String,
    pub size_bytes: u64,
    pub action: CleanupAction,
    pub trashable: bool,
    pub reason: Option<I18n>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanPreview {
    pub plan_id: String,
    pub items: Vec<PreviewItem>,
    /// Safe, dry-run manual command (`ls -ld …`) with every path single-quoted.
    /// It never contains `rm` or any destructive operation.
    pub command: String,
    /// The exact path strings embedded in `command`, in execution order.
    pub command_paths: Vec<String>,
    pub total_bytes: u64,
    pub trashable_count: usize,
    pub executable: bool,
    pub blocked_reason: Option<I18n>,
    pub warnings: Vec<I18n>,
    pub expires_in_secs: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionItemResult {
    pub id: String,
    pub path: String,
    pub size_bytes: u64,
    /// "trashed" | "skipped" | "failed"
    pub status: String,
    pub trash_path: Option<String>,
    pub message: Option<I18n>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionReport {
    pub plan_id: String,
    pub results: Vec<ExecutionItemResult>,
    pub trashed_count: usize,
    pub skipped_count: usize,
    pub bytes_moved_to_trash: u64,
    pub free_bytes_before: u64,
    pub free_bytes_after: u64,
    pub free_delta_bytes: i64,
    pub journal_path: String,
    pub note: I18n,
    pub warnings: Vec<I18n>,
    /// Every path attempted / resolved in execution order (should equal the
    /// preview's `command_paths`; proven by the `copy_matches_run` test).
    pub executed_paths: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmptyTrashReport {
    pub success: bool,
    pub free_bytes_before: u64,
    pub free_bytes_after: u64,
    pub free_delta_bytes: i64,
    pub message: I18n,
    pub detail: Option<String>,
}

/// Result of a folder-picker command.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
    pub home_dir: String,
}

pub fn path_reject_to_app_error(reject: PathReject) -> AppError {
    reject.to_app_error()
}

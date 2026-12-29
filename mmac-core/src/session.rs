//! Plan/session manager: opaque candidate IDs, expiring single-use `plan_id`,
//! preview (single source of truth for copy-vs-run), and execution.

use crate::disk::{current_disk_info, free_bytes};
use crate::duplicates::scan_duplicates;
use crate::meta::{is_immutable, snapshot};
use crate::models::*;
use crate::paths::*;
use crate::quoting::{shq, validate_path};
use crate::scanner::{
    display_path, orphan_name_for_policy, scan_home, AppIndex, CoreEnv, RawScan,
};
use crate::text::{AppError, I18n};
use crate::time::format_utc_iso;
use crate::trash::{append_journal, journal_path, JournalEntry};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Plans expire after 20 minutes and are single-use.
pub const PLAN_TTL_SECS: u64 = 20 * 60;

pub struct Plan {
    pub plan_id: String,
    pub created_at: u64,
    pub expires_at: u64,
    pub candidates: HashMap<String, Candidate>,
    pub order: Vec<String>,
    pub notices: Vec<Notice>,
    pub executed: bool,
    pub duplicate_folders: Vec<String>,
    pub scanned_at_unix: u64,
}

fn new_candidate_id() -> String {
    format!("c_{}", uuid::Uuid::new_v4().simple())
}

fn new_plan_id() -> String {
    format!("plan_{}", uuid::Uuid::new_v4().simple())
}

impl Plan {
    pub fn from_raw(raw: RawScan, now_unix: u64) -> Self {
        let mut candidates: HashMap<String, Candidate> = HashMap::new();
        let mut order: Vec<String> = Vec::new();
        for mut c in raw.candidates {
            let id = new_candidate_id();
            c.view.id = id.clone();
            candidates.insert(id.clone(), c);
            order.push(id);
        }
        Self {
            plan_id: new_plan_id(),
            created_at: now_unix,
            expires_at: now_unix.saturating_add(PLAN_TTL_SECS),
            candidates,
            order,
            notices: raw.notices,
            executed: false,
            duplicate_folders: Vec::new(),
            scanned_at_unix: raw.scanned_at_unix,
        }
    }

    pub fn compute_totals(&self) -> CategoryTotals {
        let mut t = CategoryTotals::default();
        let mut dup_groups: HashSet<&str> = HashSet::new();
        for id in &self.order {
            let Some(c) = self.candidates.get(id) else {
                continue;
            };
            let v = &c.view;
            match v.category {
                Category::Caches => {
                    if v.action == CleanupAction::Trash && v.selectable {
                        t.caches_bytes = t.caches_bytes.saturating_add(v.size_bytes);
                        if v.selected_by_default {
                            t.caches_selected_bytes =
                                t.caches_selected_bytes.saturating_add(v.size_bytes);
                        }
                    }
                }
                Category::Leftovers => {
                    if v.action == CleanupAction::Trash && v.selectable {
                        t.leftovers_bytes = t.leftovers_bytes.saturating_add(v.size_bytes);
                        if v.selected_by_default {
                            t.leftovers_selected_bytes =
                                t.leftovers_selected_bytes.saturating_add(v.size_bytes);
                        }
                    }
                }
                Category::Duplicates => {
                    if v.selectable {
                        dup_groups.insert(v.group_key.as_str());
                    }
                    if v.action == CleanupAction::Trash && v.selectable && !v.is_survivor {
                        t.duplicates_bytes = t.duplicates_bytes.saturating_add(v.size_bytes);
                        if v.selected_by_default {
                            t.duplicates_selected_bytes =
                                t.duplicates_selected_bytes.saturating_add(v.size_bytes);
                        }
                    }
                }
                Category::Protected => {
                    t.protected_bytes = t.protected_bytes.saturating_add(v.size_bytes);
                }
            }
        }
        t.candidate_count = self.order.len();
        t.duplicate_groups = dup_groups.len() as u32;
        t.safe_selected_bytes = t
            .caches_selected_bytes
            .saturating_add(t.leftovers_selected_bytes)
            .saturating_add(t.duplicates_selected_bytes);
        t.total_safe_bytes = t
            .caches_bytes
            .saturating_add(t.leftovers_bytes)
            .saturating_add(t.duplicates_bytes);
        t
    }

    pub fn to_report(&self, disk: DiskInfo, now_unix: u64) -> ScanReport {
        let candidates: Vec<CandidateView> = self
            .order
            .iter()
            .filter_map(|id| self.candidates.get(id))
            .map(|c| c.view.clone())
            .collect();
        ScanReport {
            plan_id: self.plan_id.clone(),
            expires_in_secs: self.expires_at.saturating_sub(now_unix),
            scanned_at_unix: self.scanned_at_unix,
            scanned_at_iso: format_utc_iso(self.scanned_at_unix),
            candidates,
            notices: self.notices.clone(),
            disk,
            totals: self.compute_totals(),
            duplicate_folders: self.duplicate_folders.clone(),
        }
    }
}

/// Run the initial scan and build a fresh plan + report.
pub fn create_plan_from_scan(env: &CoreEnv, now_unix: u64) -> (Plan, ScanReport) {
    let raw = scan_home(env, now_unix);
    let plan = Plan::from_raw(raw, now_unix);
    let disk = current_disk_info(&env.home);
    let report = plan.to_report(disk, now_unix);
    (plan, report)
}

fn ensure_plan_usable(plan: &Plan, now_unix: u64) -> Result<(), AppError> {
    if plan.executed {
        return Err(AppError::new(
            "این نقشه قبلاً استفاده شده است؛ لطفاً دوباره اسکن کنید",
            "This plan was already used; please scan again",
        ));
    }
    if now_unix >= plan.expires_at {
        return Err(AppError::new(
            "این نقشه منقضی شده است؛ لطفاً دوباره اسکن کنید",
            "This plan has expired; please scan again",
        ));
    }
    Ok(())
}

/// Add (or refresh) duplicate-scan candidates on an existing plan.
pub fn scan_duplicates_into_plan(
    plan: &mut Plan,
    folder: &Path,
    env: &CoreEnv,
    now_unix: u64,
) -> Result<ScanReport, AppError> {
    if plan.executed {
        return Err(AppError::new(
            "این نقشه قبلاً استفاده شده است؛ لطفاً دوباره اسکن کنید",
            "This plan was already used; please scan again",
        ));
    }
    if now_unix >= plan.expires_at {
        return Err(AppError::new(
            "این نقشه منقضی شده است؛ لطفاً دوباره اسکن کنید",
            "This plan has expired; please scan again",
        ));
    }

    let res = scan_duplicates(folder, env)?;

    // Remove stale duplicate candidates from a previous duplicate scan.
    let old_dup_ids: Vec<String> = plan
        .order
        .iter()
        .filter(|id| {
            plan.candidates
                .get(*id)
                .map(|c| c.view.category == Category::Duplicates)
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    for id in &old_dup_ids {
        plan.candidates.remove(id);
    }
    plan.order.retain(|id| !old_dup_ids.contains(id));
    plan.notices
        .retain(|n| !n.id.starts_with("dup-"));

    let scanned_files = res.scanned_files;
    let duplicate_groups = res.duplicate_groups;
    let scanned_bytes = res.scanned_bytes;

    for mut c in res.candidates {
        let id = new_candidate_id();
        c.view.id = id.clone();
        plan.candidates.insert(id.clone(), c);
        plan.order.push(id);
    }
    plan.notices.extend(res.notices);
    plan.notices.push(Notice::info(
        "dup-summary",
        format!(
            "{} فایل ({} بایت) اسکن شد — {} گروه تکراری تأییدشده پیدا شد.",
            scanned_files, scanned_bytes, duplicate_groups
        ),
        format!(
            "{} file(s) ({} bytes) scanned — {} verified duplicate group(s) found.",
            scanned_files, scanned_bytes, duplicate_groups
        ),
    ));
    plan.duplicate_folders = vec![display_path(folder, &env.home)];
    plan.expires_at = now_unix.saturating_add(PLAN_TTL_SECS);
    plan.scanned_at_unix = now_unix;

    let disk = current_disk_info(&env.home);
    Ok(plan.to_report(disk, now_unix))
}

/// Resolve selected candidate IDs into candidates in canonical plan order.
/// Preview and execution both use this function, so emitted command paths and
/// executed paths are always the same set in the same order.
pub fn resolve_selection<'a>(
    plan: &'a Plan,
    candidate_ids: &[String],
) -> Result<Vec<&'a Candidate>, AppError> {
    if candidate_ids.is_empty() {
        return Err(AppError::new(
            "هیچ موردی انتخاب نشده است",
            "No items selected",
        ));
    }
    let mut wanted: HashSet<&str> = HashSet::new();
    for id in candidate_ids {
        if !plan.candidates.contains_key(id) {
            return Err(AppError::new(
                "شناسهٔ مورد نامعتبر یا منقضی است؛ لطفاً دوباره اسکن کنید",
                "Invalid or expired candidate id; please scan again",
            ));
        }
        wanted.insert(id.as_str());
    }
    let resolved: Vec<&Candidate> = plan
        .order
        .iter()
        .filter(|id| wanted.contains(id.as_str()))
        .filter_map(|id| plan.candidates.get(id))
        .collect();
    if resolved.is_empty() {
        return Err(AppError::new(
            "هیچ موردی انتخاب نشده است",
            "No items selected",
        ));
    }
    Ok(resolved)
}

/// Pure selection validation shared by preview and execute.
/// Returns the blocking reason (if any) and warnings.
fn validate_selection(
    plan: &Plan,
    resolved: &[&Candidate],
    env: &CoreEnv,
) -> (Option<I18n>, Vec<I18n>) {
    let mut blocked: Option<I18n> = None;
    let mut warnings: Vec<I18n> = Vec::new();

    for c in resolved {
        let v = &c.view;
        if v.is_survivor {
            blocked = Some(I18n::new(
                "حداقل یک نسخه از هر گروه تکراری باید باقی بماند — نسخهٔ اصلی قابل انتخاب نیست.",
                "At least one copy per duplicate group must remain — the original survivor cannot be selected.",
            ));
            break;
        }
        if v.action == CleanupAction::ReviewOnly {
            blocked = Some(I18n::new(
                "این مورد فقط برای بررسی در Finder است و به Trash منتقل نمی‌شود.",
                "This item is review-only (Finder) and cannot be moved to Trash.",
            ));
            break;
        }
        if v.action == CleanupAction::ReminderOnly {
            blocked = Some(I18n::new(
                "این مورد فقط راهنماست و m&mac آن را به Trash منتقل نمی‌کند.",
                "This item is guidance-only and m&mac never moves it to Trash.",
            ));
            break;
        }
        if !v.selectable {
            blocked = Some(I18n::new(
                "این مورد قابل انتخاب نیست.",
                "This item is not selectable.",
            ));
            break;
        }
        if v.immutable {
            blocked = Some(I18n::new(
                "این مورد قفل است (uchg/schg) و هرگز به‌زور باز نمی‌شود.",
                "This item is locked (uchg/schg) and is never forced.",
            ));
            break;
        }
    }

    // Enforce at least one unselected survivor per duplicate group.
    if blocked.is_none() {
        let selected_ids: HashSet<&str> = resolved.iter().map(|c| c.view.id.as_str()).collect();
        let mut seen_groups: HashSet<&str> = HashSet::new();
        for c in resolved {
            if let Some(group) = c.duplicate_group.as_deref() {
                if !seen_groups.insert(group) {
                    continue;
                }
                let members: Vec<&Candidate> = plan
                    .order
                    .iter()
                    .filter_map(|id| plan.candidates.get(id))
                    .filter(|m| m.duplicate_group.as_deref() == Some(group))
                    .collect();
                let selected_count = members
                    .iter()
                    .filter(|m| selected_ids.contains(m.view.id.as_str()))
                    .count();
                if members.len() >= 2 && selected_count >= members.len() {
                    blocked = Some(I18n::new(
                        "حداقل یک نسخه از هر گروه تکراری باید انتخاب‌نشده باقی بماند.",
                        "At least one copy from every duplicate group must remain unselected.",
                    ));
                    break;
                }
            }
        }
    }

    // Running browser warning (browser caches are skipped at execution time).
    let mut warned_browsers: HashSet<&'static str> = HashSet::new();
    for c in resolved {
        if let Some(TrashPolicy::BrowserCache { browser }) = &c.policy {
            if env.is_browser_running(*browser) && warned_browsers.insert(browser.name_en()) {
                warnings.push(I18n::new(
                    format!(
                        "{} الان باز است — کش آن در اجرا رد می‌شود. ابتدا مرورگر را ببندید.",
                        browser.name_fa()
                    ),
                    format!(
                        "{} is currently open — its cache will be skipped at execution. Quit it first.",
                        browser.name_en()
                    ),
                ));
            }
        }
    }

    warnings.push(I18n::new(
        "انتقال به Trash فضا را فوراً آزاد نمی‌کند؛ برای آزادسازی نهایی، Trash را جداگانه و با تأیید خالی کنید.",
        "Moving to Trash does not free disk space immediately; empty Trash separately (with confirmation) for final free space.",
    ));

    (blocked, warnings)
}

/// Build the safe, dry-run preview command: `ls -ld '<path>' '<path>' …`.
/// No `rm`, no `mv`, no destructive operation is ever emitted.
fn build_dry_run_command(resolved: &[&Candidate]) -> Result<(String, Vec<String>), AppError> {
    let mut parts: Vec<String> = vec!["ls".to_string(), "-ld".to_string()];
    let mut paths: Vec<String> = Vec::new();
    for c in resolved {
        let quoted = shq(&c.path).map_err(|e| e.to_app_error())?;
        let raw = c
            .path
            .to_str()
            .ok_or_else(|| {
                AppError::new(
                    "مسیر UTF-8 نیست و رد شد",
                    "Path is not valid UTF-8 and was rejected",
                )
            })?
            .to_string();
        parts.push(quoted);
        paths.push(raw);
    }
    Ok((parts.join(" "), paths))
}

/// Build the validated preview for a set of opaque candidate IDs.
pub fn get_plan_preview(
    plan: &Plan,
    now_unix: u64,
    candidate_ids: &[String],
    env: &CoreEnv,
) -> Result<PlanPreview, AppError> {
    ensure_plan_usable(plan, now_unix)?;
    let resolved = resolve_selection(plan, candidate_ids)?;
    let (blocked, warnings) = validate_selection(plan, &resolved, env);

    let mut items: Vec<PreviewItem> = Vec::with_capacity(resolved.len());
    let mut total_bytes: u64 = 0;
    for c in &resolved {
        let trashable = c.view.action == CleanupAction::Trash
            && c.view.selectable
            && !c.view.is_survivor
            && !c.view.immutable;
        let reason = if trashable {
            None
        } else if c.view.is_survivor {
            Some(I18n::new(
                "نسخهٔ اصلی — نگه داشته می‌شود",
                "Original survivor — kept",
            ))
        } else if c.view.action == CleanupAction::ReviewOnly {
            Some(I18n::new(
                "فقط بررسی در Finder",
                "Finder review only",
            ))
        } else if c.view.action == CleanupAction::ReminderOnly {
            Some(I18n::new("فقط راهنما", "Guidance only"))
        } else {
            Some(I18n::new("غیرقابل انتخاب", "Not selectable"))
        };
        total_bytes = total_bytes.saturating_add(c.view.size_bytes);
        items.push(PreviewItem {
            id: c.view.id.clone(),
            group_key: c.view.group_key.clone(),
            title: c.view.title.clone(),
            path: c.view.path.clone(),
            size_bytes: c.view.size_bytes,
            action: c.view.action,
            trashable,
            reason,
        });
    }

    let expires_in_secs = plan.expires_at.saturating_sub(now_unix);

    if let Some(reason) = blocked {
        return Ok(PlanPreview {
            plan_id: plan.plan_id.clone(),
            items,
            command: String::new(),
            command_paths: Vec::new(),
            total_bytes,
            trashable_count: 0,
            executable: false,
            blocked_reason: Some(reason),
            warnings,
            expires_in_secs,
        });
    }

    let (command, command_paths) = build_dry_run_command(&resolved)?;
    let trashable_count = resolved.len();
    Ok(PlanPreview {
        plan_id: plan.plan_id.clone(),
        items,
        command,
        command_paths,
        total_bytes,
        trashable_count,
        executable: true,
        blocked_reason: None,
        warnings,
        expires_in_secs,
    })
}

// ---------------------------------------------------------------------------
// Execution
// ---------------------------------------------------------------------------

pub trait TrashBackend {
    fn trash(&self, path: &Path) -> Result<Option<PathBuf>, AppError>;
}

pub struct SystemTrash;

impl TrashBackend for SystemTrash {
    fn trash(&self, path: &Path) -> Result<Option<PathBuf>, AppError> {
        crate::trash::trash_item(path)
    }
}

/// Revalidate one candidate right before moving it (fail closed).
pub fn revalidate_candidate(
    c: &Candidate,
    env: &CoreEnv,
    app_index: &AppIndex,
) -> Result<(), I18n> {
    validate_path(&c.path).map_err(|e| e.to_app_error().to_i18n())?;

    let snap = snapshot(&c.path).map_err(|_| {
        I18n::new(
            "مسیر دیگر وجود ندارد یا قابل خواندن نیست (ممکن است تغییر کرده باشد)",
            "Path no longer exists or is unreadable (it may have changed)",
        )
    })?;
    if snap.is_symlink {
        return Err(I18n::new(
            "این مسیر حالا لینک نمادین است — برای ایمنی رد شد",
            "This path is now a symbolic link — skipped for safety",
        ));
    }
    if snap.is_dir != c.view.is_dir {
        return Err(I18n::new(
            "نوع مسیر از زمان اسکن تغییر کرده است — رد شد",
            "The path type changed since the scan — skipped",
        ));
    }
    if snap.dev != c.dev || snap.ino != c.ino {
        return Err(I18n::new(
            "مورد از زمان اسکن تغییر کرده (inode متفاوت) — رد شد",
            "The item changed since the scan (different inode) — skipped",
        ));
    }
    if is_immutable(&snap) {
        return Err(I18n::new(
            "قفل است (uchg/schg) — هرگز به‌زور باز نمی‌شود",
            "Locked (uchg/schg) — m&mac never forces locks",
        ));
    }
    if is_ancestor_of_protected(&c.path, &env.home) {
        return Err(I18n::new(
            "این مسیر شامل بخش‌های محافظت‌شده است — رد شد",
            "This path contains protected locations — skipped",
        ));
    }

    let is_mist = matches!(c.policy, Some(TrashPolicy::MistCache));
    if !is_mist && is_protected_path(&c.path, &env.home) {
        return Err(I18n::new(
            "این مسیر محافظت‌شده است — هرگز منتقل نمی‌شود",
            "This location is protected and is never moved",
        ));
    }

    match &c.policy {
        Some(TrashPolicy::BrowserCache { browser }) => {
            if c.path != c.allowed_root {
                return Err(I18n::new(
                    "مسیر با کش مجاز مرورگر مطابقت ندارد",
                    "Path does not match the allowed browser cache root",
                ));
            }
            if browser_of_cache_path(&c.path, &env.home) != Some(*browser) {
                return Err(I18n::new(
                    "این مسیر دیگر در فهرست مجاز کش مرورگر نیست",
                    "This path is no longer in the browser cache allowlist",
                ));
            }
            if env.is_browser_running(*browser) {
                return Err(I18n::new(
                    format!(
                        "{} الان باز است — ابتدا مرورگر را ببندید و دوباره اسکن کنید",
                        browser.name_fa()
                    ),
                    format!(
                        "{} is currently open — quit it and scan again",
                        browser.name_en()
                    ),
                ));
            }
        }
        Some(TrashPolicy::MistCache) => {
            validate_mist_cache(&c.path, &env.shared_root).map_err(|e| e.to_i18n())?;
        }
        Some(TrashPolicy::OrphanAppSupport) => {
            let Some(name) = orphan_app_support_name(&c.path, &env.home) else {
                return Err(I18n::new(
                    "ساختار مسیر باقی‌مانده معتبر نیست",
                    "Leftover path shape is no longer valid",
                ));
            };
            if is_apple_or_system_name(&name) {
                return Err(I18n::new(
                    "این پوشه متعلق به سیستم/Apple است — رد شد",
                    "This folder belongs to Apple/system — skipped",
                ));
            }
            if app_index.matches_folder(&name) {
                return Err(I18n::new(
                    "برنامهٔ متناظر الان نصب یا در حال اجراست — رد شد",
                    "A matching app is now installed or running — skipped",
                ));
            }
        }
        Some(TrashPolicy::OrphanCaches) => {
            let Some(name) = orphan_caches_name(&c.path, &env.home) else {
                return Err(I18n::new(
                    "ساختار مسیر باقی‌مانده معتبر نیست",
                    "Leftover path shape is no longer valid",
                ));
            };
            if is_apple_or_system_name(&name) {
                return Err(I18n::new(
                    "این پوشه متعلق به سیستم/Apple است — رد شد",
                    "This folder belongs to Apple/system — skipped",
                ));
            }
            if app_index.matches_folder(&name) {
                return Err(I18n::new(
                    "برنامهٔ متناظر الان نصب یا در حال اجراست — رد شد",
                    "A matching app is now installed or running — skipped",
                ));
            }
        }
        Some(TrashPolicy::DuplicateFile) => {
            if c.view.is_survivor {
                return Err(I18n::new(
                    "نسخهٔ اصلی هر گروه باید باقی بماند — رد شد",
                    "The original survivor of each group must remain — skipped",
                ));
            }
            if !snap.is_file {
                return Err(I18n::new(
                    "فایل تکراری باید فایل معمولی باشد — رد شد",
                    "A duplicate must be a regular file — skipped",
                ));
            }
            let root = &c.allowed_root;
            if c.path == *root || !c.path.starts_with(root) {
                return Err(I18n::new(
                    "فایل خارج از پوشهٔ اسکن‌شده است — رد شد",
                    "File is outside the scanned folder — skipped",
                ));
            }
            if let Ok(rel) = c.path.strip_prefix(root) {
                if has_atomic_bundle_component(rel) {
                    return Err(I18n::new(
                        "فایل داخل یک بستهٔ اتمی است — رد شد",
                        "File is inside an atomic bundle — skipped",
                    ));
                }
            }
        }
        None => {
            return Err(I18n::new(
                "این مورد قابل انتقال به Trash نیست",
                "This item is not trashable",
            ));
        }
    }

    let _ = orphan_name_for_policy; // keep helper referenced for future policies
    Ok(())
}

/// Execute a plan: revalidate every path, move to Trash via the backend, write
/// the recovery journal. The plan is single-use and consumed atomically.
pub fn execute_plan_with(
    plan: &mut Plan,
    now_unix: u64,
    candidate_ids: &[String],
    env: &CoreEnv,
    backend: &dyn TrashBackend,
) -> Result<ExecutionReport, AppError> {
    // Preview performs plan-state + selection validation using the exact same
    // resolver and dry-run command builder.
    let preview = get_plan_preview(plan, now_unix, candidate_ids, env)?;
    if !preview.executable {
        let reason = preview.blocked_reason.unwrap_or_else(|| {
            I18n::new(
                "این انتخاب قابل اجرا نیست",
                "This selection cannot be executed",
            )
        });
        return Err(AppError::from_i18n(reason));
    }

    // Clone the resolved candidates so the plan can be marked consumed while
    // we hold the execution order.
    let resolved: Vec<Candidate> = resolve_selection(plan, candidate_ids)?
        .into_iter()
        .cloned()
        .collect();

    // Single-use: consume the plan before touching the filesystem.
    plan.executed = true;

    let app_index = AppIndex::build(env);
    let free_before = free_bytes(&env.home);
    let mut results: Vec<ExecutionItemResult> = Vec::new();
    let mut executed_paths: Vec<String> = Vec::new();
    let mut bytes_moved: u64 = 0;
    let mut trashed_count: usize = 0;
    let mut skipped_count: usize = 0;
    let mut warnings: Vec<I18n> = preview.warnings.clone();

    for c in &resolved {
        let display = display_path(&c.path, &env.home);
        let raw_path = c.path.to_string_lossy().to_string();
        executed_paths.push(raw_path.clone());

        if let Err(reason) = revalidate_candidate(c, env, &app_index) {
            skipped_count += 1;
            results.push(ExecutionItemResult {
                id: c.view.id.clone(),
                path: display,
                size_bytes: c.view.size_bytes,
                status: "skipped".to_string(),
                trash_path: None,
                message: Some(reason),
            });
            continue;
        }

        match backend.trash(&c.path) {
            Ok(trash_path) => {
                trashed_count += 1;
                bytes_moved = bytes_moved.saturating_add(c.view.size_bytes);
                let trash_str = trash_path
                    .as_ref()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| "(unknown Trash path)".to_string());
                let now_secs = crate::time::now_unix();
                let entry = JournalEntry {
                    timestamp: format_utc_iso(now_secs),
                    unix_secs: now_secs,
                    plan_id: plan.plan_id.clone(),
                    original_path: raw_path.clone(),
                    trash_path: trash_str.clone(),
                    size_bytes: c.view.size_bytes,
                };
                if let Err(e) = append_journal(&env.home, entry) {
                    warnings.push(I18n::new(
                        format!(
                            "مورد منتقل شد ولی ثبت آن در ژورنال بازیابی ناموفق بود: {}",
                            e.fa
                        ),
                        format!(
                            "Item was moved but writing the recovery journal failed: {}",
                            e.en
                        ),
                    ));
                }
                results.push(ExecutionItemResult {
                    id: c.view.id.clone(),
                    path: display,
                    size_bytes: c.view.size_bytes,
                    status: "trashed".to_string(),
                    trash_path: trash_path.map(|p| p.to_string_lossy().to_string()),
                    message: None,
                });
            }
            Err(e) => {
                skipped_count += 1;
                results.push(ExecutionItemResult {
                    id: c.view.id.clone(),
                    path: display,
                    size_bytes: c.view.size_bytes,
                    status: "failed".to_string(),
                    trash_path: None,
                    message: Some(e.to_i18n()),
                });
            }
        }
    }

    let free_after = free_bytes(&env.home);
    let free_delta = free_after as i64 - free_before as i64;
    let note = I18n::new(
        format!(
            "{} مورد به Trash منتقل شد و قابل بازگشت است. انتقال به Trash فضای دیسک را هنوز آزاد نمی‌کند؛ برای آزادسازی نهایی، Trash را جداگانه و با تأیید خالی کنید.",
            trashed_count
        ),
        format!(
            "{} item(s) were moved to Trash and are reversible. Moving to Trash does not free disk space yet; empty Trash separately (with confirmation) for final free space.",
            trashed_count
        ),
    );

    Ok(ExecutionReport {
        plan_id: plan.plan_id.clone(),
        results,
        trashed_count,
        skipped_count,
        bytes_moved_to_trash: bytes_moved,
        free_bytes_before: free_before,
        free_bytes_after: free_after,
        free_delta_bytes: free_delta,
        journal_path: journal_path(&env.home).to_string_lossy().to_string(),
        note,
        warnings,
        executed_paths,
    })
}

/// Separate, explicitly confirmed Empty Trash action (native Finder).
pub fn empty_trash_report(env: &CoreEnv, confirm: bool) -> Result<EmptyTrashReport, AppError> {
    if !confirm {
        return Err(AppError::new(
            "برای خالی‌کردن Trash باید تأیید صریح بدهید",
            "Emptying Trash requires explicit confirmation",
        ));
    }
    let before = free_bytes(&env.home);
    crate::trash::empty_trash()?;
    let after = free_bytes(&env.home);
    Ok(EmptyTrashReport {
        success: true,
        free_bytes_before: before,
        free_bytes_after: after,
        free_delta_bytes: after as i64 - before as i64,
        message: I18n::new(
            "Trash از طریق Finder خالی شد.",
            "Trash was emptied via Finder.",
        ),
        detail: None,
    })
}

/// Find a candidate and reveal it in Finder (Rust owns the path lookup).
pub fn reveal_candidate_in_plan(
    plan: &Plan,
    candidate_id: &str,
    env: &CoreEnv,
) -> Result<String, AppError> {
    let c = plan.candidates.get(candidate_id).ok_or_else(|| {
        AppError::new(
            "شناسهٔ مورد نامعتبر یا منقضی است؛ لطفاً دوباره اسکن کنید",
            "Invalid or expired candidate id; please scan again",
        )
    })?;
    validate_path(&c.path).map_err(|e| e.to_app_error())?;
    let md = std::fs::symlink_metadata(&c.path).map_err(|_| {
        AppError::new(
            "این مورد دیگر وجود ندارد",
            "This item no longer exists",
        )
    })?;
    let _ = md;
    crate::trash::reveal_in_finder(&c.path)?;
    Ok(display_path(&c.path, &env.home))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Badge;
    use std::cell::RefCell;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn test_env(home: &Path) -> CoreEnv {
        CoreEnv {
            home: home.to_path_buf(),
            shared_root: home.join("Shared"),
            system_apps: home.join("Applications"),
            user_apps: home.join("Applications"),
            launch_agents_user: home.join("Library/LaunchAgents"),
            launch_agents_system: home.join("Library/LaunchAgents"),
            launch_daemons_system: home.join("Library/LaunchDaemons"),
            volumes_root: home.join("Volumes"),
            running_browsers: Default::default(),
            running_app_names: Vec::new(),
            is_macos: false,
        }
    }

    fn make_plan_with_candidates(cands: Vec<Candidate>, now: u64) -> Plan {
        let mut map = HashMap::new();
        let mut order = Vec::new();
        let mut n = 0usize;
        for mut c in cands {
            n += 1;
            let id = format!("c_test_{n}");
            c.view.id = id.clone();
            map.insert(id.clone(), c);
            order.push(id);
        }
        Plan {
            plan_id: "plan_test".into(),
            created_at: now,
            expires_at: now + PLAN_TTL_SECS,
            candidates: map,
            order,
            notices: Vec::new(),
            executed: false,
            duplicate_folders: Vec::new(),
            scanned_at_unix: now,
        }
    }

    fn dup_candidate(
        path: &Path,
        root: &Path,
        home: &Path,
        group: &str,
        survivor: bool,
    ) -> Candidate {
        let snap = snapshot(path).unwrap();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        Candidate {
            view: CandidateView {
                id: String::new(),
                category: Category::Duplicates,
                group_key: group.to_string(),
                title: I18n::new(name.clone(), name),
                subtitle: I18n::new("test", "test"),
                path: display_path(path, home),
                size_bytes: snap.size,
                is_dir: false,
                action: if survivor {
                    CleanupAction::ReviewOnly
                } else {
                    CleanupAction::Trash
                },
                badge: if survivor {
                    Badge::Survivor
                } else {
                    Badge::Safe
                },
                selected_by_default: !survivor,
                selectable: !survivor,
                is_survivor: survivor,
                immutable: false,
                note: None,
                warning: None,
                app_name: None,
            },
            path: path.to_path_buf(),
            dev: snap.dev,
            ino: snap.ino,
            policy: Some(TrashPolicy::DuplicateFile),
            allowed_root: root.to_path_buf(),
            duplicate_group: Some(group.to_string()),
        }
    }

    struct RecordingBackend {
        seen: RefCell<Vec<PathBuf>>,
    }

    impl TrashBackend for RecordingBackend {
        fn trash(&self, path: &Path) -> Result<Option<PathBuf>, AppError> {
            self.seen.borrow_mut().push(path.to_path_buf());
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("x");
            Ok(Some(PathBuf::from(format!("/tmp/fake-trash/{name}"))))
        }
    }

    #[test]
    fn copy_matches_run() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let folder = home.join("Downloads");
        fs::create_dir_all(&folder).unwrap();

        let tricky = [
            "Report Copy.txt",
            "گزارش نهایی.txt",
            "it's a copy.txt",
            "$(touch hacked).txt",
            "`id`.txt",
        ];

        let mut cands: Vec<Candidate> = Vec::new();
        let mut selected_ids: Vec<String> = Vec::new();
        let mut expected_paths: Vec<PathBuf> = Vec::new();

        for (i, name) in tricky.iter().enumerate() {
            let orig = folder.join(format!("orig-{i}.txt"));
            let copy = folder.join(name);
            let content = format!("duplicate content number {i} ").repeat(20);
            fs::write(&orig, content.as_bytes()).unwrap();
            fs::write(&copy, content.as_bytes()).unwrap();
            let group = format!("dup-test-{i}");
            let survivor = dup_candidate(&orig, &folder, home, &group, true);
            let dup = dup_candidate(&copy, &folder, home, &group, false);
            selected_ids.push(format!("c_test_{}", cands.len() + 2));
            expected_paths.push(copy.clone());
            cands.push(survivor);
            cands.push(dup);
        }

        let now = 1_800_000_000u64;
        let mut plan = make_plan_with_candidates(cands, now);
        let env = test_env(home);

        // Preview using a shuffled id order: canonical order must still be used.
        let mut shuffled = selected_ids.clone();
        shuffled.reverse();
        let preview = get_plan_preview(&plan, now, &shuffled, &env).unwrap();
        assert!(preview.executable, "selection should be executable");
        assert_eq!(preview.trashable_count, tricky.len());
        assert!(
            !preview.command.contains("rm "),
            "preview command must never contain rm: {}",
            preview.command
        );
        assert!(preview.command.starts_with("ls -ld "));

        // The emitted command decodes back to the exact preview paths.
        let tokens = crate::quoting::parse_shell_words(&preview.command).unwrap();
        assert_eq!(tokens[0], "ls");
        assert_eq!(tokens[1], "-ld");
        assert_eq!(&tokens[2..], preview.command_paths.as_slice());
        let preview_paths: Vec<PathBuf> = preview
            .command_paths
            .iter()
            .map(PathBuf::from)
            .collect();
        let expected_set: HashSet<&PathBuf> = expected_paths.iter().collect();
        let actual_set: HashSet<&PathBuf> = preview_paths.iter().collect();
        assert_eq!(expected_set, actual_set, "same set of paths");

        // Execute with a recording backend.
        let backend = RecordingBackend {
            seen: RefCell::new(Vec::new()),
        };
        let report = execute_plan_with(&mut plan, now, &selected_ids, &env, &backend).unwrap();

        // PROOF: emitted command paths == executed paths (same set, same order).
        let executed: Vec<PathBuf> = backend.seen.borrow().clone();
        assert_eq!(executed, preview_paths, "emitted paths == executed paths, same order");
        let report_paths: Vec<PathBuf> = report.executed_paths.iter().map(PathBuf::from).collect();
        assert_eq!(report_paths, preview_paths, "report paths == preview paths, same order");
        assert_eq!(report.trashed_count, tricky.len());
        assert_eq!(report.skipped_count, 0);
        assert_eq!(report.results.len(), tricky.len());
        assert!(report.results.iter().all(|r| r.status == "trashed"));
        // Same set, same order (explicitly).
        assert_eq!(
            preview_paths.iter().collect::<Vec<_>>(),
            executed.iter().collect::<Vec<_>>()
        );

        // Journal was written.
        let journal = journal_path(home);
        assert!(journal.exists());
        let entries: Vec<JournalEntry> =
            serde_json::from_slice(&fs::read(&journal).unwrap()).unwrap();
        assert_eq!(entries.len(), tricky.len());

        // Single-use: a second preview/execution fails.
        assert!(get_plan_preview(&plan, now, &selected_ids, &env).is_err());
        assert!(execute_plan_with(&mut plan, now, &selected_ids, &env, &backend).is_err());
    }

    #[test]
    fn expired_plan_is_rejected() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let folder = home.join("Downloads");
        fs::create_dir_all(&folder).unwrap();
        let a = folder.join("a.txt");
        let b = folder.join("b.txt");
        fs::write(&a, b"same").unwrap();
        fs::write(&b, b"same").unwrap();
        let cands = vec![
            dup_candidate(&a, &folder, home, "dup-x", true),
            dup_candidate(&b, &folder, home, "dup-x", false),
        ];
        let now = 1_800_000_000u64;
        let plan = make_plan_with_candidates(cands, now);
        let env = test_env(home);
        let ids = vec!["c_test_2".to_string()];
        assert!(get_plan_preview(&plan, now, &ids, &env).is_ok());
        assert!(get_plan_preview(&plan, now + PLAN_TTL_SECS + 1, &ids, &env).is_err());
    }

    #[test]
    fn duplicate_survivor_rules_are_enforced() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let folder = home.join("Downloads");
        fs::create_dir_all(&folder).unwrap();
        let a = folder.join("a.txt");
        let b = folder.join("b.txt");
        fs::write(&a, b"same").unwrap();
        fs::write(&b, b"same").unwrap();
        let cands = vec![
            dup_candidate(&a, &folder, home, "dup-x", true),
            dup_candidate(&b, &folder, home, "dup-x", false),
        ];
        let now = 1_800_000_000u64;
        let plan = make_plan_with_candidates(cands, now);
        let env = test_env(home);

        // Selecting the survivor is blocked.
        let p = get_plan_preview(&plan, now, &["c_test_1".to_string()], &env).unwrap();
        assert!(!p.executable);
        assert!(p.command.is_empty());
        // Selecting both (all members) is blocked.
        let p = get_plan_preview(
            &plan,
            now,
            &["c_test_1".to_string(), "c_test_2".to_string()],
            &env,
        )
        .unwrap();
        assert!(!p.executable);
        // Selecting only the duplicate copy is allowed.
        let p = get_plan_preview(&plan, now, &["c_test_2".to_string()], &env).unwrap();
        assert!(p.executable);
        assert_eq!(p.trashable_count, 1);
    }

    #[test]
    fn symlink_and_changed_inode_are_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let folder = home.join("Downloads");
        fs::create_dir_all(&folder).unwrap();
        let a = folder.join("a.txt");
        let b = folder.join("b.txt");
        fs::write(&a, b"same").unwrap();
        fs::write(&b, b"same").unwrap();
        let cands = vec![
            dup_candidate(&a, &folder, home, "dup-x", true),
            dup_candidate(&b, &folder, home, "dup-x", false),
        ];
        let now = 1_800_000_000u64;
        let mut plan = make_plan_with_candidates(cands, now);
        let env = test_env(home);

        // Replace b.txt with a new inode (TOCTOU simulation).
        fs::remove_file(&b).unwrap();
        fs::write(&b, b"same").unwrap();
        let backend = RecordingBackend {
            seen: RefCell::new(Vec::new()),
        };
        let report = execute_plan_with(
            &mut plan,
            now,
            &["c_test_2".to_string()],
            &env,
            &backend,
        )
        .unwrap();
        assert_eq!(report.trashed_count, 0);
        assert_eq!(report.skipped_count, 1);
        assert!(report.results[0].status == "skipped");
        assert!(backend.seen.borrow().is_empty());
    }

    #[test]
    fn open_browser_cache_is_skipped_at_execution() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let cache = home.join("Library/Caches/Microsoft Edge/Default/Cache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("data_0"), b"cache bytes").unwrap();
        let snap = snapshot(&cache).unwrap();
        let cand = Candidate {
            view: CandidateView {
                id: String::new(),
                category: Category::Caches,
                group_key: "cache-edge".into(),
                title: I18n::new("کش Edge", "Edge cache"),
                subtitle: I18n::new("test", "test"),
                path: display_path(&cache, home),
                size_bytes: 11,
                is_dir: true,
                action: CleanupAction::Trash,
                badge: Badge::Safe,
                selected_by_default: true,
                selectable: true,
                is_survivor: false,
                immutable: false,
                note: None,
                warning: None,
                app_name: Some("Edge".into()),
            },
            path: cache.clone(),
            dev: snap.dev,
            ino: snap.ino,
            policy: Some(TrashPolicy::BrowserCache {
                browser: BrowserKind::Edge,
            }),
            allowed_root: cache.clone(),
            duplicate_group: None,
        };
        let now = 1_800_000_000u64;
        let mut plan = make_plan_with_candidates(vec![cand], now);
        let mut env = test_env(home);
        env.running_browsers.insert("com.microsoft.edgemac".to_string());

        let preview = get_plan_preview(&plan, now, &["c_test_1".to_string()], &env).unwrap();
        assert!(preview.executable);
        assert!(preview
            .warnings
            .iter()
            .any(|w| w.en.contains("Edge is currently open")));

        let backend = RecordingBackend {
            seen: RefCell::new(Vec::new()),
        };
        let report =
            execute_plan_with(&mut plan, now, &["c_test_1".to_string()], &env, &backend).unwrap();
        assert_eq!(report.trashed_count, 0);
        assert_eq!(report.skipped_count, 1);
        assert!(backend.seen.borrow().is_empty());
    }

    #[test]
    fn empty_trash_requires_explicit_confirmation() {
        let tmp = tempfile::tempdir().unwrap();
        let env = test_env(tmp.path());
        assert!(empty_trash_report(&env, false).is_err());
    }

    #[test]
    fn scan_mac_assigns_opaque_ids_and_builds_plan() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let cache = home.join("Library/Caches/Microsoft Edge/Default/Cache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("blob"), vec![1u8; 1024]).unwrap();

        let env = test_env(home);
        let now = 1_800_000_000u64;
        let (plan, report) = create_plan_from_scan(&env, now);
        assert!(report.plan_id.starts_with("plan_"));
        assert!(!plan.candidates.is_empty());
        let edge = report
            .candidates
            .iter()
            .find(|c| c.group_key == "cache-edge")
            .expect("edge cache candidate");
        assert!(edge.id.starts_with("c_"));
        assert!(!edge.id.contains("Library"));
        assert_eq!(edge.action, CleanupAction::Trash);
        assert!(edge.selected_by_default);
        assert_eq!(edge.category, Category::Caches);
        assert!(report.totals.caches_bytes >= 1024);
    }

    #[test]
    fn reopen_scanner_skips_open_browser_with_notice() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let cache = home.join("Library/Caches/Microsoft Edge/Default/Cache");
        fs::create_dir_all(&cache).unwrap();
        fs::write(cache.join("blob"), vec![1u8; 10]).unwrap();

        let mut env = test_env(home);
        env.running_browsers.insert("com.microsoft.edgemac".to_string());
        let (plan, report) = create_plan_from_scan(&env, 1_800_000_000);
        assert!(plan
            .candidates
            .values()
            .all(|c| c.view.group_key != "cache-edge"));
        assert!(report.notices.iter().any(|n| n.id.starts_with("browser-open")));
    }

    #[test]
    fn locked_candidates_are_review_only() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let shared = home.join("Shared");
        let relocated = shared.join("Previously Relocated Items 1");
        fs::create_dir_all(&relocated).unwrap();
        fs::write(relocated.join("x"), b"data").unwrap();

        let env = test_env(home);
        let (plan, _report) = create_plan_from_scan(&env, 1_800_000_000);
        let locked = plan
            .candidates
            .values()
            .find(|c| c.view.group_key == "protected-relocated")
            .expect("relocated candidate");
        assert_eq!(locked.view.action, CleanupAction::ReviewOnly);
        assert!(!locked.view.selectable);
        assert_eq!(locked.view.category, Category::Protected);
    }

    #[test]
    fn parallel_vm_is_reminder_only() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let pvm = home.join("Parallels/Windows 11.pvm");
        fs::create_dir_all(&pvm).unwrap();
        fs::write(pvm.join("disk.hdd"), vec![0u8; 2048]).unwrap();

        let env = test_env(home);
        let (plan, _report) = create_plan_from_scan(&env, 1_800_000_000);
        let vm = plan
            .candidates
            .values()
            .find(|c| c.view.group_key == "protected-parallels")
            .expect("parallels reminder");
        assert_eq!(vm.view.action, CleanupAction::ReminderOnly);
        assert!(!vm.view.selectable);
        let note = vm.view.note.as_ref().unwrap().fa.clone();
        assert!(note.contains("Reclaim Space"));
    }

    #[test]
    fn unused_atomic_usize_reference() {
        // Keep the test module free of warnings for the AtomicUsize import.
        static N: AtomicUsize = AtomicUsize::new(0);
        assert_eq!(N.load(Ordering::Relaxed), 0);
    }
}

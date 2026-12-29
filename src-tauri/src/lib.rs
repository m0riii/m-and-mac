//! Tauri v2 command layer for m&mac.
//!
//! Rust owns every scan result and every filesystem action. The WebView only
//! receives opaque candidate IDs and sanitized display data; there is NO
//! generic `delete(path)` or `trash(path)` command exposed to JavaScript.

use mmac_core::disk::current_disk_info;
use mmac_core::scanner::CoreEnv;
use mmac_core::session::{
    create_plan_from_scan, empty_trash_report, execute_plan_with, reveal_candidate_in_plan,
    scan_duplicates_into_plan, Plan, SystemTrash,
};
use mmac_core::time::now_unix;
use mmac_core::{AppError, AppInfo, DiskInfo, EmptyTrashReport, ExecutionReport, PlanPreview, ScanReport};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
struct Engine {
    plan: Option<Plan>,
}

#[derive(Clone)]
struct EngineState(Arc<Mutex<Engine>>);

fn lock_err() -> AppError {
    AppError::new(
        "خطای داخلی در قفل موتور ایمنی",
        "Internal error locking the safety engine",
    )
}

fn bg_err() -> AppError {
    AppError::new(
        "خطای داخلی در اجرای پس‌زمینه",
        "Internal background task error",
    )
}

fn plan_id_mismatch() -> AppError {
    AppError::new(
        "این نقشه معتبر نیست یا منقضی شده است؛ لطفاً دوباره اسکن کنید",
        "This plan is not valid or has expired; please scan again",
    )
}

/// Scan the machine. Returns sanitized summary + opaque candidate IDs + plan_id.
#[tauri::command]
async fn scan_mac(state: State<'_, EngineState>) -> Result<ScanReport, AppError> {
    let engine = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<ScanReport, AppError> {
        let env = CoreEnv::for_current_user();
        let now = now_unix();
        let (plan, report) = create_plan_from_scan(&env, now);
        let mut guard = engine.0.lock().map_err(|_| lock_err())?;
        guard.plan = Some(plan);
        Ok(report)
    })
    .await
    .map_err(|_| bg_err())?
}

/// Pick a folder (duplicate scan target) with the native dialog from Rust.
#[tauri::command]
async fn pick_folder(app: AppHandle) -> Result<Option<String>, AppError> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |path| {
        let _ = tx.send(path);
    });
    let folder = rx.await.ok().flatten();
    Ok(folder.and_then(|p| p.as_path().map(|x| x.to_string_lossy().to_string())))
}

/// Scan duplicate files inside a user-picked folder (adds candidates to plan).
#[tauri::command]
async fn scan_duplicates(
    plan_id: String,
    folder: String,
    state: State<'_, EngineState>,
) -> Result<ScanReport, AppError> {
    let engine = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<ScanReport, AppError> {
        let env = CoreEnv::for_current_user();
        let now = now_unix();
        let mut guard = engine.0.lock().map_err(|_| lock_err())?;
        let plan = guard.plan.as_mut().ok_or_else(plan_id_mismatch)?;
        if plan.plan_id != plan_id {
            return Err(plan_id_mismatch());
        }
        scan_duplicates_into_plan(plan, Path::new(&folder), &env, now)
    })
    .await
    .map_err(|_| bg_err())?
}

/// Exact validated preview for the selected candidate IDs.
#[tauri::command]
async fn get_plan_preview(
    plan_id: String,
    candidate_ids: Vec<String>,
    state: State<'_, EngineState>,
) -> Result<PlanPreview, AppError> {
    let engine = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<PlanPreview, AppError> {
        let env = CoreEnv::for_current_user();
        let now = now_unix();
        let guard = engine.0.lock().map_err(|_| lock_err())?;
        let plan = guard.plan.as_ref().ok_or_else(plan_id_mismatch)?;
        if plan.plan_id != plan_id {
            return Err(plan_id_mismatch());
        }
        mmac_core::session::get_plan_preview(plan, now, &candidate_ids, &env)
    })
    .await
    .map_err(|_| bg_err())?
}

/// Revalidate and move the selected items to Trash (single-use plan).
#[tauri::command]
async fn execute_plan(
    plan_id: String,
    candidate_ids: Vec<String>,
    state: State<'_, EngineState>,
) -> Result<ExecutionReport, AppError> {
    let engine = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<ExecutionReport, AppError> {
        let env = CoreEnv::for_current_user();
        let now = now_unix();
        let mut guard = engine.0.lock().map_err(|_| lock_err())?;
        let plan = guard.plan.as_mut().ok_or_else(plan_id_mismatch)?;
        if plan.plan_id != plan_id {
            return Err(plan_id_mismatch());
        }
        let backend = SystemTrash;
        execute_plan_with(plan, now, &candidate_ids, &env, &backend)
    })
    .await
    .map_err(|_| bg_err())?
}

/// Reveal one candidate in Finder (Rust looks up the path by opaque ID).
#[tauri::command]
async fn reveal_in_finder(
    candidate_id: String,
    state: State<'_, EngineState>,
) -> Result<String, AppError> {
    let engine = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<String, AppError> {
        let env = CoreEnv::for_current_user();
        let guard = engine.0.lock().map_err(|_| lock_err())?;
        let plan = guard.plan.as_ref().ok_or_else(plan_id_mismatch)?;
        reveal_candidate_in_plan(plan, &candidate_id, &env)
    })
    .await
    .map_err(|_| bg_err())?
}

/// Separate, explicitly confirmed Empty Trash action.
#[tauri::command]
async fn empty_trash_confirmed(confirm: bool) -> Result<EmptyTrashReport, AppError> {
    tauri::async_runtime::spawn_blocking(move || -> Result<EmptyTrashReport, AppError> {
        let env = CoreEnv::for_current_user();
        empty_trash_report(&env, confirm)
    })
    .await
    .map_err(|_| bg_err())?
}

/// Disk info via statfs + read-only Time Machine snapshot summary.
#[tauri::command]
async fn get_disk_info() -> Result<DiskInfo, AppError> {
    tauri::async_runtime::spawn_blocking(move || -> Result<DiskInfo, AppError> {
        let env = CoreEnv::for_current_user();
        Ok(current_disk_info(&env.home))
    })
    .await
    .map_err(|_| bg_err())?
}

#[tauri::command]
fn get_app_info(app: AppHandle) -> AppInfo {
    let home_dir = app
        .path()
        .home_dir()
        .ok()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    AppInfo {
        name: "m&mac".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        platform: std::env::consts::OS.to_string(),
        home_dir,
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(EngineState(Arc::new(Mutex::new(Engine::default()))))
        .invoke_handler(tauri::generate_handler![
            scan_mac,
            pick_folder,
            scan_duplicates,
            get_plan_preview,
            execute_plan,
            reveal_in_finder,
            empty_trash_confirmed,
            get_disk_info,
            get_app_info
        ])
        .run(tauri::generate_context!())
        .expect("error while running m&mac");
}

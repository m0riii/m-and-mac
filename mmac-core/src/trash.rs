//! Native macOS Trash API + local recovery journal.
//!
//! There is NO `rm -rf`, NO `mv ~/.Trash`, and NO fallback to permanent
//! deletion. On macOS items are handed to `NSFileManager`'s
//! `trashItemAtURL:resultingItemURL:error:`, which preserves Finder's
//! "Put Back" behavior and collision handling.

use crate::text::AppError;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub fn journal_path(home: &Path) -> PathBuf {
    home.join("Library")
        .join("Application Support")
        .join("m-and-mac")
        .join("journal.json")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    pub timestamp: String,
    pub unix_secs: u64,
    pub plan_id: String,
    pub original_path: String,
    pub trash_path: String,
    pub size_bytes: u64,
}

/// Append one recovery entry to `~/Library/Application Support/m-and-mac/journal.json`
/// atomically (write temp file + rename).
pub fn append_journal(home: &Path, entry: JournalEntry) -> Result<PathBuf, AppError> {
    let path = journal_path(home);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut entries: Vec<JournalEntry> = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|_| {
            // Preserve a corrupt journal before starting fresh.
            let backup = path.with_extension("corrupt.json");
            let _ = std::fs::copy(&path, backup);
            Vec::new()
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e.into()),
    };
    entries.push(entry);
    let json = serde_json::to_vec_pretty(&entries)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(&tmp, &path)?;
    Ok(path)
}

#[cfg(target_os = "macos")]
pub fn trash_item(path: &Path) -> Result<Option<PathBuf>, AppError> {
    use objc2_foundation::{NSFileManager, NSString, NSURL};

    let Some(s) = path.to_str() else {
        return Err(AppError::new(
            "مسیر UTF-8 نیست؛ برای انتقال به Trash رد شد",
            "Path is not valid UTF-8; rejected for Trash",
        ));
    };
    let ns_path = NSString::from_str(s);
    let url = NSURL::fileURLWithPath(&ns_path);
    let fm = NSFileManager::defaultManager();
    let mut resulting = None;
    match fm.trashItemAtURL_resultingItemURL_error(&url, Some(&mut resulting)) {
        Ok(()) => Ok(resulting
            .and_then(|u| u.path())
            .map(|p| PathBuf::from(p.to_string()))),
        Err(err) => {
            let detail = err.localizedDescription().to_string();
            let code = err.code();
            Err(AppError::new(
                format!("انتقال به Trash ناموفق بود (کد {code}): {detail}"),
                format!("Move to Trash failed (code {code}): {detail}"),
            ))
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn trash_item(_path: &Path) -> Result<Option<PathBuf>, AppError> {
    Err(AppError::new(
        "انتقال به Trash فقط در macOS در دسترس است (اینجا فقط تست ایمنی اجرا می‌شود)",
        "Move to Trash is only available on macOS (this is a safety-test build)",
    ))
}

/// Reveal an item in Finder using `open -R` (no shell, no AppleScript).
#[cfg(target_os = "macos")]
pub fn reveal_in_finder(path: &Path) -> Result<(), AppError> {
    let status = std::process::Command::new("/usr/bin/open")
        .arg("-R")
        .arg(path)
        .status()
        .map_err(|e| {
            AppError::new(
                format!("اجرای open ناموفق بود: {e}"),
                format!("Could not run open: {e}"),
            )
        })?;
    if status.success() {
        Ok(())
    } else {
        Err(AppError::new(
            "نمایش در Finder ناموفق بود",
            "Reveal in Finder failed",
        ))
    }
}

#[cfg(not(target_os = "macos"))]
pub fn reveal_in_finder(_path: &Path) -> Result<(), AppError> {
    Err(AppError::new(
        "نمایش در Finder فقط در macOS در دسترس است",
        "Reveal in Finder is only available on macOS",
    ))
}

/// Native Finder "Empty Trash". This is a separate, explicitly confirmed
/// action; the app itself never permanently deletes files.
#[cfg(target_os = "macos")]
pub fn empty_trash() -> Result<(), AppError> {
    let out = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", r#"tell application "Finder" to empty trash"#])
        .output()
        .map_err(|e| {
            AppError::new(
                format!("اجرای osascript ناموفق بود: {e}"),
                format!("Could not run osascript: {e}"),
            )
        })?;
    if out.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(AppError::new(
            format!(
                "خالی‌کردن Trash از طریق Finder ناموفق بود: {stderr} — اگر macOS اجازهٔ کنترل Finder را نداد، روی آیکون Trash در Dock کلیک راست کنید و Empty Trash را بزنید."
            ),
            format!(
                "Emptying Trash via Finder failed: {stderr} — if macOS denied Finder automation, right-click the Trash icon in the Dock and choose Empty Trash."
            ),
        ))
    }
}

#[cfg(not(target_os = "macos"))]
pub fn empty_trash() -> Result<(), AppError> {
    Err(AppError::new(
        "خالی‌کردن Trash فقط در macOS در دسترس است",
        "Emptying Trash is only available on macOS",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_appends_and_roundtrips() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let p = append_journal(
            home,
            JournalEntry {
                timestamp: "2026-12-29T10:00:00Z".into(),
                unix_secs: 1_798_538_400,
                plan_id: "plan-1".into(),
                original_path: "/Users/mori/Downloads/a.txt".into(),
                trash_path: "/Users/mori/.Trash/a.txt".into(),
                size_bytes: 42,
            },
        )
        .unwrap();
        append_journal(
            home,
            JournalEntry {
                timestamp: "2026-12-29T10:01:00Z".into(),
                unix_secs: 1_798_538_460,
                plan_id: "plan-1".into(),
                original_path: "/Users/mori/Downloads/b.txt".into(),
                trash_path: "/Users/mori/.Trash/b.txt".into(),
                size_bytes: 7,
            },
        )
        .unwrap();
        assert!(p.ends_with("Library/Application Support/m-and-mac/journal.json"));
        let entries: Vec<JournalEntry> =
            serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].original_path, "/Users/mori/Downloads/a.txt");
        assert_eq!(entries[1].size_bytes, 7);
    }

    #[test]
    fn corrupt_journal_is_backed_up_not_lost() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let path = journal_path(home);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"{not valid json").unwrap();
        append_journal(
            home,
            JournalEntry {
                timestamp: "t".into(),
                unix_secs: 1,
                plan_id: "p".into(),
                original_path: "/a".into(),
                trash_path: "/b".into(),
                size_bytes: 1,
            },
        )
        .unwrap();
        assert!(path.with_extension("corrupt.json").exists());
        let entries: Vec<JournalEntry> = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(entries.len(), 1);
    }
}

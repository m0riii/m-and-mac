//! Disk usage via `statfs` + read-only Time Machine snapshot summary.

use crate::models::DiskInfo;
#[cfg(target_os = "macos")]
use crate::text::I18n;
use std::path::Path;

#[cfg(unix)]
pub fn disk_info_for(mount_point: &Path) -> DiskInfo {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let mut info = DiskInfo::default();
    let Ok(cpath) = CString::new(mount_point.as_os_str().as_bytes()) else {
        return info;
    };
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statfs(cpath.as_ptr(), &mut st) };
    if rc != 0 {
        return info;
    }
    let bsize = st.f_bsize as u64;
    let total = (st.f_blocks as u64).saturating_mul(bsize);
    let free = (st.f_bavail as u64).saturating_mul(bsize);
    let used = total.saturating_sub(free);
    let free_percent = if total > 0 {
        (free as f64 / total as f64) * 100.0
    } else {
        0.0
    };
    info = DiskInfo {
        total_bytes: total,
        free_bytes: free,
        used_bytes: used,
        free_percent,
        mount_point: "/".to_string(),
        snapshots_count: 0,
        snapshots_note: None,
        available: true,
        platform: if cfg!(target_os = "macos") {
            "macos".to_string()
        } else {
            "other".to_string()
        },
    };

    #[cfg(target_os = "macos")]
    {
        let (count, latest) = local_snapshots();
        info.snapshots_count = count;
        if count > 0 {
            let latest_fa = latest
                .as_ref()
                .map(|d| format!(" (آخرین: {d})"))
                .unwrap_or_default();
            let latest_en = latest
                .as_ref()
                .map(|d| format!(" (latest: {d})"))
                .unwrap_or_default();
            info.snapshots_note = Some(I18n::new(
                format!(
                    "{count} اسنپ‌شات Time Machine محلی روی این دیسک هست{latest_fa}؛ تا وقتی حذف نشوند ممکن است فضای آزادشده واقعاً آزاد نشود. (m&mac اسنپ‌شات‌ها را حذف نمی‌کند)"
                ),
                format!(
                    "{count} local Time Machine snapshot(s) exist{latest_en}; freed space may not actually be reclaimed until they are removed. (m&mac never deletes snapshots)"
                ),
            ));
        }
    }

    info
}

#[cfg(not(unix))]
pub fn disk_info_for(_mount_point: &Path) -> DiskInfo {
    DiskInfo::default()
}

/// Read-only summary of local Time Machine snapshots via `tmutil listlocalsnapshots /`.
#[cfg(target_os = "macos")]
fn local_snapshots() -> (u32, Option<String>) {
    let output = std::process::Command::new("/usr/bin/tmutil")
        .args(["listlocalsnapshots", "/"])
        .output();
    match output {
        Ok(out) if out.status.success() => {
            let text = String::from_utf8_lossy(&out.stdout);
            let lines: Vec<&str> = text
                .lines()
                .map(|l| l.trim())
                .filter(|l| l.contains("com.apple.TimeMachine"))
                .collect();
            let count = lines.len() as u32;
            let latest = lines.last().map(|l| {
                // "com.apple.TimeMachine.2026-12-29-103000.local@GMT-..." -> readable date
                let raw = l
                    .trim_start_matches("com.apple.TimeMachine.")
                    .split('@')
                    .next()
                    .unwrap_or(l);
                let clean = raw.trim_end_matches(".local");
                format!("\u{2066}{clean}\u{2069}")
            });
            (count, latest)
        }
        _ => (0, None),
    }
}

pub fn current_disk_info(home: &Path) -> DiskInfo {
    disk_info_for(home)
}

pub fn free_bytes(home: &Path) -> u64 {
    disk_info_for(home).free_bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disk_info_reports_positive_total() {
        let info = disk_info_for(Path::new("/"));
        assert!(info.available);
        assert!(info.total_bytes > 0);
        assert!(info.free_bytes <= info.total_bytes);
    }
}

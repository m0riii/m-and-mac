//! Filesystem metadata helpers (never follow symlinks).

use crate::paths::{is_atomic_bundle_name, is_immutable_flags};
use std::fs::Metadata;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Snap {
    pub dev: u64,
    pub ino: u64,
    pub is_dir: bool,
    pub is_file: bool,
    pub is_symlink: bool,
    pub size: u64,
    pub flags: u32,
    pub nlink: u64,
    pub mtime: i64,
    pub uid: u32,
}

#[cfg(unix)]
fn meta_flags(md: &Metadata) -> u32 {
    #[cfg(target_os = "macos")]
    {
        use std::os::macos::fs::MetadataExt;
        md.st_flags()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = md;
        0
    }
}

#[cfg(unix)]
pub fn snapshot(path: &Path) -> std::io::Result<Snap> {
    use std::os::unix::fs::MetadataExt;
    let md = std::fs::symlink_metadata(path)?;
    let ft = md.file_type();
    Ok(Snap {
        dev: md.dev(),
        ino: md.ino(),
        is_dir: ft.is_dir(),
        is_file: ft.is_file(),
        is_symlink: ft.is_symlink(),
        size: md.size(),
        flags: meta_flags(&md),
        nlink: md.nlink(),
        mtime: md.mtime(),
        uid: md.uid(),
    })
}

#[cfg(not(unix))]
pub fn snapshot(path: &Path) -> std::io::Result<Snap> {
    let md = std::fs::symlink_metadata(path)?;
    let ft = md.file_type();
    Ok(Snap {
        dev: 0,
        ino: 0,
        is_dir: ft.is_dir(),
        is_file: ft.is_file(),
        is_symlink: ft.is_symlink(),
        size: md.len(),
        flags: 0,
        nlink: 1,
        mtime: 0,
        uid: 0,
    })
}

pub fn is_immutable(snap: &Snap) -> bool {
    is_immutable_flags(snap.flags)
}

/// Recursively sum file sizes without following symlinks and without
/// descending into atomic bundles (`.app`, `.photoslibrary`, `.pvm`, …).
/// Unreadable entries are ignored; directories are counted by file content.
pub fn dir_size(path: &Path) -> u64 {
    let mut total: u64 = 0;
    let mut stack: Vec<std::path::PathBuf> = vec![path.to_path_buf()];
    // Hard cap protects against pathological trees / symlink loops.
    let mut visited: u32 = 0;
    while let Some(cur) = stack.pop() {
        visited += 1;
        if visited > 500_000 {
            break;
        }
        let Ok(md) = std::fs::symlink_metadata(&cur) else {
            continue;
        };
        if md.file_type().is_symlink() {
            continue;
        }
        if md.file_type().is_file() {
            total = total.saturating_add(md.len());
            continue;
        }
        if !md.file_type().is_dir() {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&cur) else {
            continue;
        };
        for entry in rd.flatten() {
            let child = entry.path();
            if let Some(name) = child.file_name().and_then(|n| n.to_str()) {
                if is_atomic_bundle_name(name) {
                    continue;
                }
            }
            stack.push(child);
        }
    }
    total
}

/// Count regular files inside a directory (no symlink following).
pub fn count_files(path: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(path) else {
        return 0;
    };
    let mut n = 0u64;
    for entry in rd.flatten() {
        if let Ok(md) = std::fs::symlink_metadata(entry.path()) {
            if md.file_type().is_file() {
                n += 1;
            }
        }
    }
    n
}

//! Duplicate finder: Size -> Partial BLAKE3 -> Full BLAKE3 -> Byte-for-byte.
//!
//! Safety rules:
//! - Skip hardlinks (`st_nlink > 1`), iCloud dataless stubs (`SF_DATALESS`),
//!   immutable files (`uchg`/`schg`), symlinks, and non-UTF-8 paths.
//! - Prune atomic bundles (`.app`, `.photoslibrary`, `.pvm`, …) everywhere.
//! - Always keep at least one verified unselected survivor per group.

use crate::meta::{is_immutable, snapshot};
use crate::models::*;
use crate::paths::*;
use crate::quoting::validate_path_str;
use crate::scanner::{display_path, CoreEnv};
use crate::text::I18n;
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const PARTIAL_CHUNK: usize = 64 * 1024;
const FULL_CHUNK: usize = 64 * 1024;

#[derive(Clone, Debug)]
struct FileEntry {
    path: PathBuf,
    dev: u64,
    ino: u64,
    size: u64,
    mtime: i64,
}

pub struct DuplicatesResult {
    pub candidates: Vec<Candidate>,
    pub notices: Vec<Notice>,
    pub scanned_files: u64,
    pub scanned_bytes: u64,
    pub duplicate_groups: u32,
}

#[derive(Default)]
struct DupCounters {
    hardlinks: u32,
    dataless: u32,
    immutable: u32,
    unreadable: u32,
    invalid_paths: u32,
    bundles: u32,
    notice_seq: u32,
}

impl DupCounters {
    fn next_id(&mut self, prefix: &str) -> String {
        self.notice_seq += 1;
        format!("{prefix}-{}", self.notice_seq)
    }
}

fn read_fill(f: &mut File, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut total = 0usize;
    while total < buf.len() {
        let n = f.read(&mut buf[total..])?;
        if n == 0 {
            break;
        }
        total += n;
    }
    Ok(total)
}

fn partial_hash(path: &Path, size: u64) -> std::io::Result<[u8; 32]> {
    let mut f = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; PARTIAL_CHUNK];
    let first_len = std::cmp::min(size, PARTIAL_CHUNK as u64) as usize;
    let mut read_total = 0usize;
    while read_total < first_len {
        let n = f.read(&mut buf[..first_len - read_total])?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        read_total += n;
    }
    if size > PARTIAL_CHUNK as u64 {
        let tail_start = size - PARTIAL_CHUNK as u64;
        f.seek(SeekFrom::Start(tail_start))?;
        let mut read_tail = 0usize;
        while read_tail < PARTIAL_CHUNK {
            let n = f.read(&mut buf[..PARTIAL_CHUNK - read_tail])?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            read_tail += n;
        }
    }
    Ok(*hasher.finalize().as_bytes())
}

fn full_hash(path: &Path) -> std::io::Result<[u8; 32]> {
    let mut f = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; FULL_CHUNK];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(*hasher.finalize().as_bytes())
}

/// Byte-for-byte comparison, independent of hash collisions.
fn files_equal(a: &Path, b: &Path) -> std::io::Result<bool> {
    let mut fa = File::open(a)?;
    let mut fb = File::open(b)?;
    let mut ba = vec![0u8; FULL_CHUNK];
    let mut bb = vec![0u8; FULL_CHUNK];
    loop {
        let na = read_fill(&mut fa, &mut ba)?;
        let nb = read_fill(&mut fb, &mut bb)?;
        if na != nb {
            return Ok(false);
        }
        if na == 0 {
            return Ok(true);
        }
        if ba[..na] != bb[..nb] {
            return Ok(false);
        }
    }
}

fn walk_files(root: &Path, counters: &mut DupCounters, out: &mut Vec<FileEntry>) {
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    let mut visited: u64 = 0;
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            counters.unreadable += 1;
            continue;
        };
        for entry in rd.flatten() {
            visited += 1;
            if visited > 1_500_000 {
                return;
            }
            let path = entry.path();
            let Ok(snap) = snapshot(&path) else {
                counters.unreadable += 1;
                continue;
            };
            if snap.is_symlink {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                counters.invalid_paths += 1;
                continue;
            };
            if snap.is_dir {
                if is_atomic_bundle_name(name) {
                    counters.bundles += 1;
                    continue;
                }
                stack.push(path);
                continue;
            }
            if !snap.is_file {
                continue;
            }
            if is_dataless_flags(snap.flags) {
                counters.dataless += 1;
                continue;
            }
            if snap.nlink > 1 {
                counters.hardlinks += 1;
                continue;
            }
            if is_immutable(&snap) {
                counters.immutable += 1;
                continue;
            }
            if snap.size == 0 {
                // Empty files are not worth deduplicating.
                continue;
            }
            let Some(s) = path.to_str() else {
                counters.invalid_paths += 1;
                continue;
            };
            if validate_path_str(s).is_err() {
                counters.invalid_paths += 1;
                continue;
            }
            if path_has_protected_root(&path, root) {
                // Defensive: never include anything inside an atomic bundle path.
                counters.bundles += 1;
                continue;
            }
            out.push(FileEntry {
                path,
                dev: snap.dev,
                ino: snap.ino,
                size: snap.size,
                mtime: snap.mtime,
            });
        }
    }
}

fn path_has_protected_root(path: &Path, root: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(root) else {
        return true;
    };
    rel.components().any(|c| match c {
        std::path::Component::Normal(os) => os
            .to_str()
            .map(is_atomic_bundle_name)
            .unwrap_or(false),
        _ => true,
    })
}

pub fn scan_duplicates(root: &Path, env: &CoreEnv) -> Result<DuplicatesResult, crate::AppError> {
    validate_duplicate_root(root, &env.home, &env.volumes_root)?;
    let md = std::fs::symlink_metadata(root)?;
    if md.file_type().is_symlink() || !md.is_dir() {
        return Err(crate::AppError::new(
            "پوشهٔ انتخاب‌شده باید یک پوشهٔ واقعی باشد (لینک نمادین مجاز نیست)",
            "The selected folder must be a real directory (symlinks are rejected)",
        ));
    }

    let mut counters = DupCounters::default();
    let mut files: Vec<FileEntry> = Vec::new();
    walk_files(root, &mut counters, &mut files);

    let scanned_files = files.len() as u64;
    let scanned_bytes: u64 = files.iter().map(|f| f.size).sum();

    // Stage 1: size.
    let mut by_size: BTreeMap<u64, Vec<FileEntry>> = BTreeMap::new();
    for f in files {
        by_size.entry(f.size).or_default().push(f);
    }

    let mut candidates: Vec<Candidate> = Vec::new();
    let mut duplicate_groups: u32 = 0;

    for (size, entries) in by_size {
        if entries.len() < 2 {
            continue;
        }

        // Stage 2: partial BLAKE3.
        let mut by_partial: HashMap<[u8; 32], Vec<FileEntry>> = HashMap::new();
        for e in entries {
            match partial_hash(&e.path, size) {
                Ok(h) => by_partial.entry(h).or_default().push(e),
                Err(_) => counters.unreadable += 1,
            }
        }

        for (_ph, pgroup) in by_partial {
            if pgroup.len() < 2 {
                continue;
            }
            // Stage 3: full BLAKE3.
            let mut by_full: HashMap<[u8; 32], Vec<FileEntry>> = HashMap::new();
            for e in pgroup {
                match full_hash(&e.path) {
                    Ok(h) => by_full.entry(h).or_default().push(e),
                    Err(_) => counters.unreadable += 1,
                }
            }

            for (full, fgroup) in by_full {
                if fgroup.len() < 2 {
                    continue;
                }
                // Stage 4: byte-for-byte comparison (handles hash collisions).
                let mut classes: Vec<Vec<FileEntry>> = Vec::new();
                for e in fgroup {
                    let mut placed = false;
                    let mut failed_read = false;
                    for class in classes.iter_mut() {
                        match files_equal(&e.path, &class[0].path) {
                            Ok(true) => {
                                class.push(e.clone());
                                placed = true;
                                break;
                            }
                            Ok(false) => {}
                            Err(_) => {
                                failed_read = true;
                                break;
                            }
                        }
                    }
                    if failed_read {
                        counters.unreadable += 1;
                    } else if !placed {
                        classes.push(vec![e]);
                    }
                }

                let hash_hex = blake3::Hash::from_bytes(full).to_hex().to_string();
                for (class_idx, mut class) in classes.into_iter().enumerate() {
                    if class.len() < 2 {
                        continue;
                    }
                    duplicate_groups += 1;
                    // Deterministic order: oldest first (original survivor), then APFS key.
                    class.sort_by(|a, b| {
                        a.mtime
                            .cmp(&b.mtime)
                            .then_with(|| apfs_key(&a.path).cmp(&apfs_key(&b.path)))
                            .then_with(|| a.path.cmp(&b.path))
                    });
                    let group_key = format!("dup-{}-{}", &hash_hex[..12], class_idx);
                    let total_copies = class.len();
                    for (idx, e) in class.into_iter().enumerate() {
                        let is_survivor = idx == 0;
                        let file_name = e
                            .path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("file")
                            .to_string();
                        let (action, badge, selectable, selected, subtitle, note) = if is_survivor {
                            (
                                CleanupAction::ReviewOnly,
                                Badge::Survivor,
                                false,
                                false,
                                I18n::new(
                                    format!("{} نسخهٔ یکسان — نسخهٔ اصلی نگه داشته می‌شود", total_copies),
                                    format!("{total_copies} identical copies — original is kept"),
                                ),
                                I18n::new(
                                    "حداقل یک نسخه از هر گروه باید باقی بماند؛ m&mac نسخهٔ اصلی را محافظت می‌کند.",
                                    "At least one copy per group must remain; m&mac protects the original survivor.",
                                ),
                            )
                        } else {
                            (
                                CleanupAction::Trash,
                                Badge::Safe,
                                true,
                                true,
                                I18n::new(
                                    format!("تکراری — {} نسخهٔ یکسان (تأیید بایت‌به‌بایت)", total_copies),
                                    format!("Duplicate — {total_copies} identical copies (verified byte-for-byte)"),
                                ),
                                I18n::new(
                                    "با BLAKE3 و مقایسهٔ بایت‌به‌بایت تأیید شده است",
                                    "Verified with BLAKE3 and a byte-for-byte comparison",
                                ),
                            )
                        };
                        let view = CandidateView {
                            id: String::new(),
                            category: Category::Duplicates,
                            group_key: group_key.clone(),
                            title: I18n::new(file_name.clone(), file_name),
                            subtitle,
                            path: display_path(&e.path, &env.home),
                            size_bytes: e.size,
                            is_dir: false,
                            action,
                            badge,
                            selected_by_default: selected,
                            selectable,
                            is_survivor,
                            immutable: false,
                            note: Some(note),
                            warning: None,
                            app_name: None,
                        };
                        candidates.push(Candidate {
                            view,
                            path: e.path.clone(),
                            dev: e.dev,
                            ino: e.ino,
                            policy: if is_survivor {
                                Some(TrashPolicy::DuplicateFile)
                            } else {
                                Some(TrashPolicy::DuplicateFile)
                            },
                            allowed_root: root.to_path_buf(),
                            duplicate_group: Some(group_key.clone()),
                        });
                    }
                }
            }
        }
    }

    let mut notices: Vec<Notice> = Vec::new();
    if counters.hardlinks > 0 {
        notices.push(Notice::skipped(
            counters.next_id("hardlinks"),
            format!(
                "{} فایل با لینک سخت (hardlink) نادیده گرفته شد — حذف‌شان فضایی آزاد نمی‌کرد.",
                counters.hardlinks
            ),
            format!(
                "{} hardlinked file(s) were ignored — deleting them would not free space.",
                counters.hardlinks
            ),
        ));
    }
    if counters.dataless > 0 {
        notices.push(Notice::skipped(
            counters.next_id("icloud"),
            format!(
                "{} فایل iCloud (دانلودنشده) نادیده گرفته شد تا دانلود یا حذف بین‌دستگاهی رخ ندهد.",
                counters.dataless
            ),
            format!(
                "{} iCloud dataless stub(s) were ignored to avoid downloads or cross-device deletion.",
                counters.dataless
            ),
        ));
    }
    if counters.immutable > 0 {
        notices.push(Notice::skipped(
            counters.next_id("immutable"),
            format!(
                "{} فایل قفل‌شده (uchg/schg) نادیده گرفته شد.",
                counters.immutable
            ),
            format!("{} locked file(s) (uchg/schg) were ignored.", counters.immutable),
        ));
    }
    if counters.unreadable > 0 {
        notices.push(Notice::skipped(
            counters.next_id("unreadable"),
            format!("{} مورد خوانده نشد و مقایسه نشد.", counters.unreadable),
            format!("{} item(s) could not be read and were not compared.", counters.unreadable),
        ));
    }
    if counters.invalid_paths > 0 {
        notices.push(Notice::skipped(
            counters.next_id("invalid-paths"),
            format!(
                "{} فایل با نام غیر UTF-8 یا نامعتبر نادیده گرفته شد.",
                counters.invalid_paths
            ),
            format!(
                "{} file(s) with non-UTF-8 or invalid names were ignored.",
                counters.invalid_paths
            ),
        ));
    }
    if counters.bundles > 0 {
        notices.push(Notice::info(
            counters.next_id("bundles"),
            format!(
                "{} بستهٔ اتمی (app / photoslibrary / pvm …) وارد اسکن نشد.",
                counters.bundles
            ),
            format!(
                "{} atomic bundle(s) (.app / .photoslibrary / .pvm …) were not entered.",
                counters.bundles
            ),
        ));
    }

    Ok(DuplicatesResult {
        candidates,
        notices,
        scanned_files,
        scanned_bytes,
        duplicate_groups,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{Duration, SystemTime};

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

    #[test]
    fn finds_duplicates_and_keeps_one_survivor() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let downloads = home.join("Downloads");
        fs::create_dir_all(downloads.join("nested")).unwrap();
        fs::create_dir_all(downloads.join("Fake.app/Contents")).unwrap();
        fs::write(downloads.join("a.txt"), b"hello duplicate world").unwrap();
        fs::write(downloads.join("nested/b.txt"), b"hello duplicate world").unwrap();
        fs::write(downloads.join("unique.txt"), b"something completely different").unwrap();
        // Atomic bundle content must never be scanned.
        fs::write(downloads.join("Fake.app/Contents/a.txt"), b"hello duplicate world").unwrap();
        // Empty files are skipped.
        fs::write(downloads.join("empty1"), b"").unwrap();
        fs::write(downloads.join("empty2"), b"").unwrap();

        // Make a.txt older than b.txt.
        let old = SystemTime::now() - Duration::from_secs(10_000);
        let f = File::options().write(true).open(downloads.join("a.txt")).unwrap();
        f.set_modified(old).unwrap();

        let env = test_env(home);
        let res = scan_duplicates(&downloads, &env).unwrap();
        assert_eq!(res.duplicate_groups, 1);
        let dups: Vec<&Candidate> = res
            .candidates
            .iter()
            .filter(|c| c.view.group_key.starts_with("dup-"))
            .collect();
        assert_eq!(dups.len(), 2, "only the two loose copies form a group");
        let survivor = dups.iter().find(|c| c.view.is_survivor).unwrap();
        assert!(survivor.path.ends_with("a.txt"));
        assert!(!survivor.view.selectable);
        assert_eq!(survivor.view.action, CleanupAction::ReviewOnly);
        let dup = dups.iter().find(|c| !c.view.is_survivor).unwrap();
        assert!(dup.path.ends_with("b.txt"));
        assert!(dup.view.selectable);
        assert_eq!(dup.view.action, CleanupAction::Trash);
        assert_eq!(dup.view.category, Category::Duplicates);
        // Bundle file wasn't included.
        assert!(res.candidates.iter().all(|c| !c.path.to_string_lossy().contains("Fake.app")));
    }

    #[test]
    fn skips_hardlinks() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let folder = home.join("Docs");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("orig.bin"), vec![7u8; 4096]).unwrap();
        fs::hard_link(folder.join("orig.bin"), folder.join("hard.bin")).unwrap();

        let env = test_env(home);
        let res = scan_duplicates(&folder, &env).unwrap();
        assert_eq!(res.duplicate_groups, 0);
        assert!(res.candidates.is_empty());
        assert!(res.notices.iter().any(|n| n.id.starts_with("hardlinks")));
    }

    #[test]
    fn different_content_same_size_is_not_duplicate() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let folder = home.join("Docs");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("x.bin"), vec![1u8; 5000]).unwrap();
        fs::write(folder.join("y.bin"), vec![2u8; 5000]).unwrap();
        let env = test_env(home);
        let res = scan_duplicates(&folder, &env).unwrap();
        assert_eq!(res.duplicate_groups, 0);
    }

    #[test]
    fn rejects_protected_or_whole_home_root() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path();
        let env = test_env(home);
        assert!(scan_duplicates(home, &env).is_err());
        let library = home.join("Library");
        fs::create_dir_all(&library).unwrap();
        assert!(scan_duplicates(&library, &env).is_err());
    }
}

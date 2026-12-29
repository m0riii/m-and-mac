//! Read-only scan engine: browser caches, safe orphan review, protected items.

use crate::meta::{dir_size, is_immutable, snapshot, Snap};
use crate::models::*;
use crate::paths::*;
use crate::text::{AppError, I18n};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Debug)]
pub struct CoreEnv {
    pub home: PathBuf,
    pub shared_root: PathBuf,
    pub system_apps: PathBuf,
    pub user_apps: PathBuf,
    pub launch_agents_user: PathBuf,
    pub launch_agents_system: PathBuf,
    pub launch_daemons_system: PathBuf,
    pub volumes_root: PathBuf,
    pub running_browsers: HashSet<String>,
    pub running_app_names: Vec<String>,
    pub is_macos: bool,
}

#[cfg(target_os = "macos")]
fn running_apps_snapshot() -> (HashSet<String>, Vec<String>) {
    use objc2_app_kit::NSWorkspace;
    let mut ids: HashSet<String> = HashSet::new();
    let mut names: Vec<String> = Vec::new();
    let workspace = NSWorkspace::sharedWorkspace();
    let apps = workspace.runningApplications();
    for app in apps.iter() {
        if let Some(bundle) = app.bundleIdentifier() {
            let s = bundle.to_string();
            if !s.is_empty() {
                ids.insert(s.clone());
                names.push(s);
            }
        }
        if let Some(name) = app.localizedName() {
            let s = name.to_string();
            if !s.is_empty() {
                names.push(s);
            }
        }
    }
    (ids, names)
}

#[cfg(not(target_os = "macos"))]
fn running_apps_snapshot() -> (HashSet<String>, Vec<String>) {
    (HashSet::new(), Vec::new())
}

impl CoreEnv {
    pub fn for_current_user() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/Users/unknown"));
        let (running_browsers, running_app_names) = running_apps_snapshot();
        Self {
            shared_root: PathBuf::from("/Users/Shared"),
            system_apps: PathBuf::from("/Applications"),
            user_apps: home.join("Applications"),
            launch_agents_user: home.join("Library").join("LaunchAgents"),
            launch_agents_system: PathBuf::from("/Library/LaunchAgents"),
            launch_daemons_system: PathBuf::from("/Library/LaunchDaemons"),
            volumes_root: PathBuf::from("/Volumes"),
            running_browsers,
            running_app_names,
            is_macos: cfg!(target_os = "macos"),
            home,
        }
    }

    pub fn is_browser_running(&self, browser: BrowserKind) -> bool {
        self.running_browsers.contains(browser.bundle_id())
    }
}

pub fn display_path(path: &Path, home: &Path) -> String {
    match path.strip_prefix(home) {
        Ok(rel) => {
            let r = rel.to_string_lossy();
            if r.is_empty() {
                "~".to_string()
            } else {
                format!("~/{}", r)
            }
        }
        Err(_) => path.to_string_lossy().into_owned(),
    }
}

// ---------------------------------------------------------------------------
// Installed-app index for orphan cross-checking.
// ---------------------------------------------------------------------------

fn norm_token(s: &str) -> String {
    s.nfc()
        .collect::<String>()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn add_words(idx: &mut AppIndex, text: &str) {
    let full = norm_token(text);
    if full.len() >= 3 {
        idx.tokens.insert(full);
    }
    for part in text.split(|c: char| !c.is_alphanumeric()) {
        let t = norm_token(part);
        if t.len() >= 3 {
            idx.tokens.insert(t);
        }
    }
}

fn add_bundle_id(idx: &mut AppIndex, id: &str) {
    let full = norm_token(id);
    if full.len() >= 4 {
        idx.bundle_ids.insert(full);
    }
    for part in id.split('.') {
        let t = norm_token(part);
        if t.len() >= 3 {
            idx.tokens.insert(t);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct AppIndex {
    pub tokens: HashSet<String>,
    pub bundle_ids: HashSet<String>,
    pub labels: HashSet<String>,
}

impl AppIndex {
    pub fn build(env: &CoreEnv) -> Self {
        let mut idx = AppIndex::default();
        // /Applications and ~/Applications
        idx.scan_app_dir(&env.system_apps);
        idx.scan_app_dir(&env.user_apps);
        // LaunchAgents / LaunchDaemons
        idx.scan_launch_dir(&env.launch_agents_user);
        idx.scan_launch_dir(&env.launch_agents_system);
        idx.scan_launch_dir(&env.launch_daemons_system);
        // Running apps
        for name in &env.running_app_names {
            add_words(&mut idx, name);
            if name.contains('.') && !name.contains(' ') {
                add_bundle_id(&mut idx, name);
            }
        }
        for id in &env.running_browsers {
            add_bundle_id(&mut idx, id);
        }
        idx
    }

    fn scan_app_dir(&mut self, dir: &Path) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let lower = name.to_lowercase();
            if !lower.ends_with(".app") {
                continue;
            }
            if let Ok(md) = std::fs::symlink_metadata(&path) {
                if md.file_type().is_symlink() {
                    continue;
                }
            }
            let stem = &name[..name.len() - 4];
            add_words(self, stem);
            let info = path.join("Contents").join("Info.plist");
            if let Ok(value) = plist::Value::from_file(&info) {
                if let Some(dict) = value.as_dictionary() {
                    for key in ["CFBundleIdentifier", "CFBundleName", "CFBundleDisplayName", "CFBundleExecutable"] {
                        if let Some(s) = dict.get(key).and_then(|v| v.as_string()) {
                            if key == "CFBundleIdentifier" {
                                add_bundle_id(self, s);
                            } else {
                                add_words(self, s);
                            }
                        }
                    }
                }
            }
        }
    }

    fn scan_launch_dir(&mut self, dir: &Path) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.to_lowercase().ends_with(".plist") {
                continue;
            }
            let stem = &name[..name.len() - 6];
            add_words(self, stem);
            let label = plist::Value::from_file(&path)
                .ok()
                .and_then(|v| {
                    v.as_dictionary()
                        .and_then(|d| d.get("Label"))
                        .and_then(|l| l.as_string())
                        .map(|s| s.to_string())
                });
            if let Some(label) = label {
                let norm = norm_token(&label);
                if !norm.is_empty() {
                    self.labels.insert(norm);
                }
                add_words(self, &label);
            }
            // ProgramArguments[0] often points at the app binary.
            if let Ok(value) = plist::Value::from_file(&path) {
                if let Some(args) = value
                    .as_dictionary()
                    .and_then(|d| d.get("ProgramArguments"))
                    .and_then(|v| v.as_array())
                {
                    for arg in args.iter().filter_map(|a| a.as_string()) {
                        if let Some(p) = Path::new(arg).file_name().and_then(|f| f.to_str()) {
                            add_words(self, p);
                        }
                    }
                }
            }
        }
    }

    /// True when an installed app, a launch agent/daemon label, or a running
    /// app matches this folder name.
    pub fn matches_folder(&self, folder: &str) -> bool {
        let f = norm_token(folder);
        if f.is_empty() {
            return false;
        }
        if self.bundle_ids.contains(&f) || self.labels.contains(&f) {
            return true;
        }
        if f.len() >= 3 && self.tokens.contains(&f) {
            return true;
        }
        if f.len() >= 4
            && self
                .tokens
                .iter()
                .any(|t| t.len() >= 4 && (f.contains(t.as_str()) || t.contains(f.as_str())))
        {
            return true;
        }
        false
    }
}

struct KnownFolder {
    needle: &'static str,
    fa: &'static str,
    en: &'static str,
}

const KNOWN_FOLDERS: &[KnownFolder] = &[
    KnownFolder {
        needle: "edge",
        fa: "مرتبط با مرورگر Microsoft Edge یا کش آن؛ اگر Edge را حذف کرده‌اید، این مورد باقی‌مانده است. کش‌های فعال Edge جداگانه و فقط با بسته‌بودن مرورگر پاک می‌شوند.",
        en: "Related to Microsoft Edge or its cache; if you removed Edge this is a leftover. Active Edge caches are handled separately and only while the browser is closed.",
    },
    KnownFolder {
        needle: "edgemac",
        fa: "مرتبط با مرورگر Microsoft Edge؛ اگر دیگر نصب نیست، باقی‌مانده است.",
        en: "Related to Microsoft Edge; likely left behind if it is no longer installed.",
    },
    KnownFolder {
        needle: "firefox",
        fa: "مرتبط با مرورگر Firefox؛ اگر حذفش کرده‌اید باقی‌مانده است. کش فعال Firefox فقط وقتی بسته است پاک می‌شود.",
        en: "Related to Firefox; leftover if you removed it. Active Firefox cache is cleaned only while it is closed.",
    },
    KnownFolder {
        needle: "mozilla",
        fa: "مرتبط با Mozilla/Firefox؛ اگر برنامه را حذف کرده‌اید، بررسی کنید.",
        en: "Related to Mozilla/Firefox; review it if you removed the app.",
    },
    KnownFolder {
        needle: "mist",
        fa: "مرتبط با برنامهٔ Mist (ساخت والپیپر/تم). اگر دیگر استفاده نمی‌کنید، باقی‌مانده است.",
        en: "Related to Mist (wallpaper/theme tool). Likely leftover if you no longer use it.",
    },
    KnownFolder {
        needle: "topaz",
        fa: "مرتبط با ابزارهای Topaz Labs (پردازش عکس/ویدئو با هوش مصنوعی). اگر نصب نیست، باقی‌مانده است.",
        en: "Related to Topaz Labs tools (AI photo/video processing). Leftover if not installed anymore.",
    },
    KnownFolder {
        needle: "softdeluxe",
        fa: "مرتبط با Free Download Manager (Softdeluxe)؛ اگر حذف شده، باقی‌مانده است.",
        en: "Related to Free Download Manager (Softdeluxe); leftover if removed.",
    },
    KnownFolder {
        needle: "fdm",
        fa: "مرتبط با Free Download Manager؛ اگر برنامه نصب نیست، باقی‌مانده است.",
        en: "Related to Free Download Manager; leftover if the app is not installed.",
    },
    KnownFolder {
        needle: "movist",
        fa: "مرتبط با پخش‌کنندهٔ ویدئوی Movist Pro؛ اگر حذف شده، باقی‌مانده است.",
        en: "Related to the Movist Pro video player; leftover if removed.",
    },
    KnownFolder {
        needle: "parallels",
        fa: "مرتبط با Parallels Desktop؛ فایل‌های ماشین مجازی را هرگز حذف نکنید (در بخش محافظت‌شده راهنمای آزادسازی فضا آمده).",
        en: "Related to Parallels Desktop; never delete VM data (see the protected section for space-reclaim guidance).",
    },
    KnownFolder {
        needle: "google",
        fa: "مرتبط با Google Chrome؛ داده‌های پروفایل (کوکی/رمز/بوکمارک) هرگز توسط m&mac دست نمی‌خورند.",
        en: "Related to Google Chrome; profile data (cookies/passwords/bookmarks) is never touched by m&mac.",
    },
    KnownFolder {
        needle: "chrome",
        fa: "مرتبط با Google Chrome؛ فقط در صورت حذف کامل برنامه، باقی‌مانده محسوب می‌شود.",
        en: "Related to Google Chrome; only a leftover if the app was fully removed.",
    },
    KnownFolder {
        needle: "whatsapp",
        fa: "مرتبط با WhatsApp؛ اگر حذف شده باقی‌مانده است. حواست باشد پشتیبان چت‌ها را نگه دارید.",
        en: "Related to WhatsApp; leftover if removed. Keep any chat backups you need.",
    },
    KnownFolder {
        needle: "telegram",
        fa: "مرتبط با Telegram؛ اگر حذف شده باقی‌مانده است.",
        en: "Related to Telegram; leftover if removed.",
    },
    KnownFolder {
        needle: "spotify",
        fa: "مرتبط با Spotify؛ اگر حذف شده باقی‌مانده است.",
        en: "Related to Spotify; leftover if removed.",
    },
];

pub fn explanation_for(name: &str) -> I18n {
    let lower = nfc_lower(name);
    for k in KNOWN_FOLDERS {
        if lower.contains(k.needle) {
            return I18n::new(k.fa, k.en);
        }
    }
    I18n::new(
        "برنامهٔ متناظر نصب/در حال اجرا پیدا نشد. فقط اگر مطمئن هستید انتخاب کنید؛ در غیر این صورت اول در Finder بررسی کنید.",
        "No matching installed or running app was found. Select it only if you are sure; otherwise review it in Finder first.",
    )
}

fn is_browser_container_name(name: &str) -> bool {
    let k = nfc_lower(name);
    matches!(
        k.as_str(),
        "google" | "microsoft edge" | "firefox" | "mozilla" | "com.apple.safari" | "microsoft"
    )
}

pub struct RawScan {
    pub candidates: Vec<Candidate>,
    pub notices: Vec<Notice>,
    pub scanned_at_unix: u64,
}

struct ScanCounters {
    immutable: u32,
    symlinks: u32,
    unreadable: u32,
    notice_seq: u32,
}

impl ScanCounters {
    fn next_id(&mut self, prefix: &str) -> String {
        self.notice_seq += 1;
        format!("{prefix}-{}", self.notice_seq)
    }
}

fn base_candidate(
    path: &Path,
    home: &Path,
    snap: &Snap,
    size: u64,
    category: Category,
    group_key: String,
    title: I18n,
    subtitle: I18n,
    action: CleanupAction,
    badge: Badge,
    selected_by_default: bool,
    selectable: bool,
) -> Candidate {
    Candidate {
        view: CandidateView {
            id: String::new(),
            category,
            group_key,
            title,
            subtitle,
            path: display_path(path, home),
            size_bytes: size,
            is_dir: snap.is_dir,
            action,
            badge,
            selected_by_default,
            selectable,
            is_survivor: false,
            immutable: false,
            note: None,
            warning: None,
            app_name: None,
        },
        path: path.to_path_buf(),
        dev: snap.dev,
        ino: snap.ino,
        policy: None,
        allowed_root: path.to_path_buf(),
        duplicate_group: None,
    }
}

pub fn scan_home(env: &CoreEnv, now_unix: u64) -> RawScan {
    let mut candidates: Vec<Candidate> = Vec::new();
    let mut notices: Vec<Notice> = Vec::new();
    let mut counters = ScanCounters {
        immutable: 0,
        symlinks: 0,
        unreadable: 0,
        notice_seq: 0,
    };

    scan_browser_caches(env, &mut candidates, &mut notices, &mut counters);

    let app_index = AppIndex::build(env);
    scan_orphans(env, &app_index, &mut candidates, &mut notices, &mut counters);
    scan_protected(env, &mut candidates, &mut notices, &mut counters);

    if counters.immutable > 0 {
        notices.push(Notice::skipped(
            counters.next_id("locked"),
            format!(
                "{} مورد به‌خاطر قفل بودن (uchg/schg) رد شد — m&mac هرگز قفل را به‌زور باز نمی‌کند.",
                counters.immutable
            ),
            format!(
                "{} item(s) skipped because they are locked (uchg/schg) — m&mac never forces locks.",
                counters.immutable
            ),
        ));
    }
    if counters.symlinks > 0 {
        notices.push(Notice::skipped(
            counters.next_id("symlink"),
            format!("{} لینک نمادین نادیده گرفته شد.", counters.symlinks),
            format!("{} symbolic link(s) were ignored.", counters.symlinks),
        ));
    }
    if counters.unreadable > 0 {
        notices.push(Notice::skipped(
            counters.next_id("unreadable"),
            format!(
                "{} مورد به‌خاطر عدم دسترسی خوانده نشد (بدون sudo رد شد).",
                counters.unreadable
            ),
            format!(
                "{} item(s) could not be read due to permissions (skipped, no sudo).",
                counters.unreadable
            ),
        ));
    }

    RawScan {
        candidates,
        notices,
        scanned_at_unix: now_unix,
    }
}

fn scan_browser_caches(
    env: &CoreEnv,
    candidates: &mut Vec<Candidate>,
    notices: &mut Vec<Notice>,
    counters: &mut ScanCounters,
) {
    let home = &env.home;
    for browser in BrowserKind::ALL {
        if env.is_browser_running(browser) {
            notices.push(Notice::skipped(
                counters.next_id("browser-open"),
                format!(
                    "{} باز است — کش‌هایش برای ایمنی رد شد. برای پاک‌سازی، اول مرورگر را ببندید و دوباره اسکن کنید.",
                    browser.name_fa()
                ),
                format!(
                    "{} is open — its caches were skipped for safety. Quit the browser and scan again.",
                    browser.name_en()
                ),
            ));
            continue;
        }

        let mut targets: Vec<PathBuf> = Vec::new();
        match browser {
            BrowserKind::Safari => {
                let root = home.join("Library").join("Caches").join("com.apple.Safari");
                if std::fs::symlink_metadata(&root).is_ok() {
                    targets.push(root);
                }
            }
            BrowserKind::Edge | BrowserKind::Chrome => {
                for base in browser.cache_search_roots(home) {
                    let Ok(rd) = std::fs::read_dir(&base) else {
                        continue;
                    };
                    for entry in rd.flatten() {
                        let profile = entry.path();
                        let Ok(snap) = snapshot(&profile) else {
                            counters.unreadable += 1;
                            continue;
                        };
                        if snap.is_symlink {
                            counters.symlinks += 1;
                            continue;
                        }
                        if !snap.is_dir {
                            continue;
                        }
                        let Some(pname) = profile.file_name().and_then(|n| n.to_str()) else {
                            continue;
                        };
                        if pname.starts_with('.') || is_forbidden_component(pname) {
                            continue;
                        }
                        for leaf in ["Cache", "Code Cache", "GPUCache"] {
                            let p = profile.join(leaf);
                            if std::fs::symlink_metadata(&p).is_ok() {
                                targets.push(p);
                            }
                        }
                    }
                }
            }
            BrowserKind::Firefox => {
                for base in browser.cache_search_roots(home) {
                    let Ok(rd) = std::fs::read_dir(&base) else {
                        continue;
                    };
                    for entry in rd.flatten() {
                        let profile = entry.path();
                        let Ok(snap) = snapshot(&profile) else {
                            counters.unreadable += 1;
                            continue;
                        };
                        if snap.is_symlink {
                            counters.symlinks += 1;
                            continue;
                        }
                        if !snap.is_dir {
                            continue;
                        }
                        let p = profile.join("cache2");
                        if std::fs::symlink_metadata(&p).is_ok() {
                            targets.push(p);
                        }
                    }
                }
            }
        }

        for path in targets {
            // Re-check the strict allowlist (defense in depth).
            if browser_of_cache_path(&path, home) != Some(browser) {
                continue;
            }
            let Ok(snap) = snapshot(&path) else {
                counters.unreadable += 1;
                continue;
            };
            if snap.is_symlink {
                counters.symlinks += 1;
                continue;
            }
            if !snap.is_dir {
                continue;
            }
            if is_immutable(&snap) {
                counters.immutable += 1;
                continue;
            }
            let size = dir_size(&path);
            let mut cand = base_candidate(
                &path,
                home,
                &snap,
                size,
                Category::Caches,
                format!("cache-{}", browser.slug()),
                I18n::new(
                    format!("کش مرورگر {}", browser.name_fa()),
                    format!("{} browser cache", browser.name_en()),
                ),
                I18n::new(
                    "فقط فایل‌های کش — کوکی، رمز عبور، بوکمارک و تاریخچه دست نمی‌خورد",
                    "Cache files only — cookies, passwords, bookmarks and history are untouched",
                ),
                CleanupAction::Trash,
                Badge::Safe,
                true,
                true,
            );
            cand.view.note = Some(I18n::new(
                "با انتقال به Trash قابل بازگشت است — فقط وقتی مرورگر بسته باشد",
                "Reversible via Trash — only while the browser is closed",
            ));
            cand.view.app_name = Some(browser.name_en().to_string());
            cand.policy = Some(TrashPolicy::BrowserCache { browser });
            cand.allowed_root = path.clone();
            candidates.push(cand);
        }
    }
}

fn scan_orphans(
    env: &CoreEnv,
    app_index: &AppIndex,
    candidates: &mut Vec<Candidate>,
    notices: &mut Vec<Notice>,
    counters: &mut ScanCounters,
) {
    let home = &env.home;
    let bases: [(PathBuf, &str, bool); 2] = [
        (home.join("Library").join("Application Support"), "app-support", false),
        (home.join("Library").join("Caches"), "caches", true),
    ];

    for (base, slug, is_caches) in bases {
        let Ok(rd) = std::fs::read_dir(&base) else {
            continue;
        };
        let mut entries: Vec<(String, PathBuf)> = Vec::new();
        for entry in rd.flatten() {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                counters.unreadable += 1;
                continue;
            };
            entries.push((name.to_string(), path));
        }
        entries.sort_by(|a, b| nfc_lower(&a.0).cmp(&nfc_lower(&b.0)));

        for (name, path) in entries {
            if name.starts_with('.') {
                continue;
            }
            if is_apple_or_system_name(&name) || is_browser_container_name(&name) {
                continue;
            }
            let Ok(snap) = snapshot(&path) else {
                counters.unreadable += 1;
                continue;
            };
            if snap.is_symlink {
                counters.symlinks += 1;
                continue;
            }
            if !snap.is_dir {
                continue;
            }
            if is_immutable(&snap) {
                counters.immutable += 1;
                continue;
            }
            if app_index.matches_folder(&name) {
                continue;
            }
            if is_protected_path(&path, home) || is_ancestor_of_protected(&path, home) {
                continue;
            }
            // Shape must be exactly `~/Library/Application Support/<name>` or
            // `~/Library/Caches/<name>`.
            let shape_ok = if is_caches {
                orphan_caches_name(&path, home).is_some()
            } else {
                orphan_app_support_name(&path, home).is_some()
            };
            if !shape_ok {
                continue;
            }
            let size = dir_size(&path);
            let group_key = format!("leftover-{}-{}", slug, norm_token(&name));
            let mut cand = base_candidate(
                &path,
                home,
                &snap,
                size,
                Category::Leftovers,
                group_key,
                I18n::new(name.clone(), name.clone()),
                if is_caches {
                    I18n::new(
                        "باقی‌ماندهٔ احتمالی در Caches — بررسی کن",
                        "Possible leftover in Caches — review",
                    )
                } else {
                    I18n::new(
                        "باقی‌ماندهٔ احتمالی در Application Support — بررسی کن",
                        "Possible leftover in Application Support — review",
                    )
                },
                CleanupAction::Trash,
                Badge::Review,
                false,
                true,
            );
            cand.view.note = Some(explanation_for(&name));
            cand.policy = Some(if is_caches {
                TrashPolicy::OrphanCaches
            } else {
                TrashPolicy::OrphanAppSupport
            });
            cand.allowed_root = path.clone();
            candidates.push(cand);
        }
    }
    let _ = notices;
}

fn scan_protected(
    env: &CoreEnv,
    candidates: &mut Vec<Candidate>,
    notices: &mut Vec<Notice>,
    counters: &mut ScanCounters,
) {
    let home = &env.home;

    // 1) /Users/Shared/Previously Relocated Items* — review only.
    if let Ok(rd) = std::fs::read_dir(&env.shared_root) {
        let mut names: Vec<(String, PathBuf)> = rd
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let name = p.file_name()?.to_str()?.to_string();
                if name.starts_with("Previously Relocated Items") {
                    Some((name, p))
                } else {
                    None
                }
            })
            .collect();
        names.sort_by(|a, b| nfc_lower(&a.0).cmp(&nfc_lower(&b.0)));
        for (name, path) in names {
            let Ok(snap) = snapshot(&path) else {
                counters.unreadable += 1;
                continue;
            };
            if snap.is_symlink {
                counters.symlinks += 1;
                continue;
            }
            let size = if snap.is_dir { dir_size(&path) } else { snap.size };
            let mut cand = base_candidate(
                &path,
                home,
                &snap,
                size,
                Category::Protected,
                "protected-relocated".to_string(),
                I18n::new(name.clone(), name.clone()),
                I18n::new(
                    "فقط نمایش در Finder — هرگز به‌صورت خودکار حذف نمی‌شود",
                    "Finder review only — never removed automatically",
                ),
                CleanupAction::ReviewOnly,
                Badge::Protected,
                false,
                false,
            );
            cand.view.note = Some(I18n::new(
                "macOS هنگام انتقال یا به‌روزرسانی برنامه‌ها این پوشه‌ها را می‌سازد. خودتان داخلش را بررسی کنید؛ m&mac فقط در Finder نشان می‌دهد.",
                "macOS creates these folders when apps are moved or updated. Inspect them yourself; m&mac only reveals them in Finder.",
            ));
            cand.policy = None;
            cand.allowed_root = path.clone();
            candidates.push(cand);
        }
    }

    // 2) /Users/Shared/Mist/Cache — manual optional selection (off by default).
    let mist = mist_cache_path(&env.shared_root);
    if std::fs::symlink_metadata(&mist).is_ok() {
        match validate_mist_cache(&mist, &env.shared_root) {
            Ok(()) => {
                if let Ok(snap) = snapshot(&mist) {
                    let size = dir_size(&mist);
                    let mut cand = base_candidate(
                        &mist,
                        home,
                        &snap,
                        size,
                        Category::Caches,
                        "cache-mist".to_string(),
                        I18n::new("کش برنامهٔ Mist", "Mist app cache"),
                        I18n::new(
                            "انتخاب دستی — پیش‌فرض خاموش است",
                            "Manual selection — off by default",
                        ),
                        CleanupAction::Trash,
                        Badge::Review,
                        false,
                        true,
                    );
                    cand.view.note = Some(I18n::new(
                        "پوشهٔ مشترک /Users/Shared/Mist/Cache است؛ فقط اگر از Mist استفاده نمی‌کنید انتخاب کنید.",
                        "This is the shared folder /Users/Shared/Mist/Cache; select it only if you no longer use Mist.",
                    ));
                    cand.policy = Some(TrashPolicy::MistCache);
                    cand.allowed_root = mist.clone();
                    candidates.push(cand);
                }
            }
            Err(e) => {
                notices.push(Notice::skipped(
                    counters.next_id("mist"),
                    format!("کش Mist رد شد: {}", e.fa),
                    format!("Mist cache skipped: {}", e.en),
                ));
            }
        }
    }

    // 3) Parallels VMs — reminder only.
    let mut vm_paths: Vec<PathBuf> = Vec::new();
    let parallels_dir = home.join("Parallels");
    if let Ok(snap) = snapshot(&parallels_dir) {
        if snap.is_dir && !snap.is_symlink {
            if let Ok(rd) = std::fs::read_dir(&parallels_dir) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    if let Some(n) = p.file_name().and_then(|n| n.to_str()) {
                        if is_atomic_bundle_name(n) {
                            vm_paths.push(p);
                        }
                    }
                }
            }
        }
    }
    if let Ok(rd) = std::fs::read_dir(home) {
        for entry in rd.flatten() {
            let p = entry.path();
            if let Some(n) = p.file_name().and_then(|n| n.to_str()) {
                let lower = n.to_lowercase();
                if (lower.ends_with(".pvm") || lower.ends_with(".pvmp")) && p != parallels_dir {
                    vm_paths.push(p);
                }
            }
        }
    }
    if !vm_paths.is_empty() {
        vm_paths.sort_by(|a, b| apfs_key(a).cmp(&apfs_key(b)));
        vm_paths.dedup();
        let total_size: u64 = vm_paths.iter().map(|p| dir_size(p)).sum();
        let display_root = if parallels_dir.is_dir() {
            &parallels_dir
        } else {
            &vm_paths[0]
        };
        let snap = snapshot(display_root).unwrap_or(Snap {
            dev: 0,
            ino: 0,
            is_dir: true,
            is_file: false,
            is_symlink: false,
            size: total_size,
            flags: 0,
            nlink: 1,
            mtime: 0,
            uid: 0,
        });
        let count = vm_paths.len();
        let mut cand = base_candidate(
            display_root,
            home,
            &snap,
            total_size,
            Category::Protected,
            "protected-parallels".to_string(),
            I18n::new(
                format!("Parallels — {} ماشین مجازی", count),
                format!("Parallels — {count} virtual machine(s)"),
            ),
            I18n::new(
                "فقط راهنما — m&mac این فایل‌ها را هرگز حذف نمی‌کند",
                "Guidance only — m&mac never deletes these files",
            ),
            CleanupAction::ReminderOnly,
            Badge::Reminder,
            false,
            false,
        );
        let names: Vec<String> = vm_paths
            .iter()
            .take(5)
            .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(|s| s.to_string()))
            .collect();
        let more = if count > 5 { " …" } else { "" };
        cand.view.note = Some(I18n::new(
            format!(
                "برای آزادسازی فضا: Parallels را باز کنید → ماشین مجازی را Shut Down کنید → از منوی Action گزینهٔ Reclaim Space را بزنید. فایل‌های یافت‌شده: {}{}",
                names.join("، "),
                more
            ),
            format!(
                "To reclaim space: open Parallels → Shut Down the virtual machine → Action menu → Reclaim Space. Found: {}{}",
                names.join(", "),
                more
            ),
        ));
        cand.policy = None;
        cand.allowed_root = display_root.to_path_buf();
        candidates.push(cand);
    }
}

/// Revalidate an orphan candidate name against the current app index.
pub fn orphan_name_for_policy(path: &Path, home: &Path, is_caches: bool) -> Option<String> {
    if is_caches {
        orphan_caches_name(path, home)
    } else {
        orphan_app_support_name(path, home)
    }
}

pub fn env_error_not_macos() -> AppError {
    AppError::new(
        "این عملیات فقط در macOS در دسترس است",
        "This operation is only available on macOS",
    )
}

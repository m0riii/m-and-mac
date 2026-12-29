//! Allowlists, protected locations and APFS normalization helpers.

use crate::text::AppError;
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

// macOS file flags (`sys/stat.h`).
pub const UF_IMMUTABLE: u32 = 0x0000_0002;
pub const UF_APPEND: u32 = 0x0000_0004;
pub const SF_IMMUTABLE: u32 = 0x0002_0000;
pub const SF_APPEND: u32 = 0x0004_0000;
pub const SF_DATALESS: u32 = 0x4000_0000;

pub fn is_immutable_flags(flags: u32) -> bool {
    flags & (UF_IMMUTABLE | SF_IMMUTABLE) != 0
}

pub fn is_dataless_flags(flags: u32) -> bool {
    flags & SF_DATALESS != 0
}

/// NFC-normalize + lowercase a string (APFS is case- and normalization-insensitive).
pub fn nfc_lower(s: &str) -> String {
    s.nfc().collect::<String>().to_lowercase()
}

/// Deterministic key for sorting/comparing paths on APFS.
pub fn apfs_key(path: &Path) -> String {
    nfc_lower(&path.to_string_lossy())
}

// ---------------------------------------------------------------------------
// Atomic bundles — never descend into these, never delete anything inside.
// ---------------------------------------------------------------------------

pub const ATOMIC_BUNDLE_EXTS: [&str; 10] = [
    "app",
    "photoslibrary",
    "fcpbundle",
    "vmbundle",
    "pvm",
    "pvmp",
    "hdd",
    "hds",
    "macvm",
    "vmwarevm",
];

pub fn is_atomic_bundle_name(name: &str) -> bool {
    match name.rfind('.') {
        Some(idx) => {
            let ext = name[idx + 1..].to_lowercase();
            ATOMIC_BUNDLE_EXTS.contains(&ext.as_str())
        }
        None => false,
    }
}

pub fn has_atomic_bundle_component(path: &Path) -> bool {
    path.components().any(|c| match c {
        Component::Normal(os) => os
            .to_str()
            .map(is_atomic_bundle_name)
            .unwrap_or(false),
        _ => false,
    })
}

// ---------------------------------------------------------------------------
// Forbidden browser profile data.
// ---------------------------------------------------------------------------

pub const FORBIDDEN_COMPONENTS: [&str; 8] = [
    "login data",
    "cookies",
    "bookmarks",
    "history",
    "places.sqlite",
    "key4.db",
    "logins.json",
    "indexeddb",
];

pub fn is_forbidden_component(name: &str) -> bool {
    let key = nfc_lower(name);
    FORBIDDEN_COMPONENTS.contains(&key.as_str())
}

/// True if any component of the path is a forbidden browser-data name
/// (cookie store, password DB, bookmarks, history, IndexedDB, …).
pub fn path_has_forbidden_component(path: &Path) -> bool {
    path.components().any(|c| match c {
        Component::Normal(os) => os
            .to_str()
            .map(is_forbidden_component)
            .unwrap_or(false),
        _ => false,
    })
}

// ---------------------------------------------------------------------------
// Apple / system folders — never offered as orphans.
// ---------------------------------------------------------------------------

const APPLE_OR_SYSTEM_NAMES: [&str; 28] = [
    "apple",
    "crashreporter",
    "mobilesync",
    "temporaryitems",
    "cloudkit",
    "knowledge",
    "metadata",
    "diagnosticreports",
    "homekit",
    "calendars",
    "addressbook",
    "accounts",
    "biome",
    "shortcuts",
    "weather",
    "webkit",
    "safari",
    "mail",
    "messages",
    "screentimeagent",
    "containers",
    "group containers",
    "daemon containers",
    "logs",
    "preferences",
    "saved application state",
    "httpstorages",
    "icloud",
];

pub fn is_apple_or_system_name(name: &str) -> bool {
    let k = nfc_lower(name);
    k.starts_with("com.apple") || k.starts_with('.') || APPLE_OR_SYSTEM_NAMES.contains(&k.as_str())
}

// ---------------------------------------------------------------------------
// Protected locations — never moved by any policy.
// ---------------------------------------------------------------------------

pub fn protected_absolute_roots(home: &Path) -> Vec<PathBuf> {
    vec![
        home.join("Library").join("Mail"),
        home.join("Library").join("Messages"),
        home.join("Library").join("Keychains"),
        home.join("Library").join("Safari"),
        home.join("Library").join("Cookies"),
        home.join("Library").join("Containers"),
        home.join("Library").join("Group Containers"),
        home.join("Library").join("Accounts"),
        home.join(".Trash"),
        PathBuf::from("/System"),
        PathBuf::from("/Library"),
        PathBuf::from("/usr"),
        PathBuf::from("/bin"),
        PathBuf::from("/sbin"),
        PathBuf::from("/private"),
        PathBuf::from("/Applications"),
        PathBuf::from("/Users/Shared"),
    ]
}

/// True when `path` is (or lies inside) a protected location.
pub fn is_protected_path(path: &Path, home: &Path) -> bool {
    protected_absolute_roots(home)
        .iter()
        .any(|root| path == root || path.starts_with(root))
}

/// True when `path` is an ancestor of a protected location (protects
/// descendants inside parent folders).
pub fn is_ancestor_of_protected(path: &Path, home: &Path) -> bool {
    protected_absolute_roots(home)
        .iter()
        .any(|root| root != path && root.starts_with(path))
}

/// A duplicate-scan root is rejected when it is protected, inside `~/Library`,
/// inside `~/.Trash`, or outside the user's home and `/Volumes`.
pub fn validate_duplicate_root(root: &Path, home: &Path, volumes_root: &Path) -> Result<(), AppError> {
    let s = root.to_str().ok_or_else(|| {
        AppError::new(
            "مسیر انتخاب‌شده معتبر نیست (UTF-8 نیست)",
            "Selected folder is not valid UTF-8",
        )
    })?;
    crate::quoting::validate_path_str(s).map_err(|e| e.to_app_error())?;
    if root == home || root == Path::new("/") {
        return Err(AppError::new(
            "یک پوشهٔ مشخص (مثلاً Downloads) انتخاب کنید، نه کل خانه/دیسک",
            "Pick a specific folder (e.g. Downloads) rather than your whole home/disk",
        ));
    }
    let inside_home = root.starts_with(home);
    let inside_volumes = root.starts_with(volumes_root);
    if !inside_home && !inside_volumes {
        return Err(AppError::new(
            "فقط پوشه‌های داخل خانهٔ کاربر یا /Volumes مجاز هستند",
            "Only folders inside your home or /Volumes are allowed",
        ));
    }
    if inside_home {
        let library = home.join("Library");
        let trash = home.join(".Trash");
        if root == library || root.starts_with(&library) {
            return Err(AppError::new(
                "اسکن تکراری‌ها داخل Library مجاز نیست",
                "Scanning duplicates inside Library is not allowed",
            ));
        }
        if root == trash || root.starts_with(&trash) {
            return Err(AppError::new(
                "اسکن تکراری‌ها داخل Trash مجاز نیست",
                "Scanning duplicates inside Trash is not allowed",
            ));
        }
    }
    if has_atomic_bundle_component(root) {
        return Err(AppError::new(
            "پوشه‌های بسته‌ای (app / photoslibrary / pvm …) قابل اسکن نیستند",
            "Bundle folders (.app / .photoslibrary / .pvm …) cannot be scanned",
        ));
    }
    if is_protected_path(root, home) {
        return Err(AppError::new(
            "این مسیر محافظت‌شده است و اسکن نمی‌شود",
            "This location is protected and cannot be scanned",
        ));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Browsers & their cache allowlists.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BrowserKind {
    Edge,
    Firefox,
    Chrome,
    Safari,
}

impl BrowserKind {
    pub const ALL: [BrowserKind; 4] = [
        BrowserKind::Edge,
        BrowserKind::Firefox,
        BrowserKind::Chrome,
        BrowserKind::Safari,
    ];

    pub fn bundle_id(self) -> &'static str {
        match self {
            BrowserKind::Edge => "com.microsoft.edgemac",
            BrowserKind::Firefox => "org.mozilla.firefox",
            BrowserKind::Chrome => "com.google.Chrome",
            BrowserKind::Safari => "com.apple.Safari",
        }
    }

    pub fn name_en(self) -> &'static str {
        match self {
            BrowserKind::Edge => "Edge",
            BrowserKind::Firefox => "Firefox",
            BrowserKind::Chrome => "Chrome",
            BrowserKind::Safari => "Safari",
        }
    }

    pub fn name_fa(self) -> &'static str {
        match self {
            BrowserKind::Edge => "Edge",
            BrowserKind::Firefox => "Firefox",
            BrowserKind::Chrome => "Chrome",
            BrowserKind::Safari => "Safari",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            BrowserKind::Edge => "edge",
            BrowserKind::Firefox => "firefox",
            BrowserKind::Chrome => "chrome",
            BrowserKind::Safari => "safari",
        }
    }

    /// Directories that may contain this browser's cache leaves.
    pub fn cache_search_roots(self, home: &Path) -> Vec<PathBuf> {
        match self {
            BrowserKind::Edge => vec![
                home.join("Library")
                    .join("Application Support")
                    .join("Microsoft Edge"),
                home.join("Library").join("Caches").join("Microsoft Edge"),
            ],
            BrowserKind::Chrome => vec![
                home.join("Library")
                    .join("Application Support")
                    .join("Google")
                    .join("Chrome"),
                home.join("Library")
                    .join("Caches")
                    .join("Google")
                    .join("Chrome"),
            ],
            BrowserKind::Firefox => vec![
                home.join("Library")
                    .join("Caches")
                    .join("Firefox")
                    .join("Profiles"),
                home.join("Library")
                    .join("Application Support")
                    .join("Firefox")
                    .join("Profiles"),
            ],
            BrowserKind::Safari => vec![home.join("Library").join("Caches").join("com.apple.Safari")],
        }
    }
}

fn components_lower(path: &Path) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for c in path.components() {
        match c {
            Component::Normal(os) => out.push(nfc_lower(os.to_str()?)),
            _ => return None,
        }
    }
    Some(out)
}

/// Strict browser-cache allowlist:
/// ONLY `Cache`, `Code Cache`, `GPUCache` (Chrome/Edge) and `cache2`
/// (Firefox), plus Safari's dedicated `~/Library/Caches/com.apple.Safari`.
/// Profile data (Login Data, Cookies, Bookmarks, History, places.sqlite,
/// key4.db, logins.json, IndexedDB) can never match.
pub fn browser_of_cache_path(path: &Path, home: &Path) -> Option<BrowserKind> {
    let rel = path.strip_prefix(home).ok()?;
    let comps = components_lower(rel)?;
    if comps.is_empty() {
        return None;
    }
    if comps.iter().any(|c| is_forbidden_component(c)) {
        return None;
    }

    // Safari: exactly Library/Caches/com.apple.Safari
    if comps.len() == 3
        && comps[0] == "library"
        && comps[1] == "caches"
        && comps[2] == "com.apple.safari"
    {
        return Some(BrowserKind::Safari);
    }

    let leaf_ok_chromium = |l: &str| matches!(l, "cache" | "code cache" | "gpucache");

    // Chrome: Library/{Application Support|Caches}/Google/Chrome/<profile>/<leaf>
    let chrome_ok = |base: &[&str]| -> bool {
        comps.len() == base.len() + 2
            && comps[..base.len()]
                .iter()
                .zip(base.iter())
                .all(|(a, b)| a == b)
            && leaf_ok_chromium(&comps[base.len() + 1])
    };
    if chrome_ok(&["library", "application support", "google", "chrome"])
        || chrome_ok(&["library", "caches", "google", "chrome"])
    {
        return Some(BrowserKind::Chrome);
    }

    // Edge: Library/{Application Support|Caches}/Microsoft Edge/<profile>/<leaf>
    let edge_ok = |base: &[&str]| -> bool {
        comps.len() == base.len() + 2
            && comps[..base.len()]
                .iter()
                .zip(base.iter())
                .all(|(a, b)| a == b)
            && leaf_ok_chromium(&comps[base.len() + 1])
    };
    if edge_ok(&["library", "application support", "microsoft edge"])
        || edge_ok(&["library", "caches", "microsoft edge"])
    {
        return Some(BrowserKind::Edge);
    }

    // Firefox: Library/{Caches|Application Support}/Firefox/Profiles/<profile>/cache2
    let ff_ok = |base: &[&str]| -> bool {
        comps.len() == base.len() + 2
            && comps[..base.len()]
                .iter()
                .zip(base.iter())
                .all(|(a, b)| a == b)
            && comps[base.len() + 1] == "cache2"
    };
    if ff_ok(&["library", "caches", "firefox", "profiles"])
        || ff_ok(&["library", "application support", "firefox", "profiles"])
    {
        return Some(BrowserKind::Firefox);
    }

    None
}

// ---------------------------------------------------------------------------
// Orphan folder shapes & Mist cache validation.
// ---------------------------------------------------------------------------

/// `~/Library/Application Support/<name>` exactly.
pub fn orphan_app_support_name(path: &Path, home: &Path) -> Option<String> {
    let rel = path.strip_prefix(home).ok()?;
    let comps: Vec<String> = components_lower(rel)?;
    if comps.len() == 3 && comps[0] == "library" && comps[1] == "application support" {
        // Return the original name (not lowercased) from the last component.
        let name = path.file_name()?.to_str()?.to_string();
        Some(name)
    } else {
        None
    }
}

/// `~/Library/Caches/<name>` exactly.
pub fn orphan_caches_name(path: &Path, home: &Path) -> Option<String> {
    let rel = path.strip_prefix(home).ok()?;
    let comps: Vec<String> = components_lower(rel)?;
    if comps.len() == 3 && comps[0] == "library" && comps[1] == "caches" {
        let name = path.file_name()?.to_str()?.to_string();
        Some(name)
    } else {
        None
    }
}

pub fn mist_cache_path(shared_root: &Path) -> PathBuf {
    shared_root.join("Mist").join("Cache")
}

/// Validate `/Users/Shared/Mist/Cache` ownership & contents:
/// exact path, real directory (not a symlink), owned by the current user or
/// root, and no direct child is a symlink.
#[cfg(unix)]
pub fn validate_mist_cache(path: &Path, shared_root: &Path) -> Result<(), AppError> {
    use std::os::unix::fs::MetadataExt;
    let expected = mist_cache_path(shared_root);
    if path != expected {
        return Err(AppError::new(
            "مسیر کش Mist با مسیر مجاز مطابقت ندارد",
            "Mist cache path does not match the allowlisted path",
        ));
    }
    let md = std::fs::symlink_metadata(path).map_err(|_| {
        AppError::new(
            "پوشهٔ کش Mist پیدا نشد",
            "Mist cache folder was not found",
        )
    })?;
    if md.file_type().is_symlink() || !md.is_dir() {
        return Err(AppError::new(
            "کش Mist باید پوشهٔ واقعی باشد (لینک نمادین مجاز نیست)",
            "Mist cache must be a real directory (symlinks are rejected)",
        ));
    }
    let euid = unsafe { libc::geteuid() };
    let uid = md.uid();
    if uid != euid && uid != 0 {
        return Err(AppError::new(
            "مالک پوشهٔ کش Mist کاربر جاری یا root نیست",
            "Mist cache is not owned by the current user or root",
        ));
    }
    if let Ok(rd) = std::fs::read_dir(path) {
        for entry in rd.flatten() {
            if let Ok(meta) = std::fs::symlink_metadata(entry.path()) {
                if meta.file_type().is_symlink() {
                    return Err(AppError::new(
                        "داخل کش Mist لینک نمادین وجود دارد؛ برای ایمنی رد شد",
                        "Mist cache contains a symlink; skipped for safety",
                    ));
                }
            }
        }
    } else {
        return Err(AppError::new(
            "محتوای کش Mist خوانده نشد",
            "Mist cache contents could not be read",
        ));
    }
    Ok(())
}

#[cfg(not(unix))]
pub fn validate_mist_cache(_path: &Path, _shared_root: &Path) -> Result<(), AppError> {
    Err(AppError::new(
        "اعتبارسنجی کش Mist فقط در macOS انجام می‌شود",
        "Mist cache validation is macOS-only",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_allowlist_accepts_only_cache_leaves() {
        let home = Path::new("/Users/mori");
        assert_eq!(
            browser_of_cache_path(
                &home.join("Library/Application Support/Microsoft Edge/Default/Cache"),
                home
            ),
            Some(BrowserKind::Edge)
        );
        assert_eq!(
            browser_of_cache_path(
                &home.join("Library/Caches/Microsoft Edge/Default/Code Cache"),
                home
            ),
            Some(BrowserKind::Edge)
        );
        assert_eq!(
            browser_of_cache_path(
                &home.join("Library/Application Support/Google/Chrome/Profile 1/GPUCache"),
                home
            ),
            Some(BrowserKind::Chrome)
        );
        assert_eq!(
            browser_of_cache_path(
                &home.join("Library/Caches/Firefox/Profiles/abc.default-release/cache2"),
                home
            ),
            Some(BrowserKind::Firefox)
        );
        assert_eq!(
            browser_of_cache_path(&home.join("Library/Caches/com.apple.Safari"), home),
            Some(BrowserKind::Safari)
        );
    }

    #[test]
    fn browser_allowlist_rejects_profile_data() {
        let home = Path::new("/Users/mori");
        for bad in [
            "Library/Application Support/Microsoft Edge/Default/Login Data",
            "Library/Application Support/Microsoft Edge/Default/Cookies",
            "Library/Application Support/Google/Chrome/Default/Bookmarks",
            "Library/Application Support/Google/Chrome/Default/History",
            "Library/Application Support/Firefox/Profiles/abc/places.sqlite",
            "Library/Application Support/Firefox/Profiles/abc/key4.db",
            "Library/Application Support/Firefox/Profiles/abc/logins.json",
            "Library/Application Support/Google/Chrome/Default/IndexedDB",
            "Library/Application Support/Microsoft Edge/Default",
            "Library/Caches/com.apple.Safari/Cookies",
            "Library/Application Support/Google/Chrome/Default/Cache/SubDir",
            "Library/Caches/Firefox/Profiles/abc.default/cache2/nested",
            "Library/Caches/OtherBrowser/Default/Cache",
        ] {
            assert_eq!(
                browser_of_cache_path(&home.join(bad), home),
                None,
                "must reject {bad}"
            );
        }
    }

    #[test]
    fn atomic_bundles_are_recognized_case_insensitively() {
        for n in [
            "Safari.app",
            "Photos.PHOTOSLIBRARY",
            "Edit.fcpbundle",
            "Win11.pvm",
            "VM.vmwarevm",
            "disk.hdd",
            "slot.macvm",
            "snap.pvmp",
            "x.hds",
            "win.vmbundle",
        ] {
            assert!(is_atomic_bundle_name(n), "{n} should be atomic");
        }
        assert!(!is_atomic_bundle_name("my-app"));
        assert!(!is_atomic_bundle_name("cache"));
    }

    #[test]
    fn forbidden_components_detected_after_normalization() {
        assert!(is_forbidden_component("Login Data"));
        assert!(is_forbidden_component("cookies"));
        assert!(is_forbidden_component("Key4.DB"));
        assert!(is_forbidden_component("places.sqlite"));
        assert!(is_forbidden_component("IndexedDB"));
        assert!(!is_forbidden_component("Cache"));
    }

    #[test]
    fn apfs_key_handles_case_and_unicode_normalization() {
        assert_eq!(
            apfs_key(Path::new("/Users/mori/Report.TXT")),
            apfs_key(Path::new("/Users/mori/report.txt"))
        );
        // Composed vs decomposed Unicode (APFS normalization-insensitivity).
        let composed = "/Users/mori/Caf\u{00e9}/گزارش";
        let decomposed = "/Users/mori/Cafe\u{0301}/گزارش";
        assert_ne!(composed, decomposed);
        assert_eq!(apfs_key(Path::new(composed)), apfs_key(Path::new(decomposed)));
    }

    #[test]
    fn duplicate_root_rules() {
        let home = Path::new("/Users/mori");
        let volumes = Path::new("/Volumes");
        assert!(validate_duplicate_root(&home.join("Downloads"), home, volumes).is_ok());
        assert!(validate_duplicate_root(&home.join("Documents/photos"), home, volumes).is_ok());
        assert!(validate_duplicate_root(Path::new("/Volumes/Ext/Backup"), home, volumes).is_ok());
        assert!(validate_duplicate_root(home, home, volumes).is_err());
        assert!(validate_duplicate_root(&home.join("Library/Caches"), home, volumes).is_err());
        assert!(validate_duplicate_root(&home.join(".Trash"), home, volumes).is_err());
        assert!(validate_duplicate_root(&home.join("Downloads/My.app"), home, volumes).is_err());
        assert!(validate_duplicate_root(Path::new("/etc"), home, volumes).is_err());
    }

    #[test]
    fn protected_paths_and_ancestors() {
        let home = Path::new("/Users/mori");
        assert!(is_protected_path(&home.join("Library/Mail"), home));
        assert!(is_protected_path(&home.join("Library/Mail/V10/x"), home));
        assert!(!is_protected_path(&home.join("Library/Caches/Foo"), home));
        assert!(is_ancestor_of_protected(home.join("Library").as_path(), home));
        assert!(!is_ancestor_of_protected(
            home.join("Library/Caches/Foo").as_path(),
            home
        ));
    }

    #[test]
    fn orphan_shapes() {
        let home = Path::new("/Users/mori");
        assert_eq!(
            orphan_app_support_name(&home.join("Library/Application Support/Topaz Labs"), home),
            Some("Topaz Labs".to_string())
        );
        assert_eq!(
            orphan_caches_name(&home.join("Library/Caches/com.example.app"), home),
            Some("com.example.app".to_string())
        );
        assert_eq!(
            orphan_app_support_name(&home.join("Library/Application Support/a/b"), home),
            None
        );
        assert!(is_apple_or_system_name("com.apple.Safari"));
        assert!(is_apple_or_system_name("Apple"));
        assert!(!is_apple_or_system_name("Topaz Labs"));
    }
}

//! Safe POSIX shell quoting for preview/manual commands.
//!
//! Every path shown in the mini-terminal or copied to the clipboard is
//! single-quoted with `'` escaped as `'\''`. Paths that are not absolute UTF-8
//! or that contain control characters (newlines, tabs, NUL, …) or `..`
//! traversal components are rejected instead of being quoted.

use crate::text::AppError;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathReject {
    NonUtf8,
    Empty,
    NotAbsolute,
    ControlChar,
    ParentTraversal,
}

impl PathReject {
    pub fn to_app_error(&self) -> AppError {
        match self {
            PathReject::NonUtf8 => AppError::new(
                "مسیر شامل کاراکترهای غیر UTF-8 است و رد شد",
                "Path contains non-UTF-8 bytes and was rejected",
            ),
            PathReject::Empty => AppError::new("مسیر خالی است", "Path is empty"),
            PathReject::NotAbsolute => AppError::new(
                "فقط مسیرهای مطلق مجاز هستند",
                "Only absolute paths are allowed",
            ),
            PathReject::ControlChar => AppError::new(
                "مسیر شامل کاراکتر کنترلی (مثل خط جدید یا تب) است و رد شد",
                "Path contains a control character (newline, tab, …) and was rejected",
            ),
            PathReject::ParentTraversal => AppError::new(
                "مسیر شامل بخش «..» است و رد شد",
                "Path contains a `..` traversal component and was rejected",
            ),
        }
    }
}

/// Validate a path string: absolute, non-empty UTF-8, no control characters,
/// no `.`/`..` components.
pub fn validate_path_str(s: &str) -> Result<(), PathReject> {
    if s.is_empty() {
        return Err(PathReject::Empty);
    }
    if !s.starts_with('/') {
        return Err(PathReject::NotAbsolute);
    }
    if s.chars().any(|c| c.is_control()) {
        return Err(PathReject::ControlChar);
    }
    if s.split('/').any(|c| c == ".." || c == ".") {
        return Err(PathReject::ParentTraversal);
    }
    Ok(())
}

pub fn validate_path(path: &Path) -> Result<&str, PathReject> {
    let s = path.to_str().ok_or(PathReject::NonUtf8)?;
    validate_path_str(s)?;
    Ok(s)
}

/// Quote an already validated path string with POSIX single quotes.
/// Every `'` becomes `'\''`.
fn quote_validated(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for ch in s.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

/// POSIX single-quote helper: `shq(path)` returns `'…'` with `'` -> `'\''`.
/// Rejects non-UTF-8, relative paths, control characters and `..`.
pub fn shq(path: &Path) -> Result<String, PathReject> {
    let s = validate_path(path)?;
    Ok(quote_validated(s))
}

/// Minimal POSIX word splitter that understands single quotes and backslash
/// escapes outside quotes. Used by tests (and by the `copy_matches_run` proof)
/// to verify that the emitted command decodes back to the exact same paths.
pub fn parse_shell_words(cmd: &str) -> Result<Vec<String>, String> {
    let mut words: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_word = false;
    let mut in_single = false;
    let mut chars = cmd.chars();
    while let Some(c) = chars.next() {
        if in_single {
            if c == '\'' {
                in_single = false;
            } else {
                cur.push(c);
            }
        } else {
            match c {
                '\'' => {
                    in_single = true;
                    in_word = true;
                }
                '\\' => {
                    // Backslash escape outside quotes: next character is literal.
                    match chars.next() {
                        Some(next) => {
                            cur.push(next);
                            in_word = true;
                        }
                        None => return Err("dangling backslash".to_string()),
                    }
                }
                ' ' | '\t' | '\n' => {
                    if in_word {
                        words.push(std::mem::take(&mut cur));
                        in_word = false;
                    }
                }
                _ => {
                    cur.push(c);
                    in_word = true;
                }
            }
        }
    }
    if in_single {
        return Err("unterminated single quote".to_string());
    }
    if in_word {
        words.push(cur);
    }
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::path::PathBuf;

    fn roundtrip(p: &str) -> String {
        let q = shq(&PathBuf::from(p)).expect("path should be accepted");
        let words = parse_shell_words(&q).expect("quoted word must parse");
        assert_eq!(words.len(), 1, "exactly one shell word expected");
        assert_eq!(words[0], p, "decoded path must equal original");
        q
    }

    #[test]
    fn spaces_are_quoted() {
        let q = roundtrip("/Users/mori/My Folder/File Name.txt");
        assert_eq!(q, "'/Users/mori/My Folder/File Name.txt'");
    }

    #[test]
    fn persian_unicode_is_quoted() {
        let p = "/Users/mori/گزارش‌های نهایی/فایل ۱.txt";
        let q = roundtrip(p);
        assert!(q.starts_with('\'') && q.ends_with('\''));
    }

    #[test]
    fn apostrophe_is_escaped() {
        let p = "/Users/mori/it's here.txt";
        let q = roundtrip(p);
        assert_eq!(q, "'/Users/mori/it'\\''s here.txt'");
        // The apostrophe must be emitted as the close-quote + escape + reopen sequence.
        assert!(q.contains("'\\''"));
        assert!(!q.contains("it's"));
    }

    #[test]
    fn command_substitution_is_inert() {
        let q = roundtrip("/Users/mori/$(rm -rf ~).txt");
        assert!(q.starts_with('\''));
        let q2 = roundtrip("/Users/mori/`id`.txt");
        assert!(q2.starts_with('\''));
        let words = parse_shell_words(&q).unwrap();
        assert_eq!(words[0], "/Users/mori/$(rm -rf ~).txt");
    }

    #[test]
    fn newline_and_tab_are_rejected() {
        let nl = PathBuf::from("/Users/mori/bad\nname.txt");
        assert_eq!(shq(&nl), Err(PathReject::ControlChar));
        let tab = PathBuf::from("/Users/mori/bad\tname.txt");
        assert_eq!(shq(&tab), Err(PathReject::ControlChar));
        let cr = PathBuf::from("/Users/mori/bad\rname.txt");
        assert_eq!(shq(&cr), Err(PathReject::ControlChar));
    }

    #[test]
    fn relative_and_traversal_are_rejected() {
        assert_eq!(shq(Path::new("relative/path")), Err(PathReject::NotAbsolute));
        assert_eq!(shq(Path::new("")), Err(PathReject::Empty));
        assert_eq!(
            shq(Path::new("/Users/mori/../etc/passwd")),
            Err(PathReject::ParentTraversal)
        );
        assert_eq!(
            shq(Path::new("/Users/mori/./x")),
            Err(PathReject::ParentTraversal)
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_is_rejected() {
        use std::os::unix::ffi::OsStringExt;
        let os = OsString::from_vec(vec![b'/', b'U', b's', 0xff, b'x']);
        let p = PathBuf::from(os);
        assert_eq!(shq(&p), Err(PathReject::NonUtf8));
    }

    #[test]
    fn parse_rejects_unterminated_quote() {
        assert!(parse_shell_words("'abc").is_err());
    }
}

//! Relative paths used by the framework.
//!
//! Every path the framework records or writes is relative to an explicit root
//! (the workspace root) and uses `/` as separator. The library never reads the
//! current working directory, so its output does not depend on where it runs
//! (GEN-01). Paths are restricted to a portable character set that is also a
//! subset of the `relPath` pattern of evidence-v0, so they can be copied into
//! evidence records unchanged.

use std::path::{Path, PathBuf};

/// Maximum length of a relative path (same as evidence-v0 `relPath`).
pub const MAX_LEN: usize = 512;

/// Check a relative path: non-empty, at most [`MAX_LEN`] bytes, characters
/// `A-Z a-z 0-9 . _ - /` only, no leading or trailing `/`, no empty, `.` or
/// `..` segment. Absolute paths, drive letters, `~` and backslashes are
/// therefore rejected.
pub fn check(p: &str) -> Result<(), String> {
    if p.is_empty() {
        return Err("empty path".into());
    }
    if p.len() > MAX_LEN {
        return Err(format!("path longer than {MAX_LEN} bytes"));
    }
    if let Some(c) = p
        .chars()
        .find(|c| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/')))
    {
        return Err(format!(
            "character {c:?} is not allowed (use A-Z a-z 0-9 . _ - / only)"
        ));
    }
    for seg in p.split('/') {
        if seg.is_empty() {
            return Err("absolute path or empty segment".into());
        }
        if seg == "." || seg == ".." {
            return Err(format!("segment {seg:?} is not allowed"));
        }
    }
    Ok(())
}

/// `true` if `p` equals `dir` or lies below it (both relative, checked paths).
pub fn is_within(p: &str, dir: &str) -> bool {
    p == dir || (p.len() > dir.len() && p.starts_with(dir) && p.as_bytes()[dir.len()] == b'/')
}

/// Join a checked relative path onto a root directory.
pub fn join(root: &Path, rel: &str) -> PathBuf {
    let mut out = root.to_path_buf();
    for seg in rel.split('/') {
        out.push(seg);
    }
    out
}

/// Join two relative paths with `/`.
pub fn concat(dir: &str, rel: &str) -> String {
    format!("{dir}/{rel}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_relative_paths() {
        for p in [
            "a",
            "generated/lighting/state.mmd",
            "x-1_2.json",
            ".hidden/a",
        ] {
            assert_eq!(check(p), Ok(()), "{p}");
        }
    }

    #[test]
    fn rejects_unsafe_paths() {
        for p in [
            "", "/abs", "a//b", "a/", "../a", "a/../b", "./a", "C:/x", "~/x", "a\\b", "a b", "ä",
        ] {
            assert!(check(p).is_err(), "{p:?} accepted");
        }
        assert!(check(&"a".repeat(MAX_LEN + 1)).is_err());
    }

    #[test]
    fn within() {
        assert!(is_within("gen/a", "gen"));
        assert!(is_within("gen", "gen"));
        assert!(!is_within("generated/a", "gen"));
        assert!(!is_within("a/gen", "gen"));
    }
}

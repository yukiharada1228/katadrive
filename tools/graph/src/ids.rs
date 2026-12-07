//! String patterns of `docs/schemas/graph-v0.schema.json`, written out by hand
//! (no regex engine). Each function mirrors one `pattern` of the schema.

use crate::model::NodeKind;

/// File extensions that must not appear in an ID (schema `$defs/nodeId`).
const FORBIDDEN_EXTENSIONS: [&str; 14] = [
    "rs", "c", "h", "hpp", "md", "csv", "json", "jsonl", "toml", "mmd", "dot", "yml", "yaml", "txt",
];

fn is_id_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_.:/{}<>,-".contains(c)
}

/// Check a stable node ID (graph.md §5.1, schema `$defs/nodeId`). Returns the
/// reason when the ID is not acceptable.
pub fn node_id_problem(id: &str) -> Option<String> {
    if id.chars().count() > 512 {
        return Some("longer than 512 characters".into());
    }
    let Some((prefix, key)) = id.split_once(':') else {
        return Some("missing '<kind prefix>:'".into());
    };
    if NodeKind::from_prefix(prefix).is_none() {
        return Some(format!("unknown kind prefix '{prefix}'"));
    }
    let mut chars = key.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphanumeric() || c == '_' => {}
        _ => return Some("key must start with [A-Za-z0-9_]".into()),
    }
    if let Some(c) = chars.find(|&c| !is_id_char(c)) {
        return Some(format!("character {c:?} is not allowed"));
    }
    // Forbidden forms (schema `not.anyOf`).
    let b = id.as_bytes();
    for (i, _) in id.match_indices('.') {
        let rest = &id[i + 1..];
        for ext in FORBIDDEN_EXTENSIONS {
            if let Some(after) = rest.strip_prefix(ext)
                && (after.is_empty() || after.starts_with(['/', ':', '#', '{', '}', ',', '<', '>']))
            {
                return Some(format!("contains a file name with extension '.{ext}'"));
            }
        }
    }
    if b.windows(3)
        .any(|w| w[0] == b'#' && w[1] == b'L' && w[2].is_ascii_digit())
    {
        return Some("contains a line reference '#L<n>'".into());
    }
    let digits = b.iter().rev().take_while(|c| c.is_ascii_digit()).count();
    if digits > 0 && digits < b.len() {
        let colon = b.len() - digits - 1;
        if b[colon] == b':' && (colon == 0 || b[colon - 1] != b':') {
            return Some("ends with a line number ':<n>'".into());
        }
    }
    let lower = b.iter().take_while(|c| c.is_ascii_lowercase()).count();
    if lower > 0 && b[lower..].starts_with(b":/") {
        return Some("key is an absolute path".into());
    }
    if b.windows(4)
        .any(|w| w[0] == b':' && w[1].is_ascii_alphabetic() && w[2] == b':' && w[3] == b'/')
    {
        return Some("contains a Windows drive letter path".into());
    }
    if id.contains("//") {
        return Some("contains '//'".into());
    }
    None
}

/// Requirement IDs: `^req:[A-Z][A-Z0-9]*(-[A-Z0-9]+)*(\.[0-9]+)*$`.
pub fn requirement_id_ok(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("req:") else {
        return false;
    };
    let (head, tail) = match rest.split_once('.') {
        Some((h, t)) => (h, Some(t)),
        None => (rest, None),
    };
    let mut segs = head.split('-');
    let first = segs.next().unwrap_or("");
    let first_ok = first.starts_with(|c: char| c.is_ascii_uppercase())
        && first
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    let rest_ok = segs.all(|s| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    });
    let tail_ok = tail.is_none_or(|t| {
        t.split('.')
            .all(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
    });
    first_ok && rest_ok && tail_ok
}

/// Repository-relative POSIX path (schema `$defs/repoPath`).
pub fn repo_path_ok(p: &str) -> bool {
    if p.chars().count() > 1024 {
        return false;
    }
    p.split('/').all(|seg| {
        let seg = seg.strip_prefix('.').unwrap_or(seg);
        let mut cs = seg.chars();
        matches!(cs.next(), Some(c) if c.is_ascii_alphanumeric() || c == '_')
            && cs.all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
    })
}

/// Extractor IDs and evidence methods: `^[a-z][a-z0-9\-]*$`.
pub fn token_ok(s: &str) -> bool {
    let mut cs = s.chars();
    matches!(cs.next(), Some(c) if c.is_ascii_lowercase())
        && cs.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Attribute names: `^[a-z][a-z0-9_]*$`.
pub fn attr_name_ok(s: &str) -> bool {
    let mut cs = s.chars();
    matches!(cs.next(), Some(c) if c.is_ascii_lowercase())
        && cs.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn numeric_ok(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()) && (s == "0" || !s.starts_with('0'))
}

/// Extractor versions: SemVer core with an optional pre-release suffix.
pub fn semver_ok(s: &str) -> bool {
    let (core, pre) = match s.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (s, None),
    };
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|p| numeric_ok(p))
        && pre.is_none_or(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-".contains(c))
        })
}

/// `schema_version`: `^0\.1\.(0|[1-9][0-9]*)$`.
pub fn schema_version_ok(s: &str) -> bool {
    s.strip_prefix("0.1.").is_some_and(numeric_ok)
}

/// Node fingerprint: `^sha256:[0-9a-f]{64}$`.
pub fn fingerprint_ok(s: &str) -> bool {
    s.strip_prefix("sha256:").is_some_and(|h| {
        h.len() == 64
            && h.bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    })
}

/// Prefix of an ID (`fn` for `fn:a::b`), or the empty string.
pub fn prefix_of(id: &str) -> &str {
    id.split_once(':').map_or("", |(p, _)| p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_ids() {
        for ok in [
            "fn:kd_lighting_domain::decide",
            "tr:lighting/T-068",
            "req:LGT-003.2",
            "build:kd-lighting-domain/lib",
            "fn:a::{b::C}::d",
            "test:golden/lighting/S06",
            "type:a::B<c>",
            "config:x",
            "fn:a::b2",
        ] {
            assert_eq!(node_id_problem(ok), None, "{ok}");
        }
        for bad in [
            "fn:src/lib.rs",
            "fn:a.rs::b",
            "fn:doc.md#x",
            "fn:a:12",
            "fn:/abs/path",
            "fn:C:/work/lib",
            "fn:a//b",
            "fn:a b",
            "fn:~x",
            "foo:x",
            "fn:",
            "fn:-x",
            "fn:a\\b",
            "test:x.jsonl",
            "fn:x.hpp",
        ] {
            assert!(node_id_problem(bad).is_some(), "{bad}");
        }
        // `::` followed by digits is a tuple-field path, not a line number.
        assert_eq!(node_id_problem("field:a::T::0"), None);
        // An extension not in the list is allowed.
        assert_eq!(node_id_problem("fn:a.rsx"), None);
    }

    #[test]
    fn other_patterns() {
        assert!(requirement_id_ok("req:LGT-003.2"));
        assert!(requirement_id_ok("req:DDD-01"));
        assert!(requirement_id_ok("req:EX-001.1.4"));
        assert!(!requirement_id_ok("req:lgt-003"));
        assert!(!requirement_id_ok("req:LGT-003."));
        assert!(!requirement_id_ok("req:LGT--3"));
        assert!(repo_path_ok("examples/cabin-lighting/domain/Cargo.toml"));
        assert!(repo_path_ok(".github/workflows/x.yml"));
        assert!(!repo_path_ok("/etc/passwd"));
        assert!(!repo_path_ok("a/../b"));
        assert!(!repo_path_ok("a//b"));
        assert!(!repo_path_ok("C:/x"));
        assert!(!repo_path_ok("a\\b"));
        assert!(semver_ok("0.1.0"));
        assert!(semver_ok("1.2.3-rc.1"));
        assert!(!semver_ok("01.2.3"));
        assert!(!semver_ok("1.2"));
        assert!(schema_version_ok("0.1.0"));
        assert!(schema_version_ok("0.1.12"));
        assert!(!schema_version_ok("0.2.0"));
        assert!(!schema_version_ok("0.1.01"));
        assert!(fingerprint_ok(&format!("sha256:{}", "a".repeat(64))));
        assert!(!fingerprint_ok(&format!("sha256:{}", "A".repeat(64))));
        assert!(token_ok("design-document"));
        assert!(!token_ok("Design"));
        assert!(attr_name_ok("next_state"));
        assert!(!attr_name_ok("nextState"));
    }
}

//! Reading `cargo metadata --format-version 1 --no-deps` (ADR-0011 decision 1,
//! CLI contract CG-7) into the facts the extractor needs: packages, build
//! targets, features and declared dependencies. The JSON is read with the
//! strict reader of this crate; no other JSON library is used.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::json::{self, Value};

use super::ExtractError;

/// One declared dependency of a package.
#[derive(Debug, Clone)]
pub struct Dependency {
    /// Package name of the dependency.
    pub name: String,
    /// Name of the dependency in the manifest (`rename`, else the package
    /// name). Features refer to optional dependencies by this name.
    pub key: String,
    /// Crate name used in paths (`rename`, else the package name with `-` -> `_`).
    pub crate_name: String,
    /// `None` = normal, `Some("dev")`, `Some("build")`.
    pub kind: Option<String>,
    pub optional: bool,
    /// Platform condition (`cfg(...)` or a target triple).
    pub target: Option<String>,
}

/// One Cargo build target.
#[derive(Debug, Clone)]
pub struct Target {
    pub name: String,
    pub kind: Vec<String>,
    pub crate_types: Vec<String>,
    pub src_path: PathBuf,
    pub edition: String,
    pub required_features: Vec<String>,
}

impl Target {
    /// Normalized target kind used in BuildTarget IDs and attributes.
    pub fn kind_name(&self) -> &str {
        const LIB_KINDS: [&str; 6] = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];
        if self.kind.iter().any(|k| LIB_KINDS.contains(&k.as_str())) {
            return "lib";
        }
        self.kind.first().map(String::as_str).unwrap_or("unknown")
    }

    /// Crate name of the target (`-` -> `_`).
    pub fn crate_name(&self) -> String {
        self.name.replace('-', "_")
    }
}

#[derive(Debug, Clone)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub manifest_path: PathBuf,
    pub targets: Vec<Target>,
    pub features: BTreeMap<String, Vec<String>>,
    pub dependencies: Vec<Dependency>,
    /// `[package.metadata.katadrive] layer` (ADR-0004 §2), if present.
    pub layer: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Metadata {
    pub packages: Vec<Package>,
    /// Names of the workspace member packages.
    pub workspace_members: Vec<String>,
    pub workspace_root: PathBuf,
}

/// Run `cargo metadata` for `manifest_path` without resolving dependencies and
/// without network access. Uses `$CARGO` when set (as inside `cargo run` and
/// `cargo test`), else `cargo` on `PATH`.
pub fn run_cargo_metadata(manifest_path: &Path) -> Result<Vec<u8>, ExtractError> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let out = Command::new(cargo)
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .arg("--manifest-path")
        .arg(manifest_path)
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .map_err(|e| ExtractError::Cargo(format!("cannot run cargo: {}", e.kind())))?;
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr);
        return Err(ExtractError::Cargo(format!(
            "cargo metadata failed: {}",
            msg.lines()
                .find(|l| l.contains("error"))
                .unwrap_or("")
                .trim()
        )));
    }
    Ok(out.stdout)
}

fn bad(msg: impl Into<String>) -> ExtractError {
    ExtractError::Cargo(format!("unexpected cargo metadata: {}", msg.into()))
}

fn obj<'a>(v: &'a Value, what: &str) -> Result<&'a BTreeMap<String, Value>, ExtractError> {
    match v {
        Value::Object(m) => Ok(m),
        _ => Err(bad(format!("{what} is not an object"))),
    }
}

fn get_str(m: &BTreeMap<String, Value>, k: &str) -> Result<String, ExtractError> {
    match m.get(k) {
        Some(Value::Str(s)) => Ok(s.clone()),
        _ => Err(bad(format!("missing string '{k}'"))),
    }
}

fn opt_str(m: &BTreeMap<String, Value>, k: &str) -> Option<String> {
    match m.get(k) {
        Some(Value::Str(s)) => Some(s.clone()),
        _ => None,
    }
}

fn str_list(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| match x {
                Value::Str(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// Parse the JSON printed by `cargo metadata --format-version 1`.
pub fn parse_metadata(raw: &[u8]) -> Result<Metadata, ExtractError> {
    let v = json::parse(raw).map_err(|e| bad(e.to_string()))?;
    let root = obj(&v, "document")?;
    match root.get("version") {
        Some(Value::Int(1)) => {}
        _ => return Err(bad("format version is not 1")),
    }
    let mut packages = Vec::new();
    let mut id_to_name = BTreeMap::new();
    let Some(Value::Array(pkgs)) = root.get("packages") else {
        return Err(bad("missing 'packages'"));
    };
    for p in pkgs {
        let p = obj(p, "package")?;
        let name = get_str(p, "name")?;
        id_to_name.insert(get_str(p, "id")?, name.clone());
        let mut targets = Vec::new();
        if let Some(Value::Array(ts)) = p.get("targets") {
            for t in ts {
                let t = obj(t, "target")?;
                targets.push(Target {
                    name: get_str(t, "name")?,
                    kind: str_list(t.get("kind")),
                    crate_types: str_list(t.get("crate_types")),
                    src_path: PathBuf::from(get_str(t, "src_path")?),
                    edition: opt_str(t, "edition").unwrap_or_default(),
                    required_features: str_list(t.get("required-features")),
                });
            }
        }
        let mut features = BTreeMap::new();
        if let Some(Value::Object(fs)) = p.get("features") {
            for (k, vals) in fs {
                features.insert(k.clone(), str_list(Some(vals)));
            }
        }
        let mut dependencies = Vec::new();
        if let Some(Value::Array(ds)) = p.get("dependencies") {
            for d in ds {
                let d = obj(d, "dependency")?;
                let name = get_str(d, "name")?;
                let key = opt_str(d, "rename").unwrap_or_else(|| name.clone());
                let crate_name = key.replace('-', "_");
                dependencies.push(Dependency {
                    name,
                    key,
                    crate_name,
                    kind: opt_str(d, "kind"),
                    optional: matches!(d.get("optional"), Some(Value::Bool(true))),
                    target: opt_str(d, "target"),
                });
            }
        }
        let layer = match p.get("metadata") {
            Some(Value::Object(m)) => match m.get("katadrive") {
                Some(Value::Object(k)) => opt_str(k, "layer"),
                _ => None,
            },
            _ => None,
        };
        packages.push(Package {
            name,
            version: get_str(p, "version")?,
            manifest_path: PathBuf::from(get_str(p, "manifest_path")?),
            targets,
            features,
            dependencies,
            layer,
        });
    }
    let workspace_members = str_list(root.get("workspace_members"))
        .into_iter()
        .filter_map(|id| id_to_name.get(&id).cloned())
        .collect();
    Ok(Metadata {
        packages,
        workspace_members,
        workspace_root: PathBuf::from(get_str(root, "workspace_root")?),
    })
}

/// Enabled features and optional dependencies of a package for a feature
/// request, following Cargo's rules for the `[features]` table: `dep:x`
/// enables the optional dependency `x`; `x/y` enables dependency `x` (and its
/// implicit feature `x` when it exists) and `x?/y` does not enable `x`; any
/// other value is a feature of the same package.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeatureSet {
    pub features: BTreeSet<String>,
    pub optional_deps: BTreeSet<String>,
}

pub fn resolve_features(
    pkg: &Package,
    requested: &[String],
    default_features: bool,
    all_features: bool,
) -> Result<FeatureSet, ExtractError> {
    let optional: BTreeSet<&str> = pkg
        .dependencies
        .iter()
        .filter(|d| d.optional)
        .map(|d| d.key.as_str())
        .collect();
    let mut out = FeatureSet::default();
    let mut todo: Vec<String> = Vec::new();
    if all_features {
        todo.extend(pkg.features.keys().cloned());
        out.optional_deps
            .extend(optional.iter().map(|s| s.to_string()));
    } else {
        if default_features && pkg.features.contains_key("default") {
            todo.push("default".into());
        }
        for r in requested {
            // `pkg/feature` applies only to that package and must exist there;
            // a plain feature applies to every selected package that has it
            // (the caller checks that at least one has it).
            let (r, qualified) = match r.split_once('/') {
                Some((p, f)) if p == pkg.name => (f.to_string(), true),
                Some(_) => continue,
                None => (r.clone(), false),
            };
            if pkg.features.contains_key(&r) {
                todo.push(r);
            } else if optional.contains(r.as_str()) {
                out.optional_deps.insert(r);
            } else if qualified {
                return Err(ExtractError::Usage(format!(
                    "package '{}' has no feature '{r}'",
                    pkg.name
                )));
            }
        }
    }
    while let Some(f) = todo.pop() {
        if !out.features.insert(f.clone()) {
            continue;
        }
        for v in pkg.features.get(&f).into_iter().flatten() {
            if let Some(dep) = v.strip_prefix("dep:") {
                out.optional_deps.insert(dep.to_string());
            } else if let Some((dep, _)) = v.split_once('/') {
                // `dep?/feature` (weak) does not enable the dependency.
                if !dep.ends_with('?') {
                    if optional.contains(dep) {
                        out.optional_deps.insert(dep.to_string());
                    }
                    if pkg.features.contains_key(dep) {
                        todo.push(dep.to_string());
                    }
                }
            } else if pkg.features.contains_key(v) {
                todo.push(v.clone());
            } else if optional.contains(v.as_str()) {
                out.optional_deps.insert(v.clone());
            }
        }
    }
    // An implicit feature of an optional dependency enables it.
    for f in &out.features {
        if optional.contains(f.as_str()) {
            out.optional_deps.insert(f.clone());
        }
    }
    Ok(out)
}

/// `channel` of `rust-toolchain.toml` (or of the legacy `rust-toolchain`
/// file) in `dir`, read with a line scan (no TOML library).
pub fn toolchain_channel(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("rust-toolchain.toml"))
        .or_else(|_| std::fs::read_to_string(dir.join("rust-toolchain")))
        .ok()?;
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("channel")
            && let Some(v) = rest.trim().strip_prefix('=')
        {
            let v = v.split('#').next().unwrap_or("").trim();
            return Some(v.trim_matches('"').to_string());
        }
    }
    let first = text.lines().next()?.trim();
    (!first.is_empty() && !first.starts_with('[')).then(|| first.to_string())
}

/// Host triple from `rustc -vV` (used only when the target is `host`).
pub fn host_triple() -> Result<String, ExtractError> {
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let out = Command::new(rustc)
        .arg("-vV")
        .output()
        .map_err(|e| ExtractError::Cargo(format!("cannot run rustc: {}", e.kind())))?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix("host: ").map(|h| h.trim().to_string()))
        .ok_or_else(|| ExtractError::Cargo("rustc -vV printed no host".into()))
}

/// Whether `feature` (plain or `pkg/feature`) names a feature or an optional
/// dependency of `pkg`.
pub fn has_feature(pkg: &Package, feature: &str) -> bool {
    let f = match feature.split_once('/') {
        Some((p, f)) if p == pkg.name => f,
        Some(_) => return false,
        None => feature,
    };
    pkg.features.contains_key(f) || pkg.dependencies.iter().any(|d| d.optional && d.key == f)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(features: &[(&str, &[&str])], optional: &[&str]) -> Package {
        Package {
            name: "p".into(),
            version: "0.0.0".into(),
            manifest_path: "Cargo.toml".into(),
            targets: vec![],
            features: features
                .iter()
                .map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect()))
                .collect(),
            dependencies: optional
                .iter()
                .map(|n| Dependency {
                    name: n.to_string(),
                    key: n.to_string(),
                    crate_name: n.to_string(),
                    kind: None,
                    optional: true,
                    target: None,
                })
                .collect(),
            layer: None,
        }
    }

    fn set(xs: &[&str]) -> BTreeSet<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn closure_follows_cargo_rules() {
        let p = pkg(
            &[
                ("default", &["base"]),
                ("base", &[]),
                ("extra", &["base", "dep:opt", "other?/x"]),
                ("all", &["extra", "opt2/y"]),
            ],
            &["opt", "opt2", "other"],
        );
        let r = resolve_features(&p, &[], true, false).unwrap();
        assert_eq!(r.features, set(&["base", "default"]));
        let r = resolve_features(&p, &["all".into()], false, false).unwrap();
        assert_eq!(r.features, set(&["all", "base", "extra"]));
        assert_eq!(r.optional_deps, set(&["opt", "opt2"]));
        let r = resolve_features(&p, &[], false, false).unwrap();
        assert!(r.features.is_empty());
        assert!(resolve_features(&p, &["p/nope".into()], true, false).is_err());
        let r = resolve_features(&p, &["nope".into()], false, false).unwrap();
        assert!(
            r.features.is_empty(),
            "plain unknown features are checked by the caller"
        );
        let r = resolve_features(&p, &["q/extra".into()], false, false).unwrap();
        assert!(r.features.is_empty());
    }
}

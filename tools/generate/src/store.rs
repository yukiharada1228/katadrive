//! The dedicated output directory: staleness check and writing
//! (docs/architecture/generation.md §3, §5).
//!
//! A file in the output directory is *generated* if it carries a valid
//! provenance header whose `artifact:` equals its own path (or, for JSON and
//! CSV, if its sidecar `<path>.provenance` does). Every other file, including a
//! symbolic link, is *hand-written*. Rules:
//!
//! - [`check`] never writes. It reports `up_to_date`, `stale`, `missing` and
//!   `extra` (docs/cli/contract.md §3.4).
//! - [`write`] first decides every action, and refuses the whole run (nothing
//!   is written) if it would overwrite or delete a hand-written file or a
//!   generated file whose body was edited after generation, or if a
//!   hand-written file lies in the output directory. Each file is then
//!   replaced atomically (temporary file in the same directory, then rename).
//!   Generated files that the selected generators no longer produce are
//!   deleted. Files of generators that did not run are left alone.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;

use crate::provenance::{Provenance, SIDECAR_SUFFIX};
use crate::{Error, Plan, path, sha256_hex};

/// Status of one file (the values of docs/cli/contract.md §3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// `check`: the file equals the regenerated content.
    UpToDate,
    /// `check`: the file differs from the regenerated content.
    Stale,
    /// `check`: the file should exist but does not.
    Missing,
    /// `check`: a file that should not be in the output directory.
    Extra,
    /// `write`: the file was created or replaced.
    Written,
    /// `write`: the file already had the planned content.
    Unchanged,
    /// `write`: a generated file no longer produced was deleted.
    Deleted,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::UpToDate => "up_to_date",
            Status::Stale => "stale",
            Status::Missing => "missing",
            Status::Extra => "extra",
            Status::Written => "written",
            Status::Unchanged => "unchanged",
            Status::Deleted => "deleted",
        }
    }

    /// `true` for the statuses that make `--check` fail.
    pub fn is_problem(self) -> bool {
        matches!(self, Status::Stale | Status::Missing | Status::Extra)
    }
}

/// One line of a report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Path relative to the workspace root.
    pub path: String,
    pub status: Status,
    /// Why the file is stale or extra.
    pub detail: Option<&'static str>,
    /// SHA-256 of the planned content (absent for extra and deleted files).
    pub sha256: Option<String>,
}

/// Result of [`check`] or [`write`], sorted by path.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    pub entries: Vec<Entry>,
}

impl Report {
    /// `true` if no entry is stale, missing or extra.
    pub fn is_clean(&self) -> bool {
        !self.entries.iter().any(|e| e.status.is_problem())
    }

    pub fn count(&self, s: Status) -> usize {
        self.entries.iter().filter(|e| e.status == s).count()
    }
}

/// A file found in the output directory. `bytes` is `None` for anything that
/// is not a regular file (symbolic link, socket, ...).
struct Found {
    bytes: Option<Vec<u8>>,
}

#[derive(Debug, PartialEq, Eq)]
enum Ownership {
    Generated { generator: String, modified: bool },
    HandWritten,
}

fn io_err(p: &str, e: &std::io::Error) -> Error {
    Error::Io {
        path: p.to_string(),
        message: e.kind().to_string(),
    }
}

/// List every file below the output directory (paths relative to it).
fn scan(root: &Path, out_dir: &str) -> Result<BTreeMap<String, Found>, Error> {
    let mut found = BTreeMap::new();
    let top = path::join(root, out_dir);
    match std::fs::symlink_metadata(&top) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(found),
        Err(e) => return Err(io_err(out_dir, &e)),
        Ok(m) if !m.is_dir() => {
            return Err(Error::Input(format!(
                "output directory {out_dir} exists but is not a directory"
            )));
        }
        Ok(_) => {}
    }
    let mut stack = vec![String::new()];
    while let Some(rel_dir) = stack.pop() {
        let dir = if rel_dir.is_empty() {
            top.clone()
        } else {
            path::join(&top, &rel_dir)
        };
        let shown = if rel_dir.is_empty() {
            out_dir.to_string()
        } else {
            path::concat(out_dir, &rel_dir)
        };
        let rd = std::fs::read_dir(&dir).map_err(|e| io_err(&shown, &e))?;
        for ent in rd {
            let ent = ent.map_err(|e| io_err(&shown, &e))?;
            let name = ent.file_name().to_string_lossy().into_owned();
            let rel = if rel_dir.is_empty() {
                name
            } else {
                format!("{rel_dir}/{name}")
            };
            let meta = std::fs::symlink_metadata(ent.path())
                .map_err(|e| io_err(&path::concat(out_dir, &rel), &e))?;
            if meta.is_dir() {
                stack.push(rel);
            } else if meta.is_file() {
                let bytes = std::fs::read(ent.path())
                    .map_err(|e| io_err(&path::concat(out_dir, &rel), &e))?;
                found.insert(rel, Found { bytes: Some(bytes) });
            } else {
                found.insert(rel, Found { bytes: None });
            }
        }
    }
    Ok(found)
}

fn ownership(rel: &str, found: &BTreeMap<String, Found>) -> Ownership {
    let Some(bytes) = found.get(rel).and_then(|f| f.bytes.as_deref()) else {
        return Ownership::HandWritten;
    };
    if let Some(artifact) = rel.strip_suffix(SIDECAR_SUFFIX) {
        return match Provenance::parse_sidecar(bytes) {
            Some(p) if p.artifact == artifact => Ownership::Generated {
                generator: p.generator,
                modified: false,
            },
            _ => Ownership::HandWritten,
        };
    }
    if let Some((p, body)) = Provenance::parse_embedded(bytes) {
        return if p.artifact == rel {
            Ownership::Generated {
                modified: !p.body_matches(body),
                generator: p.generator,
            }
        } else {
            Ownership::HandWritten
        };
    }
    let sidecar = format!("{rel}{SIDECAR_SUFFIX}");
    if let Some(p) = found
        .get(&sidecar)
        .and_then(|f| f.bytes.as_deref())
        .and_then(Provenance::parse_sidecar)
        && p.artifact == rel
    {
        return Ownership::Generated {
            modified: !p.body_matches(bytes),
            generator: p.generator,
        };
    }
    Ownership::HandWritten
}

const D_OUTDATED: &str = "content differs from the regenerated file";
const D_EDITED: &str = "generated file edited by hand after generation";
const D_HAND: &str = "hand-written file (no valid provenance header)";
const D_GONE: &str = "generated file no longer produced";

/// Compare the plan with the output directory. Writes nothing.
pub fn check(root: &Path, plan: &Plan) -> Result<Report, Error> {
    let found = scan(root, &plan.out_dir)?;
    let names = plan.generator_names();
    let mut entries = Vec::new();
    for f in &plan.files {
        let (status, detail) = match found.get(&f.path) {
            None => (Status::Missing, None),
            Some(e) if e.bytes.as_deref() == Some(f.bytes.as_slice()) => (Status::UpToDate, None),
            Some(_) => match ownership(&f.path, &found) {
                Ownership::HandWritten => (Status::Stale, Some(D_HAND)),
                Ownership::Generated { modified: true, .. } => (Status::Stale, Some(D_EDITED)),
                Ownership::Generated { .. } => (Status::Stale, Some(D_OUTDATED)),
            },
        };
        entries.push(Entry {
            path: path::concat(&plan.out_dir, &f.path),
            status,
            detail,
            sha256: Some(sha256_hex(&f.bytes)),
        });
    }
    for rel in found.keys() {
        if plan.files.iter().any(|f| &f.path == rel) {
            continue;
        }
        let detail = match ownership(rel, &found) {
            Ownership::HandWritten => D_HAND,
            Ownership::Generated { generator, .. } if names.contains(generator.as_str()) => D_GONE,
            Ownership::Generated { .. } => continue, // another generator's file
        };
        entries.push(Entry {
            path: path::concat(&plan.out_dir, rel),
            status: Status::Extra,
            detail: Some(detail),
            sha256: None,
        });
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Report { entries })
}

/// Write the plan into the output directory (see the module documentation).
pub fn write(root: &Path, plan: &Plan) -> Result<Report, Error> {
    let found = scan(root, &plan.out_dir)?;
    let names = plan.generator_names();
    let refuse = |rel: &str, reason: &str| Error::RefusedOverwrite {
        path: path::concat(&plan.out_dir, rel),
        reason: reason.to_string(),
    };

    // Decide every action before touching anything.
    let mut to_write = Vec::new();
    let mut entries = Vec::new();
    for f in &plan.files {
        let status = match found.get(&f.path) {
            Some(e) if e.bytes.as_deref() == Some(f.bytes.as_slice()) => Status::Unchanged,
            None => Status::Written,
            Some(_) => match ownership(&f.path, &found) {
                Ownership::HandWritten => return Err(refuse(&f.path, D_HAND)),
                Ownership::Generated { modified: true, .. } => {
                    return Err(refuse(&f.path, D_EDITED));
                }
                Ownership::Generated { .. } => Status::Written,
            },
        };
        if status == Status::Written {
            to_write.push(f);
        }
        entries.push(Entry {
            path: path::concat(&plan.out_dir, &f.path),
            status,
            detail: None,
            sha256: Some(sha256_hex(&f.bytes)),
        });
    }
    let mut to_delete = Vec::new();
    for rel in found.keys() {
        if plan.files.iter().any(|f| &f.path == rel) {
            continue;
        }
        match ownership(rel, &found) {
            Ownership::HandWritten => {
                return Err(refuse(
                    rel,
                    "hand-written file in the dedicated generated directory; move it elsewhere",
                ));
            }
            Ownership::Generated { modified: true, .. } => return Err(refuse(rel, D_EDITED)),
            Ownership::Generated { generator, .. } if names.contains(generator.as_str()) => {
                to_delete.push(rel.clone());
                entries.push(Entry {
                    path: path::concat(&plan.out_dir, rel),
                    status: Status::Deleted,
                    detail: Some(D_GONE),
                    sha256: None,
                });
            }
            Ownership::Generated { .. } => {}
        }
    }

    for rel in &to_delete {
        let shown = path::concat(&plan.out_dir, rel);
        std::fs::remove_file(path::join(&path::join(root, &plan.out_dir), rel))
            .map_err(|e| io_err(&shown, &e))?;
        remove_empty_parents(root, &plan.out_dir, rel);
    }
    for f in to_write {
        write_atomic(root, &path::concat(&plan.out_dir, &f.path), &f.bytes)?;
    }
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(Report { entries })
}

fn remove_empty_parents(root: &Path, out_dir: &str, rel: &str) {
    let mut p = rel;
    while let Some((parent, _)) = p.rsplit_once('/') {
        let dir = path::join(&path::join(root, out_dir), parent);
        if std::fs::remove_dir(&dir).is_err() {
            break; // not empty (or not removable): keep it
        }
        p = parent;
    }
}

/// Write `bytes` to `root/rel` through a temporary file in the same directory
/// and a rename, so a failed run leaves the previous content (contract W-4).
pub fn write_atomic(root: &Path, rel: &str, bytes: &[u8]) -> Result<(), Error> {
    path::check(rel).map_err(|e| Error::Input(format!("{rel:?}: {e}")))?;
    let target = path::join(root, rel);
    let (parent_rel, name) = rel.rsplit_once('/').unwrap_or(("", rel));
    let parent = if parent_rel.is_empty() {
        root.to_path_buf()
    } else {
        path::join(root, parent_rel)
    };
    std::fs::create_dir_all(&parent).map_err(|e| io_err(rel, &e))?;
    let tmp = parent.join(format!(".{name}.kd-generate-tmp"));
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, &target)
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(io_err(rel, &e));
    }
    Ok(())
}

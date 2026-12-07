//! Deterministic serialization (E11-03 acceptance criteria 1 and 3).
//!
//! - The same graph content gives the same bytes whatever the order in which
//!   nodes, edges, evidence and extractors were produced (including hash-map
//!   iteration order), and whatever the working directory of the process.
//! - The output contains no absolute paths, user names or times.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use kd_graph::{AttrValue, Document, NodeKind};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn sample_rel() -> &'static str {
    "testdata/graph/lighting-sample.json"
}

fn sample_raw() -> Vec<u8> {
    std::fs::read(repo().join(sample_rel())).unwrap()
}

/// Small deterministic PRNG (64-bit LCG) so that the permutations are
/// reproducible without external crates.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }

    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}

fn permute(doc: &mut Document, seed: u64) {
    let mut rng = Lcg(seed);
    rng.shuffle(&mut doc.extractors);
    rng.shuffle(&mut doc.nodes);
    rng.shuffle(&mut doc.edges);
    rng.shuffle(&mut doc.analysis_gaps);
    for e in &mut doc.edges {
        rng.shuffle(&mut e.evidence);
    }
    for n in &mut doc.nodes {
        rng.shuffle(&mut n.supersedes);
        if n.kind == NodeKind::Config {
            for key in ["features", "cfg"] {
                if let Some(AttrValue::StrList(l)) = n.attributes.get_mut(key) {
                    let copy = l.clone();
                    l.extend(copy); // duplicates are removed by normalization
                    rng.shuffle(l);
                }
            }
        }
    }
}

#[test]
fn any_production_order_gives_the_same_bytes() {
    let raw = sample_raw();
    let doc = kd_graph::read_document(&raw).unwrap();
    for seed in 0..32 {
        let mut d = doc.clone();
        permute(&mut d, seed);
        assert_ne!(d, doc, "seed {seed} did not permute anything");
        assert!(d.to_canonical_bytes() == raw, "seed {seed}");
        // Normalizing twice changes nothing.
        let mut n = d.clone();
        n.normalize();
        let once = n.clone();
        n.normalize();
        assert_eq!(n, once);
    }
}

#[test]
fn hash_map_iteration_order_does_not_leak_into_the_output() {
    let raw = sample_raw();
    let doc = kd_graph::read_document(&raw).unwrap();
    for _ in 0..8 {
        // Each HashMap gets its own random hasher state, hence its own order.
        let nodes: HashMap<String, kd_graph::Node> = doc
            .nodes
            .iter()
            .map(|n| (n.id.clone(), n.clone()))
            .collect();
        let edges: HashMap<String, kd_graph::Edge> = doc
            .edges
            .iter()
            .map(|e| (e.stable_id(), e.clone()))
            .collect();
        let mut d = Document::new(doc.configuration.clone());
        d.note = doc.note.clone();
        d.extractors = doc.extractors.clone();
        d.analysis_gaps = doc.analysis_gaps.clone();
        d.nodes = nodes.into_values().collect();
        d.edges = edges.into_values().collect();
        assert!(d.to_canonical_bytes() == raw);
    }
}

fn scratch_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kd-graph-determinism-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Run `kd-graph normalize` with `cwd` as working directory, writing to
/// `output` (relative to `cwd` or absolute), and return the bytes written.
fn run_normalize_to(cwd: &Path, input: &str, output: &Path) -> Vec<u8> {
    let out = Command::new(env!("CARGO_BIN_EXE_kd-graph"))
        .current_dir(cwd)
        .arg("normalize")
        .arg(input)
        .arg("-o")
        .arg(output)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
    std::fs::read(cwd.join(output)).unwrap()
}

/// Same as [`run_normalize_to`] with the relative output `out.json`.
fn run_normalize(cwd: &Path, input: &str) -> Vec<u8> {
    run_normalize_to(cwd, input, Path::new("out.json"))
}

#[test]
fn cli_output_is_identical_across_working_directories_and_run_order() {
    let raw = sample_raw();
    let doc = kd_graph::read_document(&raw).unwrap();
    let a = scratch_dir("a");
    let b = scratch_dir("b-other-name");
    // Directory A gets the canonical sample, directory B a permuted, compact
    // copy (different array order and formatting, same content).
    std::fs::write(a.join("in.json"), &raw).unwrap();
    let mut permuted = doc.clone();
    permute(&mut permuted, 7);
    let mut text =
        String::from_utf8(kd_graph::json::to_compact_bytes(&permuted.to_value())).unwrap();
    text.push('\n');
    std::fs::write(b.join("in.json"), text).unwrap();

    let abs_a = a.join("in.json").to_string_lossy().into_owned();
    let runs = [
        run_normalize(&a, "in.json"),
        run_normalize(&b, "in.json"),
        // Reverse order, and an absolute input path.
        run_normalize(&b, "in.json"),
        run_normalize(&a, &abs_a),
        // Input given relative to a different working directory (the
        // repository); the output goes to the scratch directory.
        run_normalize_to(&repo(), sample_rel(), &a.join("from-repo.json")),
    ];
    for (k, r) in runs.iter().enumerate() {
        assert!(*r == raw, "run {k} differs from the canonical sample");
    }
    let _ = std::fs::remove_dir_all(&a);
    let _ = std::fs::remove_dir_all(&b);
}

/// True if `hay` contains something like `2026-12-07T10:20` or `10:20:30`.
fn contains_time(hay: &str) -> bool {
    let b = hay.as_bytes();
    let d = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    (0..b.len()).any(|i| {
        let iso = d(i)
            && d(i + 1)
            && d(i + 2)
            && d(i + 3)
            && b.get(i + 4) == Some(&b'-')
            && d(i + 5)
            && d(i + 6)
            && b.get(i + 7) == Some(&b'-')
            && d(i + 8)
            && d(i + 9)
            && b.get(i + 10) == Some(&b'T');
        let clock = d(i)
            && d(i + 1)
            && b.get(i + 2) == Some(&b':')
            && d(i + 3)
            && d(i + 4)
            && b.get(i + 5) == Some(&b':')
            && d(i + 6)
            && d(i + 7);
        iso || clock
    })
}

#[test]
fn output_has_no_absolute_paths_user_names_or_times() {
    let dir = scratch_dir("leak");
    std::fs::write(dir.join("in.json"), sample_raw()).unwrap();
    let out =
        String::from_utf8(run_normalize(&dir, &dir.join("in.json").to_string_lossy())).unwrap();
    let check = Command::new(env!("CARGO_BIN_EXE_kd-graph"))
        .current_dir(repo())
        .args(["check", "--digest", sample_rel()])
        .output()
        .unwrap();
    assert!(check.status.success());
    let check_out =
        String::from_utf8(check.stdout).unwrap() + &String::from_utf8(check.stderr).unwrap();

    let mut forbidden: Vec<String> = vec![
        dir.to_string_lossy().into_owned(),
        std::env::temp_dir().to_string_lossy().into_owned(),
        repo().to_string_lossy().into_owned(),
    ];
    for var in ["HOME", "USERPROFILE", "USER", "USERNAME", "LOGNAME"] {
        if let Ok(v) = std::env::var(var)
            && v.len() >= 3
        {
            forbidden.push(v);
        }
    }
    for text in [&out, &check_out] {
        for f in &forbidden {
            assert!(!text.contains(f.as_str()), "output contains {f:?}");
        }
        assert!(!contains_time(text), "output contains a time stamp");
    }
    // Every location path in the graph is repository-relative (schema rule).
    let doc = kd_graph::read_document(out.as_bytes()).unwrap();
    for n in &doc.nodes {
        if let Some(l) = &n.location {
            assert!(
                !l.path.starts_with('/') && !l.path.contains(':'),
                "{}",
                l.path
            );
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn time_detector_works() {
    assert!(contains_time("x 2026-12-07T10:20:30Z"));
    assert!(contains_time("at 10:20:30"));
    assert!(!contains_time("T-068 S06 0.1.0"));
}

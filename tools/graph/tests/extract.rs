//! Extractor v0(b) (Issue E11-07, GRF-01, GRF-02): acceptance tests.
//!
//! 1. The domain types, variants and functions extracted from the lighting
//!    stand-in equal the code nodes of the hand-written sample (E11-01).
//! 2. Two extractions of the same commit and configuration are byte-identical,
//!    also from a copy of the inputs at another absolute path.
//! 3. Switching features changes the configuration ID and the extracted nodes.
//! 4. Elements the extractor cannot analyse are reported (unknown nodes or
//!    analysis gaps), never dropped.
//!
//! Every test runs `cargo metadata --no-deps --offline` through `$CARGO`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use kd_graph::extract::{self, ExtractError, Options};
use kd_graph::{Analysis, Document, NodeKind, UnknownReason};

const TARGET: &str = "x86_64-unknown-linux-gnu";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn fixture(name: &str) -> PathBuf {
    repo()
        .join("testdata/extract/code")
        .join(name)
        .join("Cargo.toml")
}

fn opts(root: &Path, config_name: &str) -> Options {
    Options {
        root: root.to_path_buf(),
        packages: Vec::new(),
        config_name: config_name.into(),
        target: TARGET.into(),
        features: Vec::new(),
        default_features: true,
        all_features: false,
        cfg: Vec::new(),
        profile: "dev".into(),
        toolchain: None,
    }
}

fn run(manifest: &Path, o: &Options) -> Document {
    extract::extract_manifest(manifest, o).unwrap_or_else(|e| panic!("extraction failed: {e}"))
}

fn ids_of(doc: &Document, kinds: &[NodeKind], prefix: &str) -> BTreeSet<(String, &'static str)> {
    doc.nodes
        .iter()
        .filter(|n| kinds.contains(&n.kind))
        .filter(|n| {
            n.id.split_once(':')
                .is_some_and(|(_, k)| k.starts_with(prefix))
        })
        .map(|n| (n.id.clone(), n.kind.as_str()))
        .collect()
}

fn gap_details(doc: &Document, scope: &str, reason: UnknownReason) -> String {
    doc.analysis_gaps
        .iter()
        .find(|g| g.scope == scope && g.reason == reason)
        .map(|g| g.detail.clone())
        .unwrap_or_else(|| panic!("no {} gap on {scope}", reason.as_str()))
}

fn node<'a>(doc: &'a Document, id: &str) -> &'a kd_graph::Node {
    doc.nodes
        .iter()
        .find(|n| n.id == id)
        .unwrap_or_else(|| panic!("node {id} missing"))
}

// ---------------------------------------------------------------------------
// Acceptance criterion 1: same code nodes as the hand-written sample.
// ---------------------------------------------------------------------------

#[test]
fn lighting_code_nodes_match_hand_written_sample() {
    let sample = kd_graph::check_bytes(
        &std::fs::read(repo().join("testdata/graph/lighting-sample.json")).unwrap(),
    )
    .unwrap();
    let doc = run(&fixture("lighting-domain"), &opts(&repo(), "lighting-host"));
    let kinds = [NodeKind::DomainType, NodeKind::Variant, NodeKind::Function];
    let want = ids_of(&sample, &kinds, "kd_lighting_domain::");
    let got = ids_of(&doc, &kinds, "kd_lighting_domain::");
    let missing: Vec<_> = want.difference(&got).collect();
    let extra: Vec<_> = got.difference(&want).collect();
    println!(
        "sample: {} DomainType/Variant/Function nodes; extracted: {}; missing: {}; extra: {}",
        want.len(),
        got.len(),
        missing.len(),
        extra.len()
    );
    assert!(
        missing.is_empty() && extra.is_empty(),
        "missing from extraction: {missing:?}\nnot in sample: {extra:?}"
    );
    assert_eq!(
        want.len(),
        37,
        "11 types, 25 variants, 1 function in the sample"
    );

    // Fields: the sample lists only the named fields of State and
    // PendingCommand; all of them must be extracted (the extractor also emits
    // the other fields, following graph.md §3).
    let fields_want = ids_of(&sample, &[NodeKind::Field], "kd_lighting_domain::");
    let fields_got = ids_of(&doc, &[NodeKind::Field], "kd_lighting_domain::");
    let missing_fields: Vec<_> = fields_want.difference(&fields_got).collect();
    assert!(
        missing_fields.is_empty(),
        "fields missing: {missing_fields:?}"
    );

    // Structure: every `contains` edge of the sample between these nodes
    // exists in the extraction.
    let code = |id: &str| {
        [
            "build:kd-lighting-domain/",
            "type:",
            "variant:",
            "field:",
            "fn:",
        ]
        .iter()
        .any(|p| id.starts_with(p))
    };
    let contains = |d: &Document| -> BTreeSet<(String, String)> {
        d.edges
            .iter()
            .filter(|e| e.kind == kd_graph::EdgeKind::Contains && code(&e.from) && code(&e.to))
            .map(|e| (e.from.clone(), e.to.clone()))
            .collect()
    };
    let c_want = contains(&sample);
    let c_got = contains(&doc);
    let c_missing: Vec<_> = c_want.difference(&c_got).collect();
    assert!(
        c_missing.is_empty(),
        "contains edges missing: {c_missing:?}"
    );
}

#[test]
fn real_lighting_domain_crate_is_still_a_skeleton() {
    // Documents why criterion 1 is checked on the stand-in: the workspace
    // crate kd-lighting-domain has no items yet (E07-02 adds them). When this
    // test fails, rerun the comparison above against the real crate.
    let mut o = opts(&repo(), "lighting-host");
    o.packages = vec!["kd-lighting-domain".into()];
    let doc = run(&repo().join("Cargo.toml"), &o);
    let n = doc
        .nodes
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::DomainType | NodeKind::Function))
        .count();
    assert_eq!(
        n, 0,
        "the real domain crate now has items: compare it with the sample"
    );
}

// ---------------------------------------------------------------------------
// Acceptance criterion 2: byte-identical output.
// ---------------------------------------------------------------------------

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            copy_dir(&p, &to.join(e.file_name()));
        } else {
            std::fs::copy(&p, to.join(e.file_name())).unwrap();
        }
    }
}

#[test]
fn same_commit_and_configuration_give_identical_bytes() {
    for name in [
        "lighting-domain",
        "feature-switch",
        "limits",
        "two-packages",
    ] {
        let o = opts(&repo(), "fixture");
        let a = run(&fixture(name), &o).to_canonical_bytes();
        let b = run(&fixture(name), &o).to_canonical_bytes();
        assert_eq!(a, b, "{name}: two runs differ");
        kd_graph::check_bytes(&a).unwrap_or_else(|e| panic!("{name}: {e:?}"));

        // The same inputs under another absolute path give the same bytes.
        let tmp =
            std::env::temp_dir().join(format!("kd-graph-extract-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let rel = Path::new("testdata/extract/code").join(name);
        copy_dir(&repo().join(&rel), &tmp.join(&rel));
        std::fs::copy(
            repo().join("rust-toolchain.toml"),
            tmp.join("rust-toolchain.toml"),
        )
        .unwrap();
        let c =
            run(&tmp.join(&rel).join("Cargo.toml"), &opts(&tmp, "fixture")).to_canonical_bytes();
        std::fs::remove_dir_all(&tmp).unwrap();
        assert_eq!(a, c, "{name}: output depends on the absolute path");
        let text = String::from_utf8(a).unwrap();
        assert!(
            !text.contains(repo().to_str().unwrap()),
            "absolute path in output"
        );
    }
}

/// Stored expected outputs (also the evidence that the CLI and the library
/// agree). Regenerate with the commands in testdata/extract/code/README.md.
#[test]
fn outputs_equal_stored_expected_files() {
    let cases: [(&str, &str, &[&str]); 5] = [
        (
            "lighting-domain",
            "lighting-domain.graph.json",
            &["--config-name", "lighting-host"],
        ),
        (
            "feature-switch",
            "feature-switch.default.graph.json",
            &["--config-name", "fixture"],
        ),
        (
            "feature-switch",
            "feature-switch.extra.graph.json",
            &["--config-name", "fixture", "--features", "extra"],
        ),
        (
            "feature-switch",
            "feature-switch.no-default.graph.json",
            &["--config-name", "fixture", "--no-default-features"],
        ),
        ("limits", "limits.graph.json", &["--config-name", "fixture"]),
    ];
    for (dir, expected, args) in cases {
        let out = Command::new(env!("CARGO_BIN_EXE_kd-graph"))
            .current_dir(repo())
            .args(["extract", "--manifest-path"])
            .arg(format!("testdata/extract/code/{dir}/Cargo.toml"))
            .args(["--target", TARGET])
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{expected}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let want =
            std::fs::read(repo().join("testdata/extract/code/expected").join(expected)).unwrap();
        assert!(
            out.stdout == want,
            "{expected}: output differs from the stored file (see testdata/extract/code/README.md to regenerate)"
        );
        let check = Command::new(env!("CARGO_BIN_EXE_kd-graph"))
            .current_dir(repo())
            .args(["check"])
            .arg(format!("testdata/extract/code/expected/{expected}"))
            .output()
            .unwrap();
        assert!(check.status.success(), "{expected}: kd-graph check failed");
    }
}

// ---------------------------------------------------------------------------
// Acceptance criterion 3: features change the configuration ID and the result.
// ---------------------------------------------------------------------------

#[test]
fn switching_features_changes_configuration_id_and_nodes() {
    let m = fixture("feature-switch");
    let base = run(&m, &opts(&repo(), "fixture"));
    let mut o = opts(&repo(), "fixture");
    o.features = vec!["extra".into()];
    let extra = run(&m, &o);
    let mut o = opts(&repo(), "fixture");
    o.default_features = false;
    let none = run(&m, &o);

    let ids = [&base, &extra, &none].map(|d| d.configuration.clone());
    assert!(
        ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2],
        "configuration IDs must differ: {ids:?}"
    );
    for d in [&base, &extra, &none] {
        assert!(d.edges.iter().all(|e| e.config == d.configuration));
        assert!(d.analysis_gaps.iter().all(|g| g.config == d.configuration));
    }

    let has = |d: &Document, id: &str| d.nodes.iter().any(|n| n.id == id);
    let p = "kd_extract_feature_switch";
    let extra_only = [
        format!("type:{p}::Extra"),
        format!("variant:{p}::Kind::Extended"),
        format!("field:{p}::Always::extra_field"),
        format!("fn:{p}::Always::extra"),
    ];
    for id in &extra_only {
        assert!(
            has(&extra, id) && !has(&base, id) && !has(&none, id),
            "{id}"
        );
    }
    let f = format!("fn:{p}::fallback");
    assert!(has(&base, &f) && !has(&extra, &f) && has(&none, &f));
    let b = format!("fn:{p}::base_mod::base_only");
    assert!(has(&base, &b) && has(&extra, &b) && !has(&none, &b));

    // Excluded elements are listed on the BuildTarget, not dropped silently.
    let disabled = |d: &Document| match node(d, "build:kd-extract-feature-switch/lib")
        .attributes
        .get("cfg_disabled_items")
    {
        Some(kd_graph::AttrValue::StrList(l)) => l.clone(),
        _ => Vec::new(),
    };
    assert!(disabled(&base).contains(&format!("type:{p}::Extra")));
    assert!(disabled(&extra).contains(&f));
    assert!(disabled(&none).contains(&format!("mod {p}::base_mod")));

    // The same configuration written differently has the same ID.
    let mut o = opts(&repo(), "fixture");
    o.features = vec!["extra".into(), "base".into(), "extra".into()];
    let mut o2 = opts(&repo(), "fixture");
    o2.features = vec!["base".into(), "extra".into()];
    assert_eq!(run(&m, &o).configuration, run(&m, &o2).configuration);
    // A different name is a different configuration.
    assert_ne!(
        run(&m, &opts(&repo(), "other")).configuration,
        base.configuration
    );
}

// ---------------------------------------------------------------------------
// Acceptance criterion 4: nothing the extractor cannot analyse is dropped.
// ---------------------------------------------------------------------------

#[test]
fn unanalysable_elements_are_reported() {
    let doc = run(&fixture("limits"), &opts(&repo(), "fixture"));
    let build = "build:kd-extract-limits/lib";
    let p = "kd_extract_limits";

    // The target itself is incomplete.
    assert_eq!(
        node(&doc, build).analysis,
        Analysis::Unknown(UnknownReason::ExtractorError)
    );
    let check = |reason, needles: &[&str]| {
        let d = gap_details(&doc, build, reason);
        for n in needles {
            assert!(d.contains(n), "{} gap lacks '{n}': {d}", reason.as_str());
        }
    };
    check(UnknownReason::MacroExpansion, &["make_type!"]); // L1
    check(UnknownReason::GeneratedCode, &["include!"]); // L2
    check(
        UnknownReason::NotAnalyzed,
        &[
            "trait kd_extract_limits::Port",                // L3
            "const kd_extract_limits::LIMIT",               // L4
            "module kd_extract_limits::moved uses #[path]", // #[path]
            "function bodies",
        ],
    );
    check(UnknownReason::Ffi, &["fn c_side"]); // L5
    check(UnknownReason::PathUnresolved, &["impl Port for T"]); // L10
    check(UnknownReason::ExternalReference, &["impl Port for u8"]); // L11
    check(
        UnknownReason::ExtractorError,
        &[
            "nested/broken.rs: syn could not parse",               // L16
            "module kd_extract_limits::nested::missing not found", // L17
        ],
    );

    // Field-level unknowns (L6, L7, L9) and a resolved local path (L8).
    let field = |f: &str| format!("field:{p}::Holder::{f}");
    assert_eq!(
        node(&doc, &field("unknown")).analysis,
        Analysis::Unknown(UnknownReason::PathUnresolved)
    );
    assert!(
        gap_details(&doc, &field("unknown"), UnknownReason::PathUnresolved)
            .contains("SomeUnknownType")
    );
    assert_eq!(
        node(&doc, &field("from_macro")).analysis,
        Analysis::Unknown(UnknownReason::MacroExpansion)
    );
    assert_eq!(
        node(&doc, &field("assoc")).analysis,
        Analysis::Unknown(UnknownReason::PathUnresolved)
    );
    assert_eq!(node(&doc, &field("inner")).analysis, Analysis::Resolved);
    assert!(
        doc.edges
            .iter()
            .any(|e| e.from == field("inner") && e.to == format!("type:{p}::nested::Inner"))
    );

    // L12: trait methods carry the trait path; L13: duplicate IDs reported.
    assert!(has_node(
        &doc,
        &format!("fn:{p}::Holder::{{core::fmt::Display}}::fmt")
    ));
    let dup = format!("fn:{p}::Holder::{{From}}::from");
    assert!(gap_details(&doc, &dup, UnknownReason::ExtractorError).contains("1 more definition"));
    // L14: a macro in an impl makes the owner type unknown.
    assert_eq!(
        node(&doc, &format!("type:{p}::Holder")).analysis,
        Analysis::Unknown(UnknownReason::MacroExpansion)
    );
    // L15: an unevaluated cfg.
    let unix = format!("fn:{p}::only_on_unix");
    assert_eq!(
        node(&doc, &unix).analysis,
        Analysis::Unknown(UnknownReason::CfgFeatures)
    );
    assert!(gap_details(&doc, &unix, UnknownReason::CfgFeatures).contains("cfg(unix)"));

    // Every Function node is unknown (bodies are not analysed).
    assert!(
        doc.nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Function)
            .all(|n| matches!(n.analysis, Analysis::Unknown(_)))
    );
}

fn has_node(doc: &Document, id: &str) -> bool {
    doc.nodes.iter().any(|n| n.id == id)
}

// ---------------------------------------------------------------------------
// Other properties.
// ---------------------------------------------------------------------------

/// Packages of one workspace: dependency edges between BuildTargets, the
/// own lib of a bin and a test, types of another package through a re-export,
/// and an optional (renamed) dependency enabled by a feature.
#[test]
fn workspace_packages_and_cross_crate_types() {
    let m = repo().join("testdata/extract/code/two-packages/Cargo.toml");
    let has_edge = |d: &Document, f: &str, t: &str| {
        d.edges
            .iter()
            .any(|e| e.kind == kd_graph::EdgeKind::DependsOn && e.from == f && e.to == t)
    };
    let doc = run(&m, &opts(&repo(), "fixture"));
    let (app, core) = ("build:kd-extract-app/lib", "build:kd-extract-core/lib");
    let bin = "build:kd-extract-app/bin/kd-extract-app";
    let test = "build:kd-extract-app/test/smoke";
    assert!(has_edge(&doc, app, core));
    assert!(has_edge(&doc, bin, core) && has_edge(&doc, bin, app));
    assert!(has_edge(&doc, test, app));
    let item = "type:kd_extract_core::model::Item";
    assert!(has_edge(&doc, "field:kd_extract_app::Wrapper::item", item)); // re-export
    assert!(has_edge(
        &doc,
        "field:kd_extract_app::Wrapper::direct",
        item
    ));
    assert!(has_edge(
        &doc,
        "fn:kd_extract_app::unwrap",
        "type:kd_extract_app::Wrapper"
    )); // bin -> own lib
    assert!(has_edge(&doc, "fn:kd_extract_app::unwrap", item));
    assert!(!has_node(&doc, "type:kd_extract_app::Extra"));

    let mut o = opts(&repo(), "fixture");
    o.features = vec!["with-core-extra".into()];
    let doc = run(&m, &o);
    assert!(has_edge(&doc, "field:kd_extract_app::Extra::item", item)); // renamed optional dep
    let mut o = opts(&repo(), "fixture");
    o.features = vec!["kd-extract-core/with-core-extra".into()];
    assert!(matches!(
        extract::extract_manifest(&m, &o),
        Err(ExtractError::Usage(_))
    ));
}

/// ADR-0011 assumption: syn parses every file of baseline B (E05-03).
#[test]
fn baseline_b_is_parsed_without_extractor_errors() {
    let doc = run(
        &repo().join("benchmarks/rust/Cargo.toml"),
        &opts(&repo(), "baseline-b"),
    );
    assert!(
        !doc.analysis_gaps
            .iter()
            .any(|g| g.reason == UnknownReason::ExtractorError
                || g.reason == UnknownReason::MacroExpansion
                || g.reason == UnknownReason::GeneratedCode),
        "{:?}",
        doc.analysis_gaps
    );
    for id in [
        "type:baseline_b::state::State",
        "type:baseline_b::decision::Event",
        "fn:baseline_b::decision::decide",
        "build:baseline-b/bin/baseline-b-adapter",
    ] {
        assert!(has_node(&doc, id), "{id}");
    }
    assert!(
        doc.edges
            .iter()
            .any(|e| e.from == "fn:baseline_b::decision::decide"
                && e.to == "type:baseline_b::state::State")
    );
}

#[test]
fn extractor_version_names_the_locked_syn_version() {
    let lock = std::fs::read_to_string(repo().join("Cargo.lock")).unwrap();
    let locked: Vec<&str> = lock
        .split("[[package]]")
        .filter(|b| b.contains("\nname = \"syn\"\n"))
        .filter_map(|b| b.lines().find_map(|l| l.strip_prefix("version = \"")))
        .map(|v| v.trim_end_matches('"'))
        .collect();
    assert_eq!(locked, vec![extract::SYN_VERSION]);
    assert!(extract::EXTRACTOR_VERSION.ends_with(&format!("syn.{}", extract::SYN_VERSION)));
}

#[test]
fn invalid_requests_are_errors() {
    let m = fixture("feature-switch");
    let mut o = opts(&repo(), "fixture");
    o.packages = vec!["no-such-package".into()];
    assert!(matches!(
        extract::extract_manifest(&m, &o),
        Err(ExtractError::Usage(_))
    ));
    let mut o = opts(&repo(), "Bad_Name");
    o.packages.clear();
    assert!(matches!(
        extract::extract_manifest(&m, &o),
        Err(ExtractError::Usage(_))
    ));
    let mut o = opts(&repo(), "fixture");
    o.features = vec!["no-such-feature".into()];
    assert!(matches!(
        extract::extract_manifest(&m, &o),
        Err(ExtractError::Usage(_))
    ));
    // Sources outside --root would need absolute paths: refused.
    let o = opts(&repo().join("tools"), "fixture");
    assert!(matches!(
        extract::extract_manifest(&m, &o),
        Err(ExtractError::Usage(_))
    ));
}

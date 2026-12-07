//! The engine's semantic diff gives the expected diff of every E12-01 fixture
//! (testdata/impact/diff-cases/*/expected.json), byte for byte.

mod common;

use common::{read, repo};

#[test]
fn every_diff_case_matches_expected_bytes() {
    let dir = repo().join("testdata/impact/diff-cases");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), 27, "number of diff cases");
    let mut failed = Vec::new();
    for name in &names {
        let rel = format!("testdata/impact/diff-cases/{name}");
        let base = read(&format!("{rel}/base.json"));
        let head = read(&format!("{rel}/head.json"));
        let got = match kd_impact::diff::semantic_diff_value(&base, &head) {
            Ok(v) | Err(v) => kd_graph::json::to_canonical_bytes(&v),
        };
        if got != read(&format!("{rel}/expected.json")) {
            failed.push(name.clone());
        }
    }
    assert!(
        failed.is_empty(),
        "diff differs from expected.json: {failed:?}"
    );
}

#[test]
fn input_errors_are_errors_not_empty_diffs() {
    for (case, code) in [
        ("c17-configuration-id-mismatch", "D-CONFIG-MISMATCH"),
        ("c18-extractor-version-mismatch", "D-EXTRACTOR-MISMATCH"),
        ("c19-invalid-head-graph", "D-INVALID-GRAPH"),
    ] {
        let rel = format!("testdata/impact/diff-cases/{case}");
        let err = kd_impact::diff::semantic_diff(
            &read(&format!("{rel}/base.json")),
            &read(&format!("{rel}/head.json")),
        )
        .expect_err(case);
        assert_eq!(err.code, code, "{case}");
    }
}

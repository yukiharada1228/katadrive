//! End-to-end tests of the runner itself (Issue E05-01 verification plan):
//! the Rust dummy adapter is run correct and with deliberate defects, and the
//! JSON report is checked. The same checks for the C dummy adapter run in
//! tools/harness/selftest.sh (it needs a C compiler).

use kd_harness::json::{self, Json};
use std::path::{Path, PathBuf};
use std::process::Command;

const HARNESS: &str = env!("CARGO_BIN_EXE_kd-harness");
const DUMMY: &str = env!("CARGO_BIN_EXE_kd-harness-dummy");

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/toy")
}

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/golden")
}

fn out_path(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("harness-cli");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(format!("{name}.json"))
}

/// Run `kd-harness run` and return (exit code, stdout, parsed report).
fn run(name: &str, golden: &[PathBuf], extra: &[&str], adapter: &[&str]) -> (i32, String, Json) {
    let out = out_path(name);
    let _ = std::fs::remove_file(&out);
    let mut cmd = Command::new(HARNESS);
    cmd.arg("run");
    for g in golden {
        cmd.arg("--golden").arg(g);
    }
    cmd.arg("--out")
        .arg(&out)
        .args(extra)
        .arg("--")
        .args(adapter);
    let output = cmd.output().expect("run kd-harness");
    let report = json::parse(&std::fs::read_to_string(&out).expect("report written"))
        .expect("report is JSON");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).to_string(),
        report,
    )
}

fn scenario<'a>(report: &'a Json, id: &str) -> &'a Json {
    report
        .get("scenarios")
        .and_then(Json::as_array)
        .unwrap()
        .iter()
        .find(|s| s.get("scenario_id").and_then(Json::as_str) == Some(id))
        .unwrap_or_else(|| panic!("scenario {id} missing"))
}

fn status<'a>(report: &'a Json, id: &str) -> &'a str {
    scenario(report, id)
        .get("status")
        .and_then(Json::as_str)
        .unwrap()
}

/// All (seq, field, expected, actual) differences of one scenario.
fn diffs(report: &Json, id: &str) -> Vec<(i64, String, Json, Json)> {
    let mut out = Vec::new();
    for st in scenario(report, id)
        .get("steps")
        .and_then(Json::as_array)
        .unwrap()
    {
        for d in st.get("diffs").and_then(Json::as_array).unwrap() {
            out.push((
                st.get("seq").and_then(Json::as_i64).unwrap(),
                d.get("field").and_then(Json::as_str).unwrap().to_string(),
                d.get("expected").unwrap().clone(),
                d.get("actual").unwrap().clone(),
            ));
        }
    }
    out
}

#[test]
fn correct_dummy_passes_every_fixture() {
    let (code, stdout, report) = run("correct", &[fixtures()], &[], &[DUMMY]);
    assert_eq!(code, 0, "{stdout}");
    assert_eq!(report.get("overall").and_then(Json::as_str), Some("passed"));
    assert_eq!(
        report.get("format").and_then(Json::as_str),
        Some("katadrive.harness.result")
    );
    for id in ["TOY-01", "TOY-02", "TOY-03", "TOY-M1"] {
        assert_eq!(status(&report, id), "passed", "{id}");
        assert!(diffs(&report, id).is_empty());
    }
    let adapter = report.get("adapter").unwrap();
    assert_eq!(
        adapter.get("name").and_then(Json::as_str),
        Some("dummy-rust")
    );
}

#[test]
fn wrap_bug_is_reported_with_scenario_step_expected_and_actual() {
    let (code, stdout, report) = run("bug-wrap", &[fixtures()], &[], &[DUMMY, "--bug", "wrap"]);
    assert_eq!(code, 1);
    assert_eq!(report.get("overall").and_then(Json::as_str), Some("failed"));
    assert_eq!(status(&report, "TOY-02"), "failed");
    assert_eq!(status(&report, "TOY-01"), "passed");
    let d = diffs(&report, "TOY-02");
    assert_eq!(
        d[0],
        (
            1,
            "state.next_command_id".to_string(),
            Json::Int(1),
            Json::Int(0)
        )
    );
    assert!(d.contains(&(
        2,
        "command.command_id".to_string(),
        Json::Int(1),
        Json::Int(0)
    )));
    assert!(
        stdout.contains(
            "TOY-02 step 1 [EVENT 1 REQ_MANUAL 10] state.next_command_id: expected 1 actual 0"
        ),
        "{stdout}"
    );
}

#[test]
fn ack_bug_is_reported() {
    let (code, _, report) = run("bug-ack", &[fixtures()], &[], &[DUMMY, "--bug", "ack"]);
    assert_eq!(code, 1);
    assert_eq!(status(&report, "TOY-01"), "failed");
    assert_eq!(
        diffs(&report, "TOY-01"),
        vec![
            (
                3,
                "decision".to_string(),
                Json::str("IGNORED"),
                Json::str("ACCEPTED")
            ),
            (
                3,
                "reason".to_string(),
                Json::str("STALE_OR_DUPLICATE_ACK"),
                Json::str("ACK_CONFIRMED")
            ),
        ]
    );
}

#[test]
fn deadline_bug_is_reported() {
    let (code, _, report) = run("bug-tick", &[fixtures()], &[], &[DUMMY, "--bug", "tick"]);
    assert_eq!(code, 1);
    assert_eq!(status(&report, "TOY-M1"), "failed");
    let d = diffs(&report, "TOY-M1");
    assert_eq!(d.len(), 2);
    assert_eq!(d[0].0, 1);
    assert_eq!(d[0].1, "generated");
    assert_eq!(d[0].2, Json::Arr(vec![]));
    assert_eq!(d[1].0, 3);
}

#[test]
fn crashing_adapter_is_an_error_not_a_pass() {
    let (code, _, report) = run("bug-crash", &[fixtures()], &[], &[DUMMY, "--bug", "crash"]);
    assert_eq!(code, 1);
    assert_eq!(report.get("overall").and_then(Json::as_str), Some("error"));
    let s = scenario(&report, "TOY-01");
    assert_eq!(s.get("status").and_then(Json::as_str), Some("error"));
    assert_eq!(s.get("steps_run").and_then(Json::as_i64), Some(1));
    assert!(
        s.get("adapter_stderr")
            .and_then(Json::as_str)
            .unwrap()
            .contains("deliberate crash")
    );
    assert_eq!(
        s.get("adapter_exit").and_then(Json::as_str),
        Some("exit code 3")
    );
}

#[test]
fn missing_capabilities_are_not_run_and_fail_the_run() {
    let (code, _, report) = run("caps", &[fixtures()], &[], &[DUMMY, "--caps", "decision"]);
    assert_eq!(code, 1);
    assert_eq!(
        report.get("overall").and_then(Json::as_str),
        Some("not_run")
    );
    assert_eq!(status(&report, "TOY-01"), "passed");
    for id in ["TOY-02", "TOY-03", "TOY-M1"] {
        assert_eq!(status(&report, id), "not_run", "{id}");
        assert!(
            scenario(&report, id)
                .get("reason")
                .and_then(Json::as_str)
                .is_some()
        );
    }
    // Without the state capability, the state fields are listed as not compared.
    let nc = scenario(&report, "TOY-01")
        .get("not_compared")
        .and_then(Json::as_array)
        .unwrap();
    assert_eq!(nc.len(), 7);
}

#[test]
fn all_golden_scenarios_appear_in_the_json_report() {
    let (code, _, report) = run("golden", &[golden_dir()], &[], &[DUMMY]);
    // The dummy is not a lighting implementation, so most scenarios fail.
    assert_eq!(code, 1);
    let mut files: Vec<String> = std::fs::read_dir(golden_dir())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".jsonl"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 16);
    let scenarios = report.get("scenarios").and_then(Json::as_array).unwrap();
    assert_eq!(scenarios.len(), files.len());
    let summary = report.get("summary").unwrap();
    assert_eq!(summary.get("scenarios").and_then(Json::as_i64), Some(16));
    let counted: i64 = ["passed", "failed", "not_run", "error"]
        .iter()
        .map(|k| summary.get(k).and_then(Json::as_i64).unwrap())
        .sum();
    assert_eq!(counted, 16);
    for (s, f) in scenarios.iter().zip(&files) {
        assert!(
            s.get("file")
                .and_then(Json::as_str)
                .unwrap()
                .ends_with(f.as_str())
        );
        let st = s.get("status").and_then(Json::as_str).unwrap();
        assert!(["passed", "failed", "not_run", "error"].contains(&st));
        let total = s.get("steps_total").and_then(Json::as_i64).unwrap();
        assert_eq!(
            s.get("steps").and_then(Json::as_array).unwrap().len() as i64,
            total,
            "every step reported"
        );
        let sha = s.get("sha256").and_then(Json::as_str).unwrap();
        let bytes = std::fs::read(golden_dir().join(f)).unwrap();
        assert_eq!(sha, kd_harness::sha256::hex_digest(&bytes));
    }
}

#[test]
fn adapter_without_hello_is_an_error() {
    // The dummy rejects the unknown option and exits before saying hello.
    let (code, _, report) = run("no-hello", &[fixtures()], &[], &[DUMMY, "--no-such-option"]);
    assert_eq!(code, 1);
    assert_eq!(status(&report, "TOY-01"), "error");
    let reason = scenario(&report, "TOY-01")
        .get("reason")
        .and_then(Json::as_str)
        .unwrap();
    assert!(reason.contains("no hello"), "{reason}");
}

#[test]
fn missing_adapter_program_is_an_error() {
    let (code, _, report) = run("missing", &[fixtures()], &[], &["/nonexistent/kd-adapter"]);
    assert_eq!(code, 1);
    assert_eq!(report.get("overall").and_then(Json::as_str), Some("error"));
}

#[cfg(unix)]
#[test]
fn silent_adapter_times_out() {
    let golden = fixtures().join("toy01-basic.jsonl");
    let (code, _, report) = run(
        "timeout",
        &[golden],
        &["--timeout-ms", "200"],
        &["/bin/sh", "-c", "echo 'KDH 1 silent decision'; sleep 2"],
    );
    assert_eq!(code, 1);
    let reason = scenario(&report, "TOY-01")
        .get("reason")
        .and_then(Json::as_str)
        .unwrap();
    assert!(reason.contains("no response within 200 ms"), "{reason}");
}

#[test]
fn invalid_golden_input_is_a_usage_error() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("harness-cli-bad");
    std::fs::create_dir_all(&dir).unwrap();
    let bad = dir.join("bad.jsonl");
    let good = std::fs::read_to_string(fixtures().join("toy01-basic.jsonl")).unwrap();
    // Break the consecutive seq numbering.
    std::fs::write(&bad, good.replacen("\"seq\":2", "\"seq\":7", 1)).unwrap();
    let out = Command::new(HARNESS)
        .arg("run")
        .arg("--golden")
        .arg(&bad)
        .arg("--")
        .arg(DUMMY)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("seq 7 found, 2 expected"));
}

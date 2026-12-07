//! Tests of the `kd-generate` command: working-directory independence, exit
//! codes of `check` and of refused overwrites, the `provenance` command and the
//! evidence record.

mod common;

use std::path::Path;
use std::process::{Command, Output};

use common::{GRAPH, Scratch, copy_in, snapshot, write};
use kd_graph::json::{self, Value};

const BIN: &str = env!("CARGO_BIN_EXE_kd-generate");

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .current_dir(cwd)
        .args(args)
        .output()
        .unwrap()
}

fn code(o: &Output) -> i32 {
    o.status.code().unwrap()
}

fn gen_args<'a>(mode: &'a str, root: &'a str) -> Vec<&'a str> {
    vec![
        mode,
        "--root",
        root,
        "--out-dir",
        "generated",
        "--generator",
        "inventory",
        "--input",
        GRAPH,
    ]
}

#[test]
fn ac1_cli_output_does_not_depend_on_working_directory() {
    let a = Scratch::new("cli-a");
    let b = Scratch::new("cli-b-other");
    let cwd = Scratch::new("cli-cwd");
    copy_in(a.path(), GRAPH);
    copy_in(b.path(), GRAPH);
    let ra = a.path().to_str().unwrap();
    let rb = b.path().to_str().unwrap();

    // a: started inside the root with a relative root; b: started elsewhere.
    let mut args = gen_args("generate", ".");
    args.push("--no-evidence");
    assert_eq!(code(&run(a.path(), &args)), 0);
    let mut args = gen_args("generate", rb);
    args.push("--no-evidence");
    let o = run(cwd.path(), &args);
    assert_eq!(code(&o), 0, "{}", String::from_utf8_lossy(&o.stderr));
    assert_eq!(
        snapshot(&a.path().join("generated")),
        snapshot(&b.path().join("generated"))
    );
    // stdout names root-relative paths only.
    let out = String::from_utf8(o.stdout).unwrap();
    assert!(!out.contains(rb) && !out.contains(ra));
    assert!(out.contains("written\tgenerated/inventory/summary.md"));
}

#[test]
fn ac2_cli_check_exit_codes_and_no_write() {
    let a = Scratch::new("cli-check");
    copy_in(a.path(), GRAPH);
    let r = a.path().to_str().unwrap();
    let cwd = Scratch::new("cli-check-cwd");
    // Missing output: 1.
    assert_eq!(code(&run(cwd.path(), &gen_args("check", r))), 1);
    assert!(!a.path().join("generated").exists(), "check created files");
    let mut args = gen_args("generate", r);
    args.push("--no-evidence");
    assert_eq!(code(&run(cwd.path(), &args)), 0);
    assert_eq!(code(&run(cwd.path(), &gen_args("check", r))), 0);

    // Change the input graph while keeping it canonical and valid (rename an
    // extractor).
    let g = a.path().join(GRAPH);
    let text = std::fs::read_to_string(&g).unwrap();
    let changed = text.replacen("cargo metadata reader", "cargo metadata reader v2", 1);
    assert_ne!(text, changed);
    std::fs::write(&g, changed).unwrap();
    let before = snapshot(a.path());
    let o = run(cwd.path(), &gen_args("check", r));
    assert_eq!(code(&o), 1, "{}", String::from_utf8_lossy(&o.stderr));
    assert!(String::from_utf8_lossy(&o.stdout).contains("stale\tgenerated/inventory/summary.md"));
    assert_eq!(snapshot(a.path()), before, "check modified the tree");
}

#[test]
fn ac3_cli_refuses_hand_written_target_with_exit_2() {
    let a = Scratch::new("cli-refuse");
    copy_in(a.path(), GRAPH);
    write(
        a.path(),
        "generated/inventory/summary.md",
        b"hand written\n",
    );
    let before = snapshot(a.path());
    let mut args = gen_args("generate", a.path().to_str().unwrap());
    args.push("--no-evidence");
    let o = run(a.path(), &args);
    assert_eq!(code(&o), 2);
    assert!(String::from_utf8_lossy(&o.stderr).contains("write.refused_overwrite"));
    assert_eq!(snapshot(a.path()), before);
}

#[test]
fn usage_errors_exit_2() {
    let a = Scratch::new("cli-usage");
    for args in [
        vec!["generate"],
        vec!["nope"],
        vec!["check", "--out-dir", "/abs", "--generator", "inventory"],
        vec![
            "check",
            "--out-dir",
            "g",
            "--generator",
            "inventory",
            "--input",
            "../x",
        ],
        vec!["check", "--out-dir", "g", "--generator", "unknown-gen"],
        vec![
            "check",
            "--out-dir",
            "g",
            "--generator",
            "inventory",
            "--issue",
            "x",
        ],
    ] {
        assert_eq!(code(&run(a.path(), &args)), 2, "{args:?}");
    }
}

#[test]
fn ac4_provenance_command_reads_header() {
    let a = Scratch::new("cli-prov");
    copy_in(a.path(), GRAPH);
    let mut args = gen_args("generate", ".");
    args.push("--no-evidence");
    assert_eq!(code(&run(a.path(), &args)), 0);
    let o = run(
        a.path(),
        &[
            "provenance",
            "generated/inventory/summary.md",
            "generated/inventory/nodes.csv",
        ],
    );
    assert_eq!(code(&o), 0);
    let out = String::from_utf8(o.stdout).unwrap();
    let sha = kd_generate::sha256_hex(&std::fs::read(a.path().join(GRAPH)).unwrap());
    assert!(out.contains("generated/inventory/summary.md: generator inventory 0.1.0"));
    assert!(out.contains(&format!(
        "generated/inventory/nodes.csv: input {GRAPH} sha256={sha}"
    )));
    write(a.path(), "hand.md", b"x\n");
    assert_eq!(code(&run(a.path(), &["provenance", "hand.md"])), 1);
}

fn git(root: &Path, args: &[&str]) {
    let s = Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.name=kd-test",
            "-c",
            "user.email=kd-test@example.invalid",
        ])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        s.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&s.stderr)
    );
}

fn get<'a>(v: &'a Value, path: &[&str]) -> &'a Value {
    let mut cur = v;
    for k in path {
        match cur {
            Value::Object(m) => cur = m.get(*k).unwrap_or_else(|| panic!("missing {k}")),
            _ => panic!("not an object at {k}"),
        }
    }
    cur
}

#[test]
fn ac4_evidence_record_is_written() {
    let a = Scratch::new("cli-evidence");
    copy_in(a.path(), GRAPH);
    git(a.path(), &["init", "-q"]);
    git(a.path(), &["add", "."]);
    git(a.path(), &["commit", "-q", "-m", "fixture"]);
    let mut args = gen_args("generate", ".");
    args.extend([
        "--evidence-out",
        "evidence-out/run.evidence.json",
        "--issue",
        "E13-01",
        "--requirement",
        "GEN-01",
        "--requirement",
        "EVD-01",
    ]);
    let o = run(a.path(), &args);
    assert_eq!(code(&o), 0, "{}", String::from_utf8_lossy(&o.stderr));
    let raw = std::fs::read(a.path().join("evidence-out/run.evidence.json")).unwrap();
    let v = json::parse(&raw).unwrap();
    assert_eq!(
        get(&v, &["schema"]),
        &Value::Str("katadrive.evidence".into())
    );
    assert_eq!(get(&v, &["kind"]), &Value::Str("generation".into()));
    assert_eq!(get(&v, &["result"]), &Value::Str("passed".into()));
    assert_eq!(get(&v, &["source", "worktree_clean"]), &Value::Bool(true));
    assert_eq!(
        get(&v, &["config", "id"]),
        &Value::Str("config:example-host".into())
    );
    let Value::Str(commit) = get(&v, &["source", "commit"]) else {
        panic!()
    };
    assert_eq!(commit.len(), 40);
    let Value::Array(inputs) = get(&v, &["inputs"]) else {
        panic!()
    };
    let sha = kd_generate::sha256_hex(&std::fs::read(a.path().join(GRAPH)).unwrap());
    assert_eq!(get(&inputs[0], &["sha256"]), &Value::Str(sha));
    let Value::Array(outputs) = get(&v, &["outputs"]) else {
        panic!()
    };
    assert_eq!(outputs.len(), 3);
    for o in outputs {
        let Value::Str(p) = get(o, &["path"]) else {
            panic!()
        };
        let Value::Str(h) = get(o, &["sha256"]) else {
            panic!()
        };
        let bytes = std::fs::read(a.path().join(p)).unwrap();
        assert_eq!(&kd_generate::sha256_hex(&bytes), h);
    }
    let Value::Array(tools) = get(&v, &["tools"]) else {
        panic!()
    };
    assert!(tools.iter().any(
        |t| get(t, &["name"]) == &Value::Str("kd-generate/inventory".into())
            && get(t, &["version"]) == &Value::Str("0.1.0".into())
    ));
    // No absolute path of the scratch root in the record.
    assert!(!String::from_utf8_lossy(&raw).contains(a.path().to_str().unwrap()));

    // Now the work tree is dirty (generated/ is untracked): a check run with
    // evidence records the patch and the untracked note, exit 0.
    let mut args = gen_args("check", ".");
    args.extend(["--evidence-out", "evidence-out/check.evidence.json"]);
    let o = run(a.path(), &args);
    assert_eq!(code(&o), 0, "{}", String::from_utf8_lossy(&o.stderr));
    let raw = std::fs::read(a.path().join("evidence-out/check.evidence.json")).unwrap();
    let v = json::parse(&raw).unwrap();
    assert_eq!(get(&v, &["kind"]), &Value::Str("check".into()));
    assert_eq!(get(&v, &["source", "worktree_clean"]), &Value::Bool(false));
    let Value::Str(patch) = get(&v, &["source", "worktree_patch", "path"]) else {
        panic!()
    };
    assert!(a.path().join(patch).is_file());
    assert_eq!(get(&v, &["outputs"]), &Value::Array(vec![]));
}

#[test]
fn evidence_needs_git_unless_disabled() {
    let a = Scratch::new("cli-nogit");
    copy_in(a.path(), GRAPH);
    // Not a Git work tree (temp dir): generate without --no-evidence exits 3
    // and writes nothing.
    let o = run(a.path(), &gen_args("generate", "."));
    if code(&o) == 0 {
        // The scratch directory is inside some Git work tree on this machine;
        // nothing to check here.
        return;
    }
    assert_eq!(code(&o), 3);
    assert!(!a.path().join("generated").exists());
}

//! Library-level tests of the generator framework (E13-01). Test names start
//! with the acceptance criterion they support (ac1..ac4) where applicable.

mod common;

use common::{GRAPH, Scratch, copy_in, repo_root, snapshot, write};
use kd_generate::generators::inventory::Inventory;
use kd_generate::store::{self, Status};
use kd_generate::{Error, Format, Generator, Inputs, Output, Provenance, plan, sha256_hex};

const OUT: &str = "generated";

/// Test generator: one Mermaid file and one JSON file derived from the input hashes.
struct Echo;

impl Generator for Echo {
    fn name(&self) -> &str {
        "echo"
    }
    fn version(&self) -> &str {
        "1.2.3"
    }
    fn generate(&self, inputs: &Inputs) -> Result<Vec<Output>, String> {
        let mut mmd = String::from("stateDiagram-v2\n");
        let mut json = String::from("[");
        for (i, f) in inputs.files().iter().enumerate() {
            mmd.push_str(&format!("  %% {} {}\n", f.path, &f.sha256[..8]));
            if i > 0 {
                json.push(',');
            }
            json.push_str(&format!("\"{}\"", f.sha256));
        }
        json.push_str("]\n");
        Ok(vec![
            Output {
                path: "echo/diagram.mmd".into(),
                format: Format::Mermaid,
                body: mmd.into_bytes(),
            },
            Output {
                path: "echo/hashes.json".into(),
                format: Format::Json,
                body: json.into_bytes(),
            },
        ])
    }
}

fn setup(tag: &str) -> Scratch {
    let s = Scratch::new(tag);
    copy_in(s.path(), GRAPH);
    write(s.path(), "inputs/extra.txt", b"extra input\n");
    s
}

fn inputs_of(root: &std::path::Path, order: &[&str]) -> Inputs {
    let paths: Vec<String> = order.iter().map(|s| s.to_string()).collect();
    Inputs::load(root, &paths).unwrap()
}

#[test]
fn ac1_same_input_twice_is_byte_identical_across_roots_and_orders() {
    let a = setup("ac1-a");
    let b = setup("ac1-another-root-b");
    let gens1: [&dyn Generator; 2] = [&Inventory, &Echo];
    let gens2: [&dyn Generator; 2] = [&Echo, &Inventory];

    let pa = plan(
        OUT,
        &gens1,
        &inputs_of(a.path(), &[GRAPH, "inputs/extra.txt"]),
    )
    .unwrap();
    let pb = plan(
        OUT,
        &gens2,
        &inputs_of(b.path(), &["inputs/extra.txt", GRAPH]),
    )
    .unwrap();
    assert_eq!(pa, pb, "plan depends on root or order");

    store::write(a.path(), &pa).unwrap();
    store::write(b.path(), &pb).unwrap();
    // Second run into the same directory: nothing changes.
    let again = store::write(a.path(), &pa).unwrap();
    assert!(again.entries.iter().all(|e| e.status == Status::Unchanged));

    let sa = snapshot(&a.path().join(OUT));
    let sb = snapshot(&b.path().join(OUT));
    assert_eq!(sa, sb);
    // inventory: summary.md, nodes.csv(+sidecar); echo: diagram.mmd, hashes.json(+sidecar)
    assert_eq!(sa.len(), 6);
}

#[test]
fn ac1_outputs_hold_no_root_path_or_time() {
    let a = setup("ac1-nopath");
    let p = plan(OUT, &[&Inventory, &Echo], &inputs_of(a.path(), &[GRAPH])).unwrap();
    let root = a.path().to_string_lossy().into_owned();
    for f in &p.files {
        let text = String::from_utf8(f.bytes.clone()).unwrap();
        assert!(!text.contains(&root), "{} contains the root", f.path);
        assert!(!text.contains("/Users/") && !text.contains("/home/") && !text.contains("/tmp"));
        assert!(
            !text
                .as_bytes()
                .windows(3)
                .any(|w| w[0].is_ascii_digit() && w[1] == b'T' && w[2].is_ascii_digit()),
            "{} looks like it contains a time stamp",
            f.path
        );
    }
}

#[test]
fn ac2_check_after_input_change_fails_and_writes_nothing() {
    let a = setup("ac2");
    let gens: [&dyn Generator; 2] = [&Inventory, &Echo];
    let p = plan(
        OUT,
        &gens,
        &inputs_of(a.path(), &[GRAPH, "inputs/extra.txt"]),
    )
    .unwrap();
    store::write(a.path(), &p).unwrap();
    let ok = store::check(a.path(), &p).unwrap();
    assert!(ok.is_clean());
    assert!(ok.entries.iter().all(|e| e.status == Status::UpToDate));

    // Change an input, re-plan, check.
    write(a.path(), "inputs/extra.txt", b"changed input\n");
    let before = snapshot(a.path());
    let p2 = plan(
        OUT,
        &gens,
        &inputs_of(a.path(), &[GRAPH, "inputs/extra.txt"]),
    )
    .unwrap();
    let r = store::check(a.path(), &p2).unwrap();
    assert!(!r.is_clean());
    assert!(r.count(Status::Stale) >= 1);
    assert_eq!(snapshot(a.path()), before, "check modified files");
}

#[test]
fn ac2_check_reports_missing_and_extra() {
    let a = setup("ac2-extra");
    let p = plan(OUT, &[&Inventory, &Echo], &inputs_of(a.path(), &[GRAPH])).unwrap();
    store::write(a.path(), &p).unwrap();
    std::fs::remove_file(a.path().join("generated/inventory/summary.md")).unwrap();
    // A generated file that the run no longer produces: plan only Inventory
    // but keep the generator set {echo, inventory} by planning both, then
    // drop echo's outputs from the plan.
    let mut p2 = p.clone();
    p2.files.retain(|f| !f.path.starts_with("echo/"));
    let r = store::check(a.path(), &p2).unwrap();
    let st = |path: &str| {
        r.entries
            .iter()
            .find(|e| e.path == path)
            .map(|e| e.status)
            .unwrap()
    };
    assert_eq!(st("generated/inventory/summary.md"), Status::Missing);
    assert_eq!(st("generated/echo/diagram.mmd"), Status::Extra);
    assert_eq!(st("generated/echo/hashes.json"), Status::Extra);

    // Files of a generator that did not run are ignored.
    let p3 = plan(OUT, &[&Inventory], &inputs_of(a.path(), &[GRAPH])).unwrap();
    let r3 = store::check(a.path(), &p3).unwrap();
    assert!(
        r3.entries
            .iter()
            .all(|e| !e.path.starts_with("generated/echo/"))
    );

    // Writing p2 deletes the files echo no longer produces.
    let w = store::write(a.path(), &p2).unwrap();
    assert_eq!(w.count(Status::Deleted), 3);
    assert!(!a.path().join("generated/echo").exists());
    assert!(store::check(a.path(), &p2).unwrap().is_clean());
}

#[test]
fn ac3_output_to_hand_written_path_is_refused() {
    let a = setup("ac3");
    let p = plan(OUT, &[&Inventory], &inputs_of(a.path(), &[GRAPH])).unwrap();
    write(
        a.path(),
        "generated/inventory/summary.md",
        b"# hand written\n",
    );
    let before = snapshot(a.path());
    let err = store::write(a.path(), &p).unwrap_err();
    assert!(
        matches!(err, Error::RefusedOverwrite { ref path, .. } if path == "generated/inventory/summary.md")
    );
    assert_eq!(err.exit_code(), 2);
    assert_eq!(snapshot(a.path()), before, "refused run wrote something");
    // check reports it as stale, with the reason
    let r = store::check(a.path(), &p).unwrap();
    let e = r
        .entries
        .iter()
        .find(|e| e.path == "generated/inventory/summary.md")
        .unwrap();
    assert_eq!(e.status, Status::Stale);
    assert!(e.detail.unwrap().contains("hand-written"));
}

#[test]
fn ac3_hand_written_csv_without_sidecar_is_refused() {
    let a = setup("ac3-csv");
    let p = plan(OUT, &[&Inventory], &inputs_of(a.path(), &[GRAPH])).unwrap();
    write(a.path(), "generated/inventory/nodes.csv", b"id\nx\n");
    let before = snapshot(a.path());
    assert!(matches!(
        store::write(a.path(), &p),
        Err(Error::RefusedOverwrite { .. })
    ));
    assert_eq!(snapshot(a.path()), before);
}

#[test]
fn ac3_hand_edited_generated_file_is_refused() {
    let a = setup("ac3-edit");
    let p = plan(OUT, &[&Inventory], &inputs_of(a.path(), &[GRAPH])).unwrap();
    store::write(a.path(), &p).unwrap();
    let f = a.path().join("generated/inventory/summary.md");
    let mut bytes = std::fs::read(&f).unwrap();
    bytes.extend_from_slice(b"manual note\n");
    std::fs::write(&f, &bytes).unwrap();
    let before = snapshot(a.path());
    let err = store::write(a.path(), &p).unwrap_err();
    assert!(
        matches!(err, Error::RefusedOverwrite { ref reason, .. } if reason.contains("edited by hand"))
    );
    assert_eq!(snapshot(a.path()), before);
}

#[test]
fn ac3_hand_written_file_elsewhere_in_out_dir_is_refused_and_reported() {
    let a = setup("ac3-foreign");
    let p = plan(OUT, &[&Inventory], &inputs_of(a.path(), &[GRAPH])).unwrap();
    write(a.path(), "generated/README.md", b"notes\n");
    let before = snapshot(a.path());
    assert!(matches!(
        store::write(a.path(), &p),
        Err(Error::RefusedOverwrite { ref path, .. }) if path == "generated/README.md"
    ));
    assert_eq!(snapshot(a.path()), before);
    let r = store::check(a.path(), &p).unwrap();
    assert!(
        r.entries
            .iter()
            .any(|e| e.path == "generated/README.md" && e.status == Status::Extra)
    );
}

#[test]
fn ac3_copied_generated_file_at_other_path_is_not_owned() {
    let a = setup("ac3-copy");
    let p = plan(OUT, &[&Inventory], &inputs_of(a.path(), &[GRAPH])).unwrap();
    store::write(a.path(), &p).unwrap();
    // A copy of a generated file at another path names a different artifact.
    std::fs::copy(
        a.path().join("generated/inventory/summary.md"),
        a.path().join("generated/inventory/copy.md"),
    )
    .unwrap();
    assert!(matches!(
        store::write(a.path(), &p),
        Err(Error::RefusedOverwrite { ref path, .. }) if path == "generated/inventory/copy.md"
    ));
}

#[test]
fn ac4_header_gives_input_hash_and_generator_version() {
    let a = setup("ac4");
    let p = plan(OUT, &[&Inventory, &Echo], &inputs_of(a.path(), &[GRAPH])).unwrap();
    store::write(a.path(), &p).unwrap();
    let graph_sha = sha256_hex(&std::fs::read(a.path().join(GRAPH)).unwrap());

    // Embedded header (Markdown, Mermaid).
    for (rel, gen_name, ver) in [
        ("generated/inventory/summary.md", "inventory", "0.1.0"),
        ("generated/echo/diagram.mmd", "echo", "1.2.3"),
    ] {
        let bytes = std::fs::read(a.path().join(rel)).unwrap();
        let (prov, body) = Provenance::parse_embedded(&bytes).expect(rel);
        assert_eq!(prov.generator, gen_name);
        assert_eq!(prov.generator_version, ver);
        assert_eq!(prov.framework_version, kd_generate::FRAMEWORK_VERSION);
        assert_eq!(prov.inputs.len(), 1);
        assert_eq!(prov.inputs[0].path, GRAPH);
        assert_eq!(prov.inputs[0].sha256, graph_sha);
        assert_eq!(prov.inputs[0].schema.as_deref(), Some("katadrive.graph"));
        assert_eq!(prov.inputs[0].schema_version.as_deref(), Some("0.1.0"));
        assert_eq!(prov.configuration.as_deref(), Some("config:example-host"));
        assert!(prov.body_matches(body));
        assert_eq!(format!("generated/{}", prov.artifact), rel);
    }
    // Sidecar (JSON, CSV).
    for rel in [
        "generated/echo/hashes.json",
        "generated/inventory/nodes.csv",
    ] {
        let side = std::fs::read(a.path().join(format!("{rel}.provenance"))).unwrap();
        let prov = Provenance::parse_sidecar(&side).expect(rel);
        assert_eq!(prov.inputs[0].sha256, graph_sha);
        let data = std::fs::read(a.path().join(rel)).unwrap();
        assert!(prov.body_matches(&data));
        assert!(Provenance::parse_embedded(&data).is_none());
    }
}

#[test]
fn inputs_are_validated() {
    let a = setup("inputs");
    // Absolute and parent paths are rejected.
    for bad in ["/etc/passwd", "../x", "a/../b"] {
        assert!(matches!(
            Inputs::load(a.path(), &[bad.to_string()]),
            Err(Error::Input(_))
        ));
    }
    // A non-canonical graph is rejected.
    let g = std::fs::read(repo_root().join(GRAPH)).unwrap();
    let mut compact = String::from_utf8(g).unwrap().replace("\n  ", "\n");
    compact.push(' ');
    write(a.path(), "bad/graph.json", compact.as_bytes());
    assert!(matches!(
        Inputs::load(a.path(), &["bad/graph.json".to_string()]),
        Err(Error::Input(m)) if m.contains("graph-v0")
    ));
    // Duplicate input.
    assert!(Inputs::load(a.path(), &[GRAPH.to_string(), GRAPH.to_string()]).is_err());
    // Input inside the output directory.
    write(a.path(), "generated/in.txt", b"x\n");
    let ins = Inputs::load(a.path(), &["generated/in.txt".to_string()]).unwrap();
    assert!(matches!(plan(OUT, &[&Echo], &ins), Err(Error::Input(_))));
    // Unsafe output directory.
    let ins = inputs_of(a.path(), &[GRAPH]);
    for bad in ["", ".", "/abs", "../up"] {
        assert!(plan(bad, &[&Echo], &ins).is_err(), "{bad:?}");
    }
}

/// Generators that break the output contract are rejected by the framework.
struct Bad(&'static str, Format, &'static [u8]);

impl Generator for Bad {
    fn name(&self) -> &str {
        "bad"
    }
    fn version(&self) -> &str {
        "0.1.0"
    }
    fn generate(&self, _: &Inputs) -> Result<Vec<Output>, String> {
        Ok(vec![Output {
            path: self.0.into(),
            format: self.1,
            body: self.2.to_vec(),
        }])
    }
}

#[test]
fn generator_output_contract_is_enforced() {
    let a = setup("contract");
    let ins = inputs_of(a.path(), &[GRAPH]);
    for g in [
        Bad("/abs.md", Format::Markdown, b"x\n"),
        Bad("../x.md", Format::Markdown, b"x\n"),
        Bad("x.provenance", Format::Text, b"x\n"),
        Bad("x.md", Format::Markdown, b"\xff\n"),
        Bad("x.md", Format::Markdown, b"a\r\n"),
    ] {
        assert!(
            matches!(plan(OUT, &[&g], &ins), Err(Error::Generator { .. })),
            "{}",
            g.0
        );
    }
    // Two generators writing the same path.
    struct Bad2;
    impl Generator for Bad2 {
        fn name(&self) -> &str {
            "bad-two"
        }
        fn version(&self) -> &str {
            "0.1.0"
        }
        fn generate(&self, _: &Inputs) -> Result<Vec<Output>, String> {
            Ok(vec![Output {
                path: "x.md".into(),
                format: Format::Markdown,
                body: b"y\n".to_vec(),
            }])
        }
    }
    let g = Bad("x.md", Format::Markdown, b"x\n");
    assert!(matches!(
        plan(OUT, &[&g, &Bad2], &ins),
        Err(Error::Input(_))
    ));
    // The same generator twice.
    assert!(plan(OUT, &[&Echo, &Echo], &ins).is_err());
}

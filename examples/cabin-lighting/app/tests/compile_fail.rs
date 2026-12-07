//! Compile-fail tests of the typestate start-up procedure (E08-03; CORE-03,
//! VFY-01, hypothesis H2).
//!
//! Each file in `tests/compile_fail/*.rs` tries one operation that ADR-0008
//! §6 TS-1 forbids and must be rejected by the compiler with the output
//! recorded in its `.stderr` file. `tests/compile_fail/pass/` holds the valid
//! counterpart, which must compile.
//!
//! Each case declares in its header which forbidden operation it covers
//! (`forbids: TS1-F<n>`) and the rustc error code it expects
//! (`expected-error: E<nnnn>`). [`case_headers_cover_adr_and_match_stderr`]
//! checks, without running the compiler, that
//!
//! * every forbidden operation F1 to F4 of ADR-0008 TS-1 has a case,
//! * every case has a `.stderr` file whose first error has the declared code.
//!
//! The `.stderr` files are exact compiler output of the toolchain pinned in
//! `rust-toolchain.toml` and change with the compiler version. After a
//! deliberate toolchain update (ADR-0006), regenerate them with
//! `TRYBUILD=overwrite cargo test -p kd-lighting-app --test compile_fail` and
//! review the diff. The header check keeps holding across such an update as
//! long as each case still fails for the declared reason, which is what
//! guards against a case that starts failing for an unrelated reason.

use std::fs;
use std::path::Path;

/// The forbidden operations listed in ADR-0008 §6, row TS-1.
const ADR_FORBIDDEN: [&str; 4] = ["TS1-F1", "TS1-F2", "TS1-F3", "TS1-F4"];

#[test]
fn compile_fail() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fail/*.rs");
    t.pass("tests/compile_fail/pass/*.rs");
}

fn header_value<'a>(source: &'a str, key: &str) -> Option<&'a str> {
    source
        .lines()
        .take_while(|l| l.starts_with("//!"))
        .find_map(|l| l.trim_start_matches("//!").trim().strip_prefix(key))
        .map(str::trim)
}

#[test]
fn case_headers_cover_adr_and_match_stderr() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/compile_fail");
    let mut cases: Vec<_> = fs::read_dir(&dir)
        .expect("read tests/compile_fail")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    cases.sort();
    assert!(!cases.is_empty(), "no compile-fail cases found");

    let mut covered: Vec<String> = Vec::new();
    for case in &cases {
        let name = case.file_name().unwrap().to_string_lossy().into_owned();
        let source = fs::read_to_string(case).expect("read case");
        let forbids = header_value(&source, "forbids:")
            .unwrap_or_else(|| panic!("{name}: missing `forbids:` header"));
        for id in forbids.split(',').map(str::trim) {
            assert!(
                ADR_FORBIDDEN.contains(&id),
                "{name}: `{id}` is not a forbidden operation of ADR-0008 TS-1"
            );
            covered.push(id.to_owned());
        }
        let code = header_value(&source, "expected-error:")
            .unwrap_or_else(|| panic!("{name}: missing `expected-error:` header"));
        let stderr_path = case.with_extension("stderr");
        let stderr = fs::read_to_string(&stderr_path)
            .unwrap_or_else(|_| panic!("{name}: missing {}", stderr_path.display()));
        let first_error = stderr
            .lines()
            .find(|l| l.starts_with("error"))
            .unwrap_or_else(|| panic!("{name}: no error line in .stderr"));
        assert!(
            first_error.starts_with(&format!("error[{code}]")),
            "{name}: first error is `{first_error}`, expected code {code}"
        );
    }
    for id in ADR_FORBIDDEN {
        assert!(
            covered.iter().any(|c| c == id),
            "forbidden operation {id} of ADR-0008 TS-1 has no compile-fail case"
        );
    }
}

//! Source checks of the decision function (Issue E08-02; CORE-04, RT-01,
//! CORE-03).
//!
//! These are text checks of `src/`, a review aid until the forbidden
//! dependency check of E09-03 exists. They do not parse Rust; the compiler
//! guarantees that matter are elsewhere (`#![no_std]`, no dependencies,
//! `#![forbid(unsafe_code)]`, the clippy lints in `Cargo.toml`).

use std::fs;
use std::path::Path;

fn src(name: &str) -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(name);
    let text = fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    // Drop comment lines so that the documentation may name what is
    // forbidden.
    text.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

const SOURCES: [&str; 8] = [
    "lib.rs",
    "decide.rs",
    "decision.rs",
    "command.rs",
    "event.rs",
    "mode.rs",
    "state.rs",
    "value.rs",
];

/// CORE-04: no global mutable state, no clock, no I/O, no randomness, no
/// heap in the domain sources.
#[test]
fn core_04_no_globals_clock_io_or_heap() {
    let forbidden = [
        "static ",
        "static mut",
        "thread_local!",
        "Atomic",
        "Cell<",
        "UnsafeCell",
        "unsafe ",
        "std::",
        "alloc::",
        "extern crate",
        "Instant",
        "SystemTime",
        "core::time",
        "Duration",
        "print!",
        "println!",
        "eprint",
        "dbg!",
        "Box<",
        "Vec<",
        "String",
        "Rc<",
        "Arc<",
        "rand",
        "extern \"C\"",
    ];
    let mut hits = Vec::new();
    for f in SOURCES {
        let text = src(f);
        for word in forbidden {
            for (i, line) in text.lines().enumerate() {
                // The `'static` lifetime of string literals is not a global.
                if line.replace("'static", "").contains(word) {
                    hits.push(format!(
                        "{f}: `{word}` in {:?} (code line {})",
                        line.trim(),
                        i + 1
                    ));
                }
            }
        }
    }
    assert!(hits.is_empty(), "forbidden phrases:\n{}", hits.join("\n"));
}

/// The decision function's signature: state by shared reference, event by
/// value, decision as the result. No `&mut` anywhere in the decision code.
#[test]
fn core_04_signature_and_no_mut_references() {
    let text = src("decide.rs");
    assert!(
        text.contains("pub fn decide(state: &LightingState, event: LightingEvent) -> Decision {"),
        "signature of decide changed"
    );
    for f in ["decide.rs", "decision.rs", "state.rs"] {
        assert!(!src(f).contains("&mut"), "{f} uses &mut");
    }
}

/// RT-01: no loops and no recursion in the decision code. A function body
/// (from its `fn name(` to the next top-level `fn`) must not call itself.
#[test]
fn rt_01_no_loops_or_recursion() {
    let text = src("decide.rs");
    for word in ["loop ", "loop{", "while ", "for "] {
        assert!(!text.contains(word), "decide.rs contains `{word}`");
    }
    let starts: Vec<(usize, String)> = text
        .match_indices("fn ")
        .filter_map(|(i, _)| {
            let rest = &text[i + 3..];
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            rest[name.len()..].starts_with('(').then_some((i, name))
        })
        .collect();
    assert!(starts.len() >= 10, "found {} functions", starts.len());
    for (k, (start, name)) in starts.iter().enumerate() {
        let end = starts.get(k + 1).map_or(text.len(), |(s, _)| *s);
        let body = &text[start + 3 + name.len() + 1..end];
        assert!(
            !body.contains(&format!("{name}(")),
            "function {name} calls itself"
        );
    }
}

/// CORE-03: no wildcard arm `_ =>` in the domain sources (the lints in
/// `Cargo.toml` deny them for enums; this also catches other matches).
#[test]
fn core_03_no_wildcard_arms() {
    for f in [
        "decide.rs",
        "decision.rs",
        "state.rs",
        "mode.rs",
        "command.rs",
    ] {
        let text = src(f);
        assert!(!text.contains("_ =>"), "{f} has a wildcard arm");
    }
}

//! Compile-fail tests of the time units (E07-03; CORE-05).
//!
//! Each file in `tests/compile_fail/` mixes up the units or uses an
//! unchecked operator and must be rejected by the compiler with the error
//! recorded in its `.stderr` file. `tests/compile_fail/pass/` holds the
//! valid counterpart, which must compile.
//!
//! The expected messages depend on the toolchain pinned in
//! `rust-toolchain.toml`. After a deliberate toolchain update, regenerate them
//! with `TRYBUILD=overwrite cargo test -p kd-lighting-app --test compile_fail`
//! and review the diff.

#[test]
fn compile_fail() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fail/*.rs");
    t.pass("tests/compile_fail/pass/*.rs");
}

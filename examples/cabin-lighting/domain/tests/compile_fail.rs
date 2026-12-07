//! Compile-fail tests (E07-02; CORE-02, LGT-001, LGT-002, hypothesis H2).
//!
//! Each file in `tests/compile_fail/` tries to build an invalid value through
//! the public API and must be rejected by the compiler with the error
//! recorded in its `.stderr` file. `tests/compile_fail/pass/` holds the
//! valid counterparts, which must compile, so that a failure is caused by
//! the invalid part and not by an unrelated mistake in the test file.
//!
//! The expected compiler messages depend on the toolchain pinned in
//! `rust-toolchain.toml`. After a deliberate toolchain update, regenerate them
//! with `TRYBUILD=overwrite cargo test -p kd-lighting-domain --test
//! compile_fail` and review the diff.

#[test]
fn compile_fail() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fail/*.rs");
    t.pass("tests/compile_fail/pass/*.rs");
}

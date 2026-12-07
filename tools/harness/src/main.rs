//! `kd-harness` command (docs/development/harness.md).
#![forbid(unsafe_code)]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(kd_harness::cli::main_with(&args));
}

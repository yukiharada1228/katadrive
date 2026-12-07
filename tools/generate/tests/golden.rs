//! Golden-output test method (docs/architecture/generation.md §6).
//!
//! Each generator keeps an input fixture and the expected output directory
//! under `testdata/generate/<generator>/`. The test plans the generator on the
//! fixture and runs the framework's own staleness check against the stored
//! directory: the golden files are compared byte for byte, including the
//! provenance header, so a change of the generator, its version or the input
//! fails the test until the golden files are regenerated with
//!
//! ```sh
//! cargo run -p kd-generate -- generate --no-evidence \
//!   --out-dir testdata/generate/inventory/expected \
//!   --generator inventory --input testdata/generate/inventory/input/graph.json
//! ```
//!
//! and the diff is reviewed.

mod common;

use common::{GOLDEN_OUT, GRAPH, repo_root};
use kd_generate::generators::inventory::Inventory;
use kd_generate::{Inputs, plan, store};

#[test]
fn inventory_matches_golden_output() {
    let root = repo_root();
    let inputs = Inputs::load(&root, &[GRAPH.to_string()]).unwrap();
    let p = plan(GOLDEN_OUT, &[&Inventory], &inputs).unwrap();
    let report = store::check(&root, &p).unwrap();
    for e in &report.entries {
        assert_eq!(
            e.status,
            store::Status::UpToDate,
            "{} is {} ({:?}); regenerate the golden files (see the module docs) and review the diff",
            e.path,
            e.status.as_str(),
            e.detail
        );
    }
    assert_eq!(report.entries.len(), 3);
}

#[test]
fn every_registered_generator_has_a_golden_directory() {
    for g in kd_generate::generators::all() {
        let dir = repo_root().join(format!("testdata/generate/{}/expected", g.name()));
        assert!(dir.is_dir(), "missing golden directory for {}", g.name());
    }
}

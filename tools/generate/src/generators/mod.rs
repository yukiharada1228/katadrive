//! Registry of generators available to the `kd-generate` command.
//!
//! E13-01 ships only [`inventory`], a framework example that exercises both
//! header styles (embedded and sidecar). The artifact generators of GEN-01
//! (state diagram E13-02, dependency graph and requirement table E13-06,
//! reports E13-03) are added here by their Issues.

pub mod inventory;

use crate::Generator;

/// All registered generators, sorted by name.
pub fn all() -> Vec<Box<dyn Generator>> {
    vec![Box::new(inventory::Inventory)]
}

/// Find a registered generator by name.
pub fn by_name(name: &str) -> Option<Box<dyn Generator>> {
    all().into_iter().find(|g| g.name() == name)
}

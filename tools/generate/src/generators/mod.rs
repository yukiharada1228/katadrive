//! Registry of generators available to the `kd-generate` command.
//!
//! [`inventory`] is the framework example of E13-01 (not a GEN-01 artifact).
//! [`state_diagram`] is the state transition diagram generator of E13-02. The
//! other artifact generators of GEN-01 (dependency graph and requirement table
//! E13-06, reports E13-03) are added here by their Issues.

pub mod inventory;
pub mod state_diagram;

use crate::Generator;

/// All registered generators, sorted by name.
pub fn all() -> Vec<Box<dyn Generator>> {
    vec![
        Box::new(inventory::Inventory),
        Box::new(state_diagram::StateDiagram),
    ]
}

/// Find a registered generator by name.
pub fn by_name(name: &str) -> Option<Box<dyn Generator>> {
    all().into_iter().find(|g| g.name() == name)
}

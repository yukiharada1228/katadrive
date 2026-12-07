//! lighting.md §5.3, ADR-0008 D-6: there is no SET with brightness 0; switching off is the OFF command.

use kd_lighting_domain::{Brightness, Command, CommandId};

fn main() {
    let _ = Command::Set {
        id: CommandId::FIRST,
        brightness: Brightness::OFF,
    };
}

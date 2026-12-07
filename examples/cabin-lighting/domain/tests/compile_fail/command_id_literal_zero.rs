//! LGT-005.2: command ID 0 cannot be built.

use kd_lighting_domain::CommandId;

fn main() {
    let _ = CommandId(0);
}

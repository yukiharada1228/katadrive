//! Extractor fixture (E11-07): a bin that uses its own lib.

use kd_extract_app::Wrapper;

pub fn unwrap(w: Wrapper) -> kd_extract_core::Item {
    w.item
}

fn main() {}

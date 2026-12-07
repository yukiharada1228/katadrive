//! Extractor fixture (E11-07): a package that uses types of another package.

use kd_extract_core::Item;

pub struct Wrapper {
    /// Through the re-export `kd_extract_core::Item`.
    pub item: Item,
    /// Through the defining module path.
    pub direct: kd_extract_core::model::Item,
}

#[cfg(feature = "with-core-extra")]
pub struct Extra {
    pub item: kd_extract_core_extra::Item,
}

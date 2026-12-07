//! Extractor fixture (E11-07): the dependency package.

pub mod model {
    pub struct Item(pub u8);
}

pub use model::Item;

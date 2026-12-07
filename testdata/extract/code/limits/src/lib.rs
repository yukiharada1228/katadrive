//! Extractor fixture (E11-07): elements outside the limited syntax analysis.
//! The expected report for each element is listed in
//! testdata/extract/code/README.md.

pub mod nested;

#[path = "elsewhere.rs"]
mod moved;

// L1: an item macro; the items it generates are invisible to the parser.
macro_rules! make_type {
    ($n:ident) => {
        pub struct $n;
    };
}
make_type!(Generated);

// L2: generated code.
include!(concat!(env!("OUT_DIR"), "/generated.rs"));

// L3: a trait definition (not a node kind of the extractor).
pub trait Port {
    fn call(&self) -> u8 {
        0
    }
}

// L4: a constant (not a node kind of the extractor).
pub const LIMIT: u8 = 3;

// L5: foreign functions.
unsafe extern "C" {
    fn c_side(x: u32) -> u32;
}

pub struct Holder {
    // L6: a type that is not visible from the syntax.
    pub unknown: SomeUnknownType,
    // L7: a type macro.
    pub from_macro: my_type!(),
    // L8: a local type through a module path (resolved).
    pub inner: crate::nested::Inner,
    // L9: a qualified path.
    pub assoc: <Holder as Port>::Out,
}

// L10: a blanket impl; the self type is a generic parameter.
impl<T: Clone> Port for T {}

// L11: an impl for a primitive type.
impl Port for u8 {}

// L12: trait impl methods get `{trait path}` in their IDs.
impl core::fmt::Display for Holder {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("holder")
    }
}

// L13: two impls that differ only in generic arguments share a method ID.
impl From<u8> for Holder {
    fn from(_: u8) -> Self {
        todo!()
    }
}

impl From<u16> for Holder {
    fn from(_: u16) -> Self {
        todo!()
    }
}

// L14: a macro inside an impl block.
impl Holder {
    make_methods!();

    pub fn uses_local(&self) -> nested::Inner {
        nested::Inner
    }
}

// L15: a cfg the extractor does not evaluate.
#[cfg(unix)]
pub fn only_on_unix() {}

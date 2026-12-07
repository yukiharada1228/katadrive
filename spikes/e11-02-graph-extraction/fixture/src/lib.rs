//! Stand-in for the cabin-lighting domain (E11-02 spike only).
#![no_std]

pub mod domain;
pub mod ffi;
pub mod shell;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/reason_table.rs"));
}

pub use generated::REASON_CODES;

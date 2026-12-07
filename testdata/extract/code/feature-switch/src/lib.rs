//! Extractor fixture (E11-07): feature-dependent items.
//!
//! | element | default (`base`) | `--features extra` | `--no-default-features` |
//! |---|---|---|---|
//! | `Always`, `Kind::Basic`, `Always::new` | yes | yes | yes |
//! | `Extra`, `Kind::Extended`, `Always::extra_field`, `Always::extra` | no | yes | no |
//! | `fallback` | yes | no | yes |
//! | `base_mod::base_only` | yes | yes | no |
//! | `on_bare_metal` | unknown (`target_os` is not evaluated) | unknown | unknown |
#![no_std]

pub struct Always {
    pub a: u8,
    #[cfg(feature = "extra")]
    pub extra_field: u16,
}

#[cfg(feature = "extra")]
pub struct Extra(pub u32);

pub enum Kind {
    Basic,
    #[cfg(feature = "extra")]
    Extended(Extra),
}

impl Always {
    pub fn new() -> Self {
        Always {
            a: 0,
            #[cfg(feature = "extra")]
            extra_field: 0,
        }
    }

    #[cfg(feature = "extra")]
    pub fn extra(&self) -> Extra {
        Extra(u32::from(self.extra_field))
    }
}

impl Default for Always {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(not(feature = "extra"))]
pub fn fallback() -> Always {
    Always::new()
}

#[cfg(feature = "base")]
pub mod base_mod {
    pub fn base_only(k: &crate::Kind) -> bool {
        matches!(k, crate::Kind::Basic)
    }
}

#[cfg(target_os = "none")]
pub fn on_bare_metal() {}

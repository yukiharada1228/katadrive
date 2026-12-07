//! C ABI boundary probe.

use crate::domain::Brightness;

unsafe extern "C" {
    /// Provided by the C host (not linked in this spike).
    fn kd_platform_now_ms() -> u32;
}

/// Exported to C: returns true when `value` is a valid brightness.
#[unsafe(no_mangle)]
pub extern "C" fn kd_brightness_is_valid(value: u8) -> bool {
    Brightness::try_from(value).is_ok()
}

/// Reads the host clock through the C boundary.
pub fn now_ms() -> u32 {
    // SAFETY: the C host contract (not part of this spike) provides the symbol.
    unsafe { kd_platform_now_ms() }
}

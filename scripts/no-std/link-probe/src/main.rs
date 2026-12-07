//! Link probe of the no_std / no-allocator check (Issue E10-01, CORE-01).
//!
//! Links `kd-lighting-domain` and `kd-lighting-app` into a bare-metal
//! executable for `thumbv7em-none-eabihf` without `std` and without a
//! `#[global_allocator]`. Linking succeeds only if no crate in the graph needs
//! the `alloc` crate. The program is never run (running on hardware is E17-01).
#![no_std]
#![no_main]

use core::hint::black_box;
use core::panic::PanicInfo;

use kd_lighting_app as _;
use kd_lighting_domain::{Brightness, LightingState, OnBrightness};

/// Entry symbol for the default `ld.lld` layout. The body keeps a few domain
/// calls alive so that domain code is part of the linked image.
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let state = black_box(LightingState::initial());
    let raw = black_box(50_u8);
    let on = OnBrightness::try_from(raw).ok();
    let brightness = Brightness::try_from(raw).ok();
    black_box((state.mode(), on, brightness));
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

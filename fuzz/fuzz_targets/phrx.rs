//! Projects (`.glrx`, `.phrx`, `.snrx`) from any bytes.
//! The readers it runs: `crates/photorx/src/fuzzing.rs`.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(init: photorx_fuzz::seeds("phrx"), |data: &[u8]| {
    photorx::fuzzing::phrx(data);
});

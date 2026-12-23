//! Keywords read from any bytes (embedded or a sidecar), and an export's
//! metadata written into them.
//! The readers it runs: `crates/photorx/src/fuzzing.rs`.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(init: photorx_fuzz::seeds("xmp"), |data: &[u8]| {
    photorx::fuzzing::xmp(data);
});

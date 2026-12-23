//! The previews inside RAF, CR2 and PSD files, and the header pass's
//! EXIF and sizes, from any bytes.
//! The readers it runs: `crates/photorx/src/fuzzing.rs`.
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(init: photorx_fuzz::seeds("previews"), |data: &[u8]| {
    photorx::fuzzing::previews(data);
});

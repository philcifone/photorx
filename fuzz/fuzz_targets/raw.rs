//! rx-raw on any bytes: `probe`, `preview` and `develop`.
//!
//! rawler panics on some files it does not expect. photoRx survives that
//! (`sensor::raw_image`, photorx's sound.rs), and stopping at each one
//! would hide everything behind it, so a panic inside rawler is let go
//! here. Everything else counts: a panic in rx-raw's own code, a hang, or
//! a header that talks a reader into a huge allocation.
#![no_main]

use std::panic::{AssertUnwindSafe, catch_unwind};

use libfuzzer_sys::fuzz_target;
use rx_raw::Develop;

/// Pictures up to this many pixels are developed: bigger ones take
/// seconds each, which would leave the fuzzer little to do.
const SMALL: usize = 4_000_000;
/// And past this, which no camera makes: it should fail at once, not
/// ask for the memory.
const ABSURD: usize = 1_000_000_000;

/// libFuzzer's hook stops at any panic; keep it but for rawler's own.
fn let_rawler_panic() {
    let stop = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let ours = info
            .location()
            .is_none_or(|l| !l.file().contains("vendor/rawler/"));
        if ours {
            stop(info);
        }
    }));
}

fuzz_target!(init: let_rawler_panic(), |data: &[u8]| {
    let _ = catch_unwind(AssertUnwindSafe(|| rx_raw::preview(data)));
    let size = catch_unwind(AssertUnwindSafe(|| rx_raw::probe(data)));
    if let Ok(Ok(i)) = size {
        let pixels = i.width.saturating_mul(i.height);
        if pixels <= SMALL || pixels > ABSURD {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                rx_raw::develop(data, &Develop::default())
            }));
        }
    }
});

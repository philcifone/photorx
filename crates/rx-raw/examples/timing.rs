//! How long developing takes here, and how much memory it needs:
//!
//! ```text
//! cargo run --release -p rx-raw --example timing -- PHOTO.RAF [MORE...]
//! ```
//!
//! For measuring on the server a raw will be developed on (brief
//! `docs/briefs/raw-and-dng.md`, glitchRx's point 5). It reads the files
//! and writes nothing.

use std::time::Instant;

use rx_raw::{Develop, Sensor};

/// The process's peak resident memory so far, from Linux's /proc.
fn peak_mb() -> String {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|kb| kb.parse::<u64>().ok())
        })
        .map(|kb| format!("{} MB", kb / 1024))
        .unwrap_or_else(|| "unknown".into())
}

fn main() {
    println!("threads: {}", rayon_threads());
    for path in std::env::args().skip(1) {
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                println!("{path}: {e}");
                continue;
            }
        };
        let t = Instant::now();
        let info = rx_raw::probe(&bytes);
        let probe = t.elapsed();
        let t = Instant::now();
        let preview = rx_raw::preview(&bytes);
        let preview_t = t.elapsed();
        let t = Instant::now();
        let sensor = match Sensor::decode(&bytes) {
            Ok(s) => s,
            Err(e) => {
                println!("{path}: {e}");
                continue;
            }
        };
        let decode = t.elapsed();
        let t = Instant::now();
        let small = sensor.render(&Develop::default(), Some(1600)).unwrap();
        let render_small = t.elapsed();
        let t = Instant::now();
        let full = sensor.render(&Develop::default(), None).unwrap();
        let render_full = t.elapsed();
        println!(
            "{path}\n  {:?}\n  probe {probe:.0?}, preview {preview_t:.0?} ({}), decode and demosaic {decode:.2?},\n  \
             develop {}x{} {render_small:.0?}, full {}x{} {render_full:.2?}, kept {} MB, peak {}",
            info.map(|i| format!("{} {}, {}x{}", i.make, i.model, i.width, i.height)),
            match preview {
                Ok(Some(p)) => format!("{}x{}", p.width, p.height),
                Ok(None) => "none".into(),
                Err(e) => e.to_string(),
            },
            small.width,
            small.height,
            full.width,
            full.height,
            sensor.memory() / 1_000_000,
            peak_mb(),
        );
    }
}

fn rayon_threads() -> usize {
    rayon::current_num_threads()
}

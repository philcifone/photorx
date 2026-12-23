//! What the targets share.

/// Write a target's starting files into the folder `scripts/fuzz.sh` names
/// (libFuzzer calls this before it reads that folder).
pub fn seeds(target: &str) {
    if let Some(dir) = std::env::var_os("FUZZ_SEEDS") {
        photorx::fuzzing::seeds(target, dir.as_ref());
    }
}

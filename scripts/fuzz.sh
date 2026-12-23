#!/usr/bin/env bash
# Fuzz one file reader (fuzz/fuzz_targets/TARGET.rs) for some minutes, on
# one core at the lowest priority, so anything else comes first.
#
#   scripts/fuzz.sh TARGET [MINUTES]     (default: 15)
#
# Needs `rustup toolchain install nightly` and `cargo install cargo-fuzz`.
# A crash, a hang or a runaway allocation is saved in fuzz/artifacts/TARGET:
# fix it, and make that file a regression test.
set -euo pipefail
cd "$(dirname "$0")/.."

target=${1:?usage: scripts/fuzz.sh TARGET [MINUTES]}
minutes=${2:-15}
corpus=fuzz/corpus/$target
mkdir -p "$corpus"

# Where to start from. The app's own readers get small files the target
# writes itself (photorx's fuzzing.rs), plus an AVIF, which photoRx can read
# but the `image` crate cannot write. `raw` gets the raw fixtures' first part. Whole ones are tens of
# megabytes, too slow to mangle by the thousand, and the headers, which say
# how to read the rest, are at the start.
export FUZZ_SEEDS=$PWD/$corpus
case $target in
decode | previews)
    # The site's build has some; without it, no AVIF seed.
    avif=$(find site/dist -name '*.avif' -size -40k 2>/dev/null | sort | head -n 1)
    [ -z "$avif" ] || [ -f "$corpus/seed-avif" ] || cp "$avif" "$corpus/seed-avif"
    ;;
raw)
    for f in crates/rx-raw/fixtures/*.{RAF,CR2,dng}; do
        [ -f "$f" ] || continue
        [ -f "$corpus/seed-$(basename "$f")" ] || head -c 262144 "$f" >"$corpus/seed-$(basename "$f")"
    done
    ;;
esac

# Any single request for over 2 GB is refused, as a machine short of memory
# would: a reader that takes no for an answer (the AVIF one does) carries on,
# and one that does not ends the program, which is the finding. (One MB
# under libFuzzer's own limit below, which stops at the asking.)
export ASAN_OPTIONS=allocator_may_return_null=1:max_allocation_size_mb=2047
# Several seconds on one input is a hang, and 2 GB held at once is too much.
# RAYON_NUM_THREADS keeps the reader itself to one core too.
export RAYON_NUM_THREADS=1
exec nice -n 19 cargo +nightly fuzz run "$target" -- \
    -max_total_time="${FUZZ_SECONDS:-$((minutes * 60))}" \
    -timeout=10 -rss_limit_mb=2048 -max_len=524288

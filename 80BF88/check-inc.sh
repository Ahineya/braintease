#!/usr/bin/env bash
set -euo pipefail
usage() {
    echo "usage: $0 [PC DOS 1.00 disk image or boot sector] [--bios IBM 5150 U33 ROM] [--basic IBM Cassette BASIC ROM]" >&2
    exit 2
}
absolute_path() {
    if [[ $1 == /* ]]; then printf '%s' "$1"; else printf '%s/%s' "$PWD" "$1"; fi
}
boot_sector=''
bios_rom=''
basic_rom=''
while [[ $# -gt 0 ]]; do
    case $1 in
        --bios)
            [[ $# -ge 2 && -z $bios_rom ]] || usage
            bios_rom=$(absolute_path "$2")
            shift 2
            ;;
        --basic)
            [[ $# -ge 2 && -z $basic_rom ]] || usage
            basic_rom=$(absolute_path "$2")
            shift 2
            ;;
        -*)
            usage
            ;;
        *)
            [[ -z $boot_sector ]] || usage
            boot_sector=$(absolute_path "$1")
            shift
            ;;
    esac
done
[[ -z $basic_rom || -n $bios_rom ]] || usage
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Architectural projections replay their supplied queue with nominal timing.
# The timing fixture and system tests exercise the live BIU.
expand_snapshot() {
    printf '#define SNAPSHOT_TIMING 1\n#include "%s/%s"\n' "$PWD" "$1" > "$work/snapshot.bfm"
    bfm expand "$work/snapshot.bfm" --strip-comments -o "$2"
}
expand_snapshot step.bfm "$work/8088.bf"
expand_snapshot run.bfm "$work/run.bf"
expand_snapshot run-io.bfm "$work/run-io.bf"
bfm expand run-io.bfm --strip-comments -o "$work/live.bf"
bfm expand timing.bfm --strip-comments -o "$work/timing.bf"
gzip -dc references/SingleStepTests/v2/biu-sample.json.gz |
    cargo run --quiet --release --locked --bin bf8088-check -- --check-biu "$work/timing.bf"
echo "PASS: hardware final queue and per-clock bus timing fixture"
# The standalone CLI and the embedded engine use different release profiles.
plain_target="${CARGO_TARGET_DIR:-$PWD/target}/plain-bf"
cargo build --quiet --release --locked --manifest-path ../src/rust-bf/Cargo.toml \
    --no-default-features --bin bf --target-dir "$plain_target"
python3 fixtures/check-byte-bus.py "$work/live.bf" "$plain_target/release/bf" --no-optimize --cell-size 16
gzip -dc references/SingleStepTests/v2/isa-sample.json.gz |
    cargo run --quiet --release --locked --bin bf8088-check -- --check-isa "$work/run-io.bf"
gzip -dc references/SingleStepTests/v2/40.json.gz references/SingleStepTests/v2/80.7-bf.json.gz |
    cargo run --quiet --release --locked --bin bf8088-check -- "$work/8088.bf" "$work/run.bf" "$work/run-io.bf" "$boot_sector" "$bios_rom" "$basic_rom" "$work/live.bf"

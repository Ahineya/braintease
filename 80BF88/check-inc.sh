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

bfm expand fixtures/ram-roundtrip.bfm --strip-comments -o "$work/ram-roundtrip.bf"
bf --no-optimize --no-wrap-tape --cell-size 16 --tape-size 4000 "$work/ram-roundtrip.bf" > "$work/demo.out"
printf '\000Z\001\001\000' > "$work/demo.expected"
cmp "$work/demo.expected" "$work/demo.out"
echo 'PASS: standalone BF wrote to RAM, fetched INC AX, preserved its neighbor, and overwrote the opcode with zero.'

bfm expand fixtures/prefetch.bfm --strip-comments -o "$work/prefetch.bf"
bf --no-optimize --no-wrap-tape --cell-size 16 --tape-size 4000 "$work/prefetch.bf" > "$work/prefetch.out"
printf 'HH' > "$work/prefetch.expected"
cmp "$work/prefetch.expected" "$work/prefetch.out"
echo 'PASS: standalone literal BF executed a stale opcode, jumped back and fetched its replacement.'

# Hardware snapshots have no in-flight fetch phase. Replay their supplied bytes
# with nominal timing, then exercise the complete BIU in the system images.
expand_snapshot() {
    printf '#define SNAPSHOT_TIMING 1\n#include "%s/%s"\n' "$PWD" "$1" > "$work/snapshot.bfm"
    bfm expand "$work/snapshot.bfm" --strip-comments -o "$2"
}
expand_snapshot step.bfm "$work/8088.bf"
expand_snapshot run.bfm "$work/run.bf"
expand_snapshot run-io.bfm "$work/run-io.bf"
expand_snapshot run-host-ram.bfm "$work/snapshot-host.bf"
bfm expand run-host-ram.bfm --strip-comments -o "$work/live-host.bf"
bfm expand run-io.bfm --strip-comments -o "$work/live-tape.bf"
gzip -dc references/SingleStepTests/v2/40.json.gz references/SingleStepTests/v2/80.7-bf.json.gz |
    cargo run --quiet --release --locked --bin bf8088-check -- "$work/8088.bf" "$work/run.bf" "$work/run-io.bf" "$boot_sector" "$bios_rom" "$basic_rom" "$work/snapshot-host.bf" "$work/live-host.bf" "$work/live-tape.bf"

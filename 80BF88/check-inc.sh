#!/usr/bin/env bash
set -euo pipefail
if [[ $# -gt 1 ]]; then
    echo "usage: $0 [PC DOS 1.00 disk image or boot sector]" >&2
    exit 2
fi
if [[ $# -eq 1 && $1 != /* ]]; then
    set -- "$PWD/$1"
fi
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

bfm expand fixtures/ram-roundtrip.bfm --strip-comments -o "$work/ram-roundtrip.bf"
bf --no-optimize --no-wrap-tape --cell-size 16 --tape-size 4000 "$work/ram-roundtrip.bf" > "$work/demo.out"
printf '\000Z\001\001\000' > "$work/demo.expected"
cmp "$work/demo.expected" "$work/demo.out"
echo 'PASS: standalone BF wrote to RAM, fetched INC AX, preserved its neighbor, and overwrote the opcode with zero.'

bfm expand step.bfm --strip-comments -o "$work/8088.bf"
bfm expand run.bfm --strip-comments -o "$work/run.bf"
gzip -dc references/SingleStepTests/v2/40.json.gz references/SingleStepTests/v2/80.7-bf.json.gz |
    cargo run --quiet --release --locked --bin bf8088-check -- "$work/8088.bf" "$work/run.bf" "$@"

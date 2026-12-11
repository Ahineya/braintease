#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 3 ]]; then
    echo "usage: $0 IBM_5150_U33_ROM CASSETTE_BASIC_ROM PC_DOS_1.00_RAW_DISK" >&2
    exit 2
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
project=$(cd "$(dirname "$0")" && pwd)
bfm expand "$project/run-io.bfm" --strip-comments -o "$work/run-io.bf"
cargo run --quiet --release --locked --manifest-path "$project/Cargo.toml" \
    --bin bf8088-check -- --boot "$work/run-io.bf" "$1" "$2" "$3"

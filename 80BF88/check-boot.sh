#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
if [[ ${1:-} == --cold-boot || ${1:-} == --skip-post ]]; then
    post=$1
    shift
else
    post=--skip-post
fi
if [[ $# -ne 3 ]]; then
    echo "usage: $0 [--cold-boot | --skip-post] IBM_5150_U33_ROM CASSETTE_BASIC_ROM PC_DOS_1.00_RAW_DISK" >&2
    exit 2
fi
exec "$root/scripts/run-80bf88.sh" --check "$post" "$@"

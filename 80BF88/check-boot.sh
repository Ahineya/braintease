#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 3 ]]; then
    echo "usage: $0 IBM_5150_U33_ROM CASSETTE_BASIC_ROM PC_DOS_1.00_RAW_DISK" >&2
    exit 2
fi

root=$(cd "$(dirname "$0")/.." && pwd)
exec "$root/scripts/run-80bf88.sh" --check "$@"

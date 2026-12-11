#!/usr/bin/env bash
# Build the Brainfuck CPU and boot the original IBM PC DOS diskette.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
project="$root/80BF88"
out=${BF88_BUILD:-$root/build/80bf88}
mode=--interactive

usage() {
    cat <<'HELP'
Usage: scripts/run-80bf88.sh [--check | --build-only] [BIOS BASIC DISK]

Cold-boot an interactive 80BF88. Type at the DOS date prompt and A>.
Ctrl+] exits. An 80-column terminal with 26 rows fits the screen and status.

  --check       Run the scripted PC DOS 1.00 date and DIR regression
  --build-only  Update the release tools and expanded CPU without booting

Defaults under build/80bf88/media (or $BF88_BUILD/media):
  5700051.bin   IBM 5150 U33 BIOS, April 24, 1981 (8 KiB)
  BASIC100.rom  Cassette BASIC C1.00 U29–U32 combined (32 KiB)
  PCDOS100.img  Raw PC DOS 1.00 floppy, mounted read-only (160 KiB)
HELP
}

case "${1:-}" in
    -h|--help) usage; exit 0 ;;
    --check|--build-only) mode=$1; shift ;;
esac
case $# in
    0) set -- "$out/media/5700051.bin" "$out/media/BASIC100.rom" "$out/media/PCDOS100.img" ;;
    3) ;;
    *) usage >&2; exit 2 ;;
esac
if [[ "$mode" != --build-only ]]; then
    for media in "$@"; do
        if [[ ! -f "$media" || ! -r "$media" ]]; then
            echo "Missing boot media: $media" >&2
            usage >&2
            exit 2
        fi
    done
    if [[ "$mode" == --interactive && ( ! -t 0 || ! -t 1 ) ]]; then
        echo 'Interactive boot needs a terminal. Use --check for a scripted boot.' >&2
        exit 2
    fi
fi

mkdir -p "$out"
out=$(cd "$out" && pwd)
bin="$out/cargo/release"
for tool in "$root/src/bf-macro-expander" "$project"; do
    echo "[80BF88] Checking release build: ${tool##*/} (Cargo reuses unchanged artifacts)" >&2
    cargo build --locked --release --manifest-path "$tool/Cargo.toml" --target-dir "$out/cargo"
done

python3 "$root/scripts/build-80bf88.py" "$out"
image="$out/run-io.bf"
if [[ "$mode" == --build-only ]]; then exit 0; fi
if [[ "$mode" == --check ]]; then mode=--boot; fi
echo "[80BF88] Loading and optimizing the Brainfuck CPU for cold boot..." >&2
exec "$bin/bf8088-check" "$mode" "$image" "$@"

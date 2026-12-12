#!/usr/bin/env bash
# Build the Brainfuck CPU and boot the original IBM PC DOS diskette.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
project="$root/80BF88"
out=${BF88_BUILD:-$root/build/80bf88}
mode=--interactive
post=cached
case "$(uname -m)" in
    arm64|aarch64|x86_64|amd64) jit=true ;;
    *) jit=false ;;
esac
image_name=run-host-ram

usage() {
    cat <<'HELP'
Usage: scripts/run-80bf88.sh [--host-ram | --tape-ram] [--jit | --no-jit] [--skip-post | --cold-boot] [--check | --build-only] [BIOS BASIC DISK]

Boot an interactive 80BF88. Type at the DOS date prompt and A>.
Ctrl+] exits. An 80-column terminal with 26 rows fits the screen and status.

  --host-ram    Use a shared 1 MiB host memory array (default)
  --tape-ram    Use the Brainfuck tape for guest memory
  --jit         Compile hot Brainfuck regions (default on ARM64 and x86-64)
  --no-jit      Use the optimizing Brainfuck interpreter
  --skip-post   Resume at the BIOS bootstrap (default, runs POST on a cache miss)
  --cold-boot   Run from reset, including the full BIOS power-on self-test
  --check       Check the DOS boot, date entry and two successive DIR commands
  --build-only  Update the release tools and expanded CPU without booting

Defaults under build/80bf88/media (or $BF88_BUILD/media):
  5700051.bin   IBM 5150 U33 BIOS, April 24, 1981 (8 KiB)
  BASIC100.rom  Cassette BASIC C1.00 U29–U32 combined (32 KiB)
  PCDOS100.img  Raw PC DOS 1.00 floppy, mounted read-only (160 KiB)
HELP
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        -h|--help) usage; exit 0 ;;
        --skip-post) post=cached ;;
        --cold-boot) post=cold ;;
        --jit) jit=true ;;
        --no-jit) jit=false ;;
        --host-ram) image_name=run-host-ram ;;
        --tape-ram) image_name=run-io ;;
        --check|--build-only)
            [[ "$mode" == --interactive ]] || { usage >&2; exit 2; }
            mode=$1 ;;
        --) shift; break ;;
        -*) usage >&2; exit 2 ;;
        *) break ;;
    esac
    shift
done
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
build_tool() {
    local tool=$1 target=$2
    shift 2
    echo "[80BF88] Checking release build: ${tool##*/} (Cargo reuses unchanged artifacts)" >&2
    cargo build --locked --release --manifest-path "$tool/Cargo.toml" --target-dir "$target" "$@"
}
build_tool "$root/src/bf-macro-expander" "$out/cargo"
if [[ "$jit" == true ]]; then
    target="$out/cargo-jit"
    build_tool "$project" "$target" --features jit
else
    target="$out/cargo"
    build_tool "$project" "$target"
fi

python3 "$root/scripts/build-80bf88.py" "$out" "$image_name"
image="$out/$image_name.bf"
if [[ "$mode" == --build-only ]]; then exit 0; fi
if [[ "$mode" == --check ]]; then mode=--boot; fi
set -- "$image" "$@"
memory="tape RAM"
if [[ "$image_name" == run-host-ram ]]; then
    memory="host RAM"
    set -- --host-ram "$@"
fi
engine=interpreter
if [[ "$jit" == true ]]; then
    engine=JIT
    set -- --jit "$@"
fi
runner="$target/release/bf8088-check"
if [[ "$post" == cached ]]; then
    state=$(python3 "$root/scripts/cache-80bf88-post.py" "$out" "$runner" "$@")
    set -- --resume-post "$state" "$@"
    start="BIOS bootstrap"
else
    start="cold reset"
fi
echo "[80BF88] Starting at $start ($engine, $memory)..." >&2
exec "$runner" "$mode" "$@"

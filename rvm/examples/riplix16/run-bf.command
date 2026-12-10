#!/bin/sh
# Boot the same linked resident monitor on the hosted Brainfuck CPU.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH='' cd -- "$here/../../.." && pwd)
console=tty
case "${1:-}" in
    --text40) console=text40; shift ;;
    --tty) shift ;;
    --help|-h)
        echo "Usage: $0 [--tty|--text40] [rbf options...]"
        echo "With no rbf options, start the selected console with the BF JIT."
        exit 0 ;;
esac
if [ "$#" -eq 0 ]; then
    case "$console" in
        tty) set -- --jit --net off --tty-stdin ;;
        text40) set -- --jit --net off --terminal ;;
    esac
fi

asm="$root/src/ripple-asm"
asm_target=${CARGO_TARGET_DIR:-$asm/target}
rbf_target=${CARGO_TARGET_DIR:-$root/target}
cargo build --quiet --release --locked --manifest-path "$asm/Cargo.toml" --target-dir "$asm_target" --bin rasm --bin rlink
cargo build --quiet --release --locked --manifest-path "$root/Cargo.toml" --target-dir "$rbf_target" -p rbf

work=$(mktemp -d "${TMPDIR:-/tmp}/ripple-i-bf.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
cat "$here/monitor.asm" "$here/$console.asm" > "$work/monitor.asm"
"$asm_target/release/rasm" assemble "$work/monitor.asm" --bank-size 64000 --memory-offset 1032 -o "$work/monitor.pobj" >&2
"$asm_target/release/rlink" "$work/monitor.pobj" --bank-size 64000 -f binary -o "$work/monitor.bin" >&2
python3 "$here/export_bf.py" "$work/monitor.bin" "$asm_target/release/rlink" "$work/monitor.bf" >&2
"$rbf_target/release/rbf" "$work/monitor.bf" "$@"

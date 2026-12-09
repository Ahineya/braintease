#!/bin/sh
# Run from any directory or double-click on a Mac.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
root=${RIPPLE_ROOT:-$(CDPATH='' cd -- "$here/../../.." && pwd)}
rasm="$root/src/ripple-asm/target/release/rasm"
rlink="$root/src/ripple-asm/target/release/rlink"
rvm="$root/target/release/rvm"
for tool in "$rasm" "$rlink" "$rvm"; do
    if [ ! -x "$tool" ]; then
        echo "Missing $tool. Build rvm and src/ripple-asm in $root first." >&2
        exit 1
    fi
done
run_dir=$(mktemp -d "${TMPDIR:-/tmp}/riplix16.XXXXXX")
trap 'rm -rf -- "$run_dir"' EXIT
"$rasm" assemble "$here/monitor.asm" --bank-size 4096 --memory-offset 1032 -o "$run_dir/monitor.pobj"
"$rlink" "$run_dir/monitor.pobj" --bank-size 4096 -f binary -o "$run_dir/monitor.bin"
"$rvm" "$run_dir/monitor.bin" --memory 16384 --code-memory 8192 \
    --disk "$run_dir/scratch.disk" --net off --audio off

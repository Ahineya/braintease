#!/bin/sh
# Run from any directory or double-click on a Mac.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
mode=tty
window=no
for arg do
    case "$arg" in
        --tty) mode=tty ;;
        --text40) mode=text40 ;;
        --window) window=yes ;;
        *) echo "Usage: $0 [--tty|--text40] [--window]" >&2; exit 2 ;;
    esac
done
if [ "$window" = yes ]; then
    if [ ! -d /Applications/Ghostty.app ]; then
        echo "The Mac window option needs Ghostty in /Applications. Run without --window in your own terminal." >&2
        exit 1
    fi
    if [ "$mode" = text40 ]; then
        # One host cell per guest glyph. Widen the tall terminal cells for a
        # roughly 4:3 picture, with enough rows to keep the footer in view.
        set -- --window-width=42 --window-height=27 --adjust-cell-width=78%
    else
        set -- --window-width=76 --window-height=26 --foreground=b7eac6 --cursor-color=b7eac6
    fi
    exec open -na /Applications/Ghostty.app --args --title="Riplix16 / $mode" \
        --window-save-state=never --background=111713 --background-opacity=1 --font-size=16 "$@" -e "$here/run.command" "--$mode"
fi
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
bank_size=64000
run_dir=$(mktemp -d "${TMPDIR:-/tmp}/riplix16.XXXXXX")
trap 'rm -rf -- "$run_dir"' EXIT
cat "$here/monitor.asm" "$here/$mode.asm" > "$run_dir/source.asm"
"$rasm" assemble "$run_dir/source.asm" --bank-size "$bank_size" --memory-offset 1032 -o "$run_dir/monitor.pobj" > /dev/null
"$rlink" "$run_dir/monitor.pobj" --bank-size "$bank_size" -f binary -o "$run_dir/monitor.bin" > /dev/null
"$rvm" "$run_dir/monitor.bin" --memory "$((4 * bank_size))" --code-memory "$((2 * bank_size))" \
    --riplix16-panel --disk "$run_dir/scratch.disk" --net off --audio off

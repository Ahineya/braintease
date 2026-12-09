#!/bin/sh
# Run from any directory or double-click on a Mac.
set -eu
here=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
mode=tty
window=no
visual=no
audio=on
network=off
program=
disk=

usage() {
    echo "Usage: $0 [--tty|--text40] [--window] [--visual] [--mute] [--network] [--disk FILE] [--program RLINK_FILE]" >&2
    exit 2
}
# Ghostty can start in a different directory.
absolute_path() {
    case "$1" in
        /*) printf '%s\n' "$1" ;;
        *) printf '%s/%s\n' "$PWD" "$1" ;;
    esac
}
while [ "$#" -gt 0 ]; do
    case "$1" in
        --tty) mode=tty ;;
        --text40) mode=text40 ;;
        --window) window=yes ;;
        --visual) visual=yes ;;
        --mute) audio=off ;;
        --network) network=shared ;;
        --disk|--program)
            [ -n "${2:-}" ] || usage
            case "$1" in
                --disk) disk=$(absolute_path "$2") ;;
                --program) program=$(absolute_path "$2") ;;
            esac
            shift ;;
        *) usage ;;
    esac
    shift
done
if [ -n "$program" ]; then
    # The RLINK loader honors its header over the CLI bank size. Zero inherits it.
    header=$(od -An -tx1 -N7 < "$program" | tr -d ' \n')
    case "$header" in
        524c494e4b00fa|524c494e4b0000) ;;
        *) echo "Riplix16 needs an RLINK image with 64,000-address banks." >&2; exit 1 ;;
    esac
    if [ -n "$disk" ] && [ "$program" -ef "$disk" ]; then
        echo "Choose a disk file separate from the program image." >&2
        exit 1
    fi
fi
if [ "$window" = yes ]; then
    if [ ! -d /Applications/Ghostty.app ]; then
        echo "The Mac window option needs Ghostty in /Applications. Run without --window in your own terminal." >&2
        exit 1
    fi
    # One host cell per guest glyph. Widen TEXT40 cells for a roughly 4:3 picture.
    if [ "$mode" = text40 ]; then
        set -- --window-width=42 --window-height=27 --adjust-cell-width=78%
    else
        set -- --window-width=76 --window-height=26 --foreground=b7eac6 --cursor-color=b7eac6
    fi
    set -- "$@" -e "$here/run.command" "--$mode"
    [ "$visual" = no ] || set -- "$@" --visual
    [ "$audio" = on ] || set -- "$@" --mute
    [ "$network" = off ] || set -- "$@" --network
    [ -z "$disk" ] || set -- "$@" --disk "$disk"
    [ -z "$program" ] || set -- "$@" --program "$program"
    exec open -na /Applications/Ghostty.app --args --title="Riplix16 / $mode" \
        --window-save-state=never --background=111713 --background-opacity=1 --font-size=16 "$@"
fi
root=${RIPPLE_ROOT:-$(CDPATH='' cd -- "$here/../../.." && pwd)}
rasm="$root/src/ripple-asm/target/release/rasm"
rlink="$root/src/ripple-asm/target/release/rlink"
rvm="$root/target/release/rvm"
bank_size=64000
run_dir=$(mktemp -d "${TMPDIR:-/tmp}/riplix16.XXXXXX")
trap 'rm -rf -- "$run_dir"' EXIT
set -- --bank-size "$bank_size" --memory "$((4 * bank_size))" --code-memory "$((2 * bank_size))" \
    --disk "${disk:-$run_dir/scratch.disk}" --net "$network" --audio "$audio"
[ "$network" = off ] || set -- "$@" --net-eager
if [ "$visual" = yes ]; then
    set -- "$@" --visual --clock paced
fi
if [ -z "$program" ]; then
    for tool in "$rasm" "$rlink"; do
        if [ ! -x "$tool" ]; then
            echo "Missing $tool. Build the src/ripple-asm tools in $root first." >&2
            exit 1
        fi
    done
    cat "$here/monitor.asm" "$here/$mode.asm" > "$run_dir/source.asm"
    "$rasm" assemble "$run_dir/source.asm" --bank-size "$bank_size" --memory-offset 1032 -o "$run_dir/monitor.pobj" > /dev/null
    program="$run_dir/monitor.bin"
    "$rlink" "$run_dir/monitor.pobj" --bank-size "$bank_size" -f binary -o "$program" > /dev/null
    set -- "$@" --riplix16-panel
    [ "$visual" = no ] || set -- "$@" --guest-window-close
else
    set -- "$@" --hold-display
fi
if [ ! -x "$rvm" ]; then
    echo "Missing $rvm. Build the rvm binary in $root first." >&2
    exit 1
fi
"$rvm" "$program" "$@"

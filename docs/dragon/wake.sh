#!/usr/bin/env bash
# Wakes the dragon of August 21, 2025: builds the Ripple C toolchain of that day and runs a program that is too big for one bank.
#   docs/dragon/wake.sh              the Forth that met it first
#   docs/dragon/wake.sh text40_shmup any other example of that day
#   BANK=64000 docs/dragon/wake.sh   the dragon stays asleep and the program runs
set -euo pipefail

repo="$(cd "$(dirname "$0")/../.." && pwd)"
commit=ef896273   # "Thingies", 2025-08-21 15:27
bank="${BANK:-16384}"   # what rct and the runtime used by default that day
name="$(basename "${1:-forth-copy}" .c)"
lair="${LAIR:-$HOME/.cache/ripple-dragon}/$commit"   # outside the repository, or Cargo takes the old crates for today's; delete it whenever you like

bold() { printf '\n\033[1m%s\033[0m\n' "$*"; }
run() { printf '\033[36m$ %s\033[0m\n' "$*"; "$@"; }

if [ ! -f "$lair/.ready" ]; then
  bold "Laying out $commit"
  mkdir -p "$lair"
  git -C "$repo" archive "$commit" | tar x -C "$lair"
  touch "$lair/.ready"
fi
cd "$lair"
mkdir -p build home
[ -f "c-test/examples/$name.c" ] || { echo "There is no c-test/examples/$name.c in $commit. Try one of these:"; (cd c-test/examples && ls *.c | sed 's/\.c$//' | column); exit 1; }

bold "1. The tools: rcc, rcpp, rvm, then rasm and rlink"
run cargo build --release --quiet --target-dir "$lair/target"
(cd src/ripple-asm && run cargo build --release --quiet --target-dir "$lair/src/ripple-asm/target")

bold "2. The runtime library"
run make --no-print-directory -C runtime clean all crt0.pobj "BANK_SIZE=$bank"

bold "3. C to C without macros"
run target/release/rcpp "c-test/examples/$name.c" -o "build/$name.pp.c" -I runtime/include
bold "4. C to assembly"
run target/release/rcc compile "build/$name.pp.c" -o "build/$name.asm" --save-ir --ir-output "build/$name.ir" --no-preprocess
bold "5. Assembly to an object file"
run src/ripple-asm/target/release/rasm assemble "build/$name.asm" -o "build/$name.pobj" --bank-size "$bank" --max-immediate 65535
bold "6. Linking"
run src/ripple-asm/target/release/rlink runtime/crt0.pobj runtime/libruntime.par "build/$name.pobj" -f binary --bank-size "$bank" -o "build/$name.bin"

bold "7. Running it"
# The VM keeps its disk in the home directory, so give it another one.
printf '\033[36m$ %s\033[0m\n' "target/release/rvm build/$name.bin"
HOME="$lair/home" exec target/release/rvm "build/$name.bin"

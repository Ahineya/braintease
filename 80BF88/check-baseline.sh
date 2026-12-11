#!/usr/bin/env bash
# Replay the original Ripple revision and its verbatim 80BF88 copy.
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

ancestor=c2269480c421091f9d53e80deef5ade8b334727e:src/experiments/cpu.bfm
git show "$ancestor" > "$work/ancestor.bfm"
cmp "$work/ancestor.bfm" 8088.bfm
bfm expand "$work/ancestor.bfm" --strip-comments -o "$work/ancestor.bf"
bfm expand 8088.bfm --strip-comments -o "$work/copy.bf"
cmp "$work/ancestor.bf" "$work/copy.bf"

for image in ancestor copy; do
    bf --cell-size 16 --tape-size 65536 "$work/$image.bf" > "$work/$image.txt"
    cmp "$work/$image.txt" fixtures/fizzbuzz.txt
done
cat "$work/copy.txt"
echo 'PASS: identical BFM and expanded BF; both runs matched all 100 FizzBuzz entries.'

#!/usr/bin/env bash
# Builds every example the way an app is shipped, `trunk build --release`,
# and prints the size of its WebAssembly as a Markdown table: as built, and
# gzipped, which is roughly what a browser downloads.
#
#   scripts/wasm-sizes.sh [baseline.tsv]
#
# The sizes are also written to target/wasm-sizes/wasm-sizes.tsv (example,
# bytes, gzipped bytes). Given such a file from an earlier run, even that
# same file, the table gains a column with the change in gzipped size.
# Compare builds made in the same directory: where the code sits changes the
# output by a percent or two.
#
# Needs trunk. Measures the repository it is run from, so a copy of this
# script can measure another commit.
set -euo pipefail

root=$(git rev-parse --show-toplevel)
out="$root/target/wasm-sizes"
mkdir -p "$out"

# Read the baseline before this run replaces it.
baseline=""
if [ $# -gt 0 ]; then
    baseline=$(mktemp)
    trap 'rm -f "$baseline"' EXIT
    cp "$1" "$baseline"
fi
sizes="$out/wasm-sizes.tsv"
: > "$sizes"

for dir in "$root"/examples/*/; do
    name=$(basename "$dir")
    log="$out/$name.log"
    if ! (cd "$dir" && trunk build --release --dist "$out/$name") > "$log" 2>&1; then
        echo "trunk build failed for $name:" >&2
        cat "$log" >&2
        exit 1
    fi
    wasm=$(find "$out/$name" -maxdepth 1 -name '*_bg.wasm' | head -n 1)
    if [ -z "$wasm" ]; then
        echo "no .wasm file in the build of $name" >&2
        exit 1
    fi
    bytes=$(wc -c < "$wasm")
    gzipped=$(gzip -9 -n -c "$wasm" | wc -c)
    printf '%s\t%s\t%s\n' "$name" "$bytes" "$gzipped" >> "$sizes"
done

# The table, in KiB, with the change from the baseline if one was given.
awk -F '\t' -v baseline="$baseline" '
    function kib(bytes) { return sprintf("%.1f KiB", bytes / 1024) }
    BEGIN {
        has_baseline = 0
        if (baseline != "" && (getline line < baseline) > 0) {
            do {
                split(line, field, "\t")
                before[field[1]] = field[3]
            } while ((getline line < baseline) > 0)
            has_baseline = 1
        }
        if (has_baseline) {
            print "| Example | Wasm | Gzipped | Change, gzipped |"
            print "|---|---:|---:|---:|"
        } else {
            print "| Example | Wasm | Gzipped |"
            print "|---|---:|---:|"
        }
    }
    {
        row = "| " $1 " | " kib($2) " | " kib($3) " |"
        if (has_baseline) {
            if (!($1 in before)) {
                row = row " new |"
            } else if ($3 == before[$1]) {
                row = row " none |"
            } else {
                change = $3 - before[$1]
                percent = before[$1] > 0 ? 100 * change / before[$1] : 0
                row = row sprintf(" %+.1f KiB (%+.1f%%) |", change / 1024, percent)
            }
        }
        print row
    }
' "$sizes"

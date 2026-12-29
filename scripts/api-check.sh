#!/usr/bin/env bash
# Checks that nothing public has gone or become stricter since the last
# release, with cargo-semver-checks.
#
#   scripts/api-check.sh
#
# Compares the working tree with the newest `v*` tag or, until there is one,
# with the commit where the API was frozen for 0.1.0. `tests/api.rs` is the
# other half: it finds the parameters and results that changed type, which
# this tool does not look at.
#
# A breaking change on purpose needs the next breaking version in Cargo.toml.
# With it there is nothing to compare with, and the script says so.
#
# Needs cargo-semver-checks (`cargo install cargo-semver-checks --locked`)
# and the repository's history.
set -euo pipefail

# The last commit that broke the API before 0.1.0.
frozen=13579c2

cd "$(git rev-parse --show-toplevel)"
base=$(git describe --tags --abbrev=0 --match 'v[0-9]*' 2>/dev/null || echo "$frozen")

# The part of the version that a breaking change raises: 0.1 of 0.1.3, 1 of
# 1.4.2. Reads a Cargo.toml; the package's version is the first in it.
breaking_part() {
    awk -F'"' '/^version = / && !seen++ { split($2, v, "."); print v[1] == "0" ? "0." v[2] : v[1] }'
}
before=$(git show "$base:Cargo.toml" | breaking_part)
now=$(breaking_part < Cargo.toml)
if [ "$before" != "$now" ]; then
    echo "Version $now may break what $before ($base) promised: nothing to check."
    exit 0
fi

echo "Comparing the public API with $base"
cargo semver-checks -p dappr --all-features --baseline-rev "$base" --release-type minor

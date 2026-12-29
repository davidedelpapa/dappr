#!/usr/bin/env bash
# Makes an app from template/ the way a user does, and checks that it is
# formatted, has no warnings and builds with Trunk. The Dappr it gets is the
# published one, as theirs is: the template is read from `main`, so it must
# not count on anything unreleased.
#
#   scripts/template-check.sh [folder]
#
# With a folder, the app is made there and kept, to look at in a browser.
#
# Needs cargo-generate, Trunk and the wasm32-unknown-unknown target.
set -euo pipefail

root=$(git rev-parse --show-toplevel)
if [ $# -gt 0 ]; then
    mkdir -p "$1"
    out=$(cd "$1" && pwd)
else
    # Outside the repository, as a user's app is: inside it, Cargo would take
    # the app for a member of this workspace.
    out=$(mktemp -d)
    trap 'rm -rf "$out"' EXIT
fi

cargo generate --path "$root/template" --name my-app --destination "$out" --vcs none --silent
cd "$out/my-app"

# A placeholder that was not filled in, or a workflow that lost its own.
if grep -rn '{{' --include='*.rs' --include='*.toml' --include='*.html' --include='*.md' .; then
    echo "template/ has placeholders that cargo-generate left as they are" >&2
    exit 1
fi
cmp "$root/template/.github/workflows/deploy.yml" .github/workflows/deploy.yml

cargo fmt -- --check
cargo clippy --target wasm32-unknown-unknown -- -D warnings
trunk build --release --public-url ./
echo "The app from template/ builds."

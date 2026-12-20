#!/usr/bin/env bash
# Gets everything the benchmark needs into target/bench, at the versions
# pinned here and in requirements.txt:
#
#   target/bench/venv   Streamlit, Dash, Shiny and their libraries
#   target/bench/www    what the static server serves: the Dappr app built
#                       for release, the stlite page with stlite and
#                       Pyodide, and the data in www/data
#
# Needs Python 3, Node, Trunk and curl. Run again after changing a version:
# what is already there at the right version is kept.
set -euo pipefail

# stlite runs the Streamlit app in the browser, on Pyodide. Each stlite
# release is built for one Pyodide release: keep the two in step (stlite's
# own default URL names it; see README.md).
STLITE_VERSION=1.14.0
PYODIDE_VERSION=314.0.3
# Streamlit needs these two, which Pyodide does not ship: stlite would fetch
# them from PyPI as the page loads. They are served with the page instead,
# so that only the frameworks are measured. Their names are also in
# apps/stlite/index.html.
STLITE_WHEELS="itsdangerous==2.2.0 python-multipart==0.0.37"

root=$(git rev-parse --show-toplevel)
bench="$root/bench"
out="$root/target/bench"
www="$out/www"
mkdir -p "$out" "$www"

echo "== Python frameworks"
if [ ! -x "$out/venv/bin/python" ]; then
    python3 -m venv "$out/venv"
fi
"$out/venv/bin/pip" install --quiet --disable-pip-version-check -r "$bench/requirements.txt"

echo "== stlite $STLITE_VERSION"
stlite="$out/stlite-$STLITE_VERSION"
if [ ! -d "$stlite" ]; then
    mkdir -p "$stlite"
    (cd "$stlite" && npm pack --silent "@stlite/browser@$STLITE_VERSION" > /dev/null \
        && tar -xzf ./*.tgz --strip-components=1 && rm ./*.tgz)
fi

echo "== Pyodide $PYODIDE_VERSION"
pyodide="$out/pyodide-$PYODIDE_VERSION"
if [ ! -d "$pyodide" ]; then
    tarball="$out/pyodide-$PYODIDE_VERSION.tar.bz2"
    if [ ! -f "$tarball" ]; then
        curl -fL --retry 3 -o "$tarball.part" \
            "https://github.com/pyodide/pyodide/releases/download/$PYODIDE_VERSION/pyodide-$PYODIDE_VERSION.tar.bz2"
        mv "$tarball.part" "$tarball"
    fi
    mkdir -p "$pyodide"
    tar -xjf "$tarball" -C "$pyodide" --strip-components=1
fi

echo "== Wheels for stlite"
# shellcheck disable=SC2086
"$out/venv/bin/pip" download --quiet --disable-pip-version-check --no-deps \
    --only-binary=:all: -d "$out/wheels" $STLITE_WHEELS

echo "== Data"
python3 "$bench/make_data.py" "$www/data"

echo "== The Dappr app, built for release"
(cd "$bench/apps/dappr" && trunk build --release --public-url /dappr/ --dist "$www/dappr") > "$out/trunk.log" 2>&1 \
    || { cat "$out/trunk.log"; exit 1; }

echo "== The stlite page"
mkdir -p "$www/stlite"
cp "$bench/apps/stlite/index.html" "$www/stlite/index.html"
cp "$bench/apps/streamlit/app.py" "$www/stlite/app.py"
ln -sfn "$stlite/build" "$www/stlite/stlite"
ln -sfn "$pyodide" "$www/pyodide"
ln -sfn "$out/wheels" "$www/stlite/wheels"

# The apps read data/crates-ROWS.csv next to their page.
ln -sfn ../data "$www/dappr/data"
ln -sfn ../data "$www/stlite/data"

echo "Ready: node bench/measure.js"

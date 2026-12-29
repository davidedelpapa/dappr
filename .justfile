default: build

build:
    wasm-pack build --target web
    cargo doc --no-deps --open

test:
    cargo test --workspace --features all
    wasm-pack test --headless --firefox --features all
    #wasm-pack test --headless --chrome --features all

# The size of each example's wasm, built as it ships. Give it the
# target/wasm-sizes/wasm-sizes.tsv of an earlier run to see the change.
sizes *baseline:
    scripts/wasm-sizes.sh {{baseline}}

# Dappr and four Python data-app frameworks, measured with the same app
# (see bench/README.md). Downloads about 600 MB into target/bench the first
# time, then takes about ten minutes.
bench *options:
    bench/setup.sh
    node bench/measure.js {{options}}

clean:
    cargo clean

# The book, opened in the browser and rebuilt as you edit it. Needs mdBook
# (`cargo install mdbook`).
book:
    mdbook serve book --open

# The site, dappr.dev: built into site/dist and served at
# http://localhost:8000 (see CONTRIBUTING.md). Needs Trunk and mdBook.
site:
    python3 site/build.py
    python3 -m http.server -d site/dist

# Nothing public has gone or become stricter since the last release (see
# CONTRIBUTING.md). Needs cargo-semver-checks
# (`cargo install cargo-semver-checks --locked`).
api-check:
    scripts/api-check.sh

# An app made from template/ the way a user makes one builds, with no
# warnings and the published Dappr. Needs Trunk and cargo-generate
# (`cargo install cargo-generate`).
template-check *folder:
    scripts/template-check.sh {{folder}}

# Everything a release needs, without publishing (see CONTRIBUTING.md): both
# crates packaged as crates.io will see them, each built from its package,
# and the documentation built as docs.rs builds it. Needs a nightly
# toolchain for the last step. Refuses uncommitted changes.
release-check:
    cargo package -p dappr-macros -p dappr
    RUSTDOCFLAGS="--cfg docsrs -D warnings" cargo +nightly doc --no-deps -p dappr -p dappr-macros --all-features

[working-directory: 'examples/hello_dappr']
@example-hello:
    trunk serve --release

[working-directory: 'examples/html']
@example-html:
    trunk serve --release

[working-directory: 'examples/button']
@example-button:
    trunk serve --release

[working-directory: 'examples/text']
@example-text:
    trunk serve --release

[working-directory: 'examples/lifecycle']
@example-lifecycle:
    trunk serve --release

[working-directory: 'examples/events']
@example-events:
    trunk serve --release

[working-directory: 'examples/layout']
@example-layout:
    trunk serve --release

[working-directory: 'examples/inputs']
@example-inputs:
    trunk serve --release

[working-directory: 'examples/data']
@example-data:
    trunk serve --release

[working-directory: 'examples/loading']
@example-loading:
    trunk serve --release

[working-directory: 'examples/charts']
@example-charts:
    trunk serve --release

[working-directory: 'examples/chart_crates']
@example-chart-crates:
    trunk serve --release

[working-directory: 'examples/prose']
@example-prose:
    trunk serve --release

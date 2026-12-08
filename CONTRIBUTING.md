# Contributing to Dappr

How to build, test and measure Dappr, how a change gets in, and how a release
is made.

## Tools

- The `wasm32-unknown-unknown` Rust target:
  `rustup target add wasm32-unknown-unknown`.
- [wasm-pack](https://rustwasm.github.io/wasm-pack/), to build the library
  and run the browser tests.
- [Trunk](https://trunkrs.dev/), to run the examples.
- [just](https://just.systems/), for the recipes in `.justfile`.
- [mdBook](https://rust-lang.github.io/mdBook/) (`cargo install mdbook`), to
  read the book locally.

## Build

`build` is the default recipe:

```bash
just
```

## Run the examples

Each example has a README with screenshots: see
[`examples/`](examples/README.md). Each has a recipe starting with
`example-`, which runs it with Trunk:

```bash
just --list
just example-hello
```

## Read the book

The book lives in [`book/`](book/src/introduction.md). To read it in the
browser, with search and a dark theme, rebuilt as you edit it:

```bash
just book
```

Every code example in it is compiled, and run where it can be, by
`cargo test`, and its links are checked.

## Test

```bash
just test
```

This runs the native tests (the book's code examples and links among them)
and then the browser tests in headless Firefox. The browser tests need
Firefox, and `geckodriver` to drive it: `wasm-pack` uses the `geckodriver` on
your `PATH`, or downloads one on the first run. Firefox runs headless on its
own, so no virtual display is needed.

On Ubuntu, where Firefox usually comes as a snap, a downloaded `geckodriver`
often cannot start it. Use the `geckodriver` that comes with the snap, passing
its path to `wasm-pack test` with `--geckodriver <path>`, or install Firefox
from Mozilla's `.deb` package instead.

To use Chrome instead (`chromedriver` is found or downloaded the same way):

```bash
wasm-pack test --headless --chrome --features all
```

CI runs the browser tests in both headless Chrome and headless Firefox.

## Size

```bash
just sizes
```

This builds every example the way an app ships (`trunk build --release`) and
prints the size of its WebAssembly, as built and gzipped. CI does the same on
every pull request and puts the table, with the change from the base branch,
in the run's summary.

## Minimum Rust version

Dappr builds with Rust 1.85 or newer: `rust-version` in `Cargo.toml`. CI
checks it with the dependencies an app on that Rust would get (Cargo picks
the newest versions that still support it). Raising it is a change for the
CHANGELOG.

## Pull requests

One concern per pull request. The
[template](.github/pull_request_template.md) lists what a change may reach
besides the code: the CHANGELOG, the docs, the book, the examples and their
screenshots. Every pull request adds tests for what it changes, keeps every
example building, and gets in once CI passes.

## Releasing

Dappr is two crates: `dappr-macros`, then `dappr`, which depends on it. Both
carry the same version.

1. Check that everything a release needs is in order, without publishing:

   ```bash
   just release-check
   ```

   It packages both crates as crates.io will see them, builds each from its
   package (`dappr` against the packaged `dappr-macros`), and builds the
   documentation the way docs.rs does (which needs a nightly toolchain:
   `rustup toolchain install nightly --profile minimal`). It refuses
   uncommitted changes. CI runs the same checks on every pull request.
2. In a pull request: the new version in both crates' `Cargo.toml` and in
   the workspace's `dappr-macros` dependency, and the CHANGELOG's
   *Unreleased* section turned into the version's, with its date.
3. Once that is merged, from an up-to-date `main`:

   ```bash
   cargo publish -p dappr-macros -p dappr
   ```

   Cargo (1.90 or later) publishes them in order, and waits for
   `dappr-macros` to be available before publishing `dappr`.

4. Tag the merge commit `v<version>` and push the tag.

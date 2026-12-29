# Contributing to Dappr

How to build, test and measure Dappr, how a change gets in, how a release is
made, and how the site is built and deployed.

## Questions, bugs and ideas

- **A question:** ask in
  [Discussions](https://github.com/davidedelpapa/dappr/discussions).
- **A bug or an idea:** open an
  [issue](https://github.com/davidedelpapa/dappr/issues/new/choose).
- **A security problem:** report it privately, as [`SECURITY.md`](SECURITY.md)
  says.

You get a first answer within two working days, even if it is only to say when a
real one will come. Before writing a large change, open an issue about it: it
saves you work if it does not fit.

Issues labelled
[good first issue](https://github.com/davidedelpapa/dappr/labels/good%20first%20issue)
are small, and say where to start. The
[code of conduct](CODE_OF_CONDUCT.md) applies everywhere.

## Tools

- The `wasm32-unknown-unknown` Rust target:
  `rustup target add wasm32-unknown-unknown`.
- [wasm-pack](https://rustwasm.github.io/wasm-pack/), to build the library
  and run the browser tests.
- [Trunk](https://trunkrs.dev/), to run the examples.
- [just](https://just.systems/), for the recipes in `.justfile`.
- [mdBook](https://rust-lang.github.io/mdBook/) (`cargo install mdbook`), to
  read the book locally.
- [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)
  (`cargo install cargo-semver-checks --locked`), to compare the public API
  with the last release.
- Python 3, to build the site.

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

## The starter template

`template/` is what `cargo generate davidedelpapa/dappr template` turns into an
app. It is read from `main`, so a change there reaches users as soon as it is
merged, and it must work with the published Dappr. To make an app from your copy
and build it (CI does the same):

```bash
just template-check
```

With a folder, as in `just template-check /tmp/try`, the app stays there.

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

## Benchmarks

```bash
just bench
```

This measures the same app in Dappr and in four Python data-app frameworks
(stlite, Streamlit, Shiny, Dash): time to first use, reaction to a new
filter, and memory. It needs Python 3, Node and Playwright, downloads the
frameworks into `target/bench` the first time, and runs on Linux. The
versions are pinned; `bench/README.md` says how each number is measured and
how to update them. The run the book quotes is kept in `bench/results/`.

## The public API

The API is frozen for 0.1.0: an app that builds with it builds with every
0.1.x. New things may come; nothing public goes, changes its name or type, or
asks for more than it did. The book's [What stays the
same](book/src/versions.md) says what is covered.

Two checks hold it, because each finds what the other misses:

- `tests/api.rs`, one of the native tests, uses every public function once
  with its exact types. When you add a public function, add its line. A line
  that no longer compiles is a breaking change.
- `just api-check` compares with the last release using
  [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks),
  and finds what is gone, renamed or stricter. CI runs it on every pull
  request.

To replace something in 0.1.x, add the new one beside it, and mark the old one
`#[deprecated]` with what to write instead. What has to break waits for 0.2.0:
raise the version in the same pull request, and `just api-check` lets it
through. `backburner.md` is the place to note it until then.

Two dependencies show in the API, so their breaking versions are Dappr's too:
`web-sys` (`element()`, `Event::raw`, the canvas) and `ndarray`
(`from_ndarray`).

## Minimum Rust version

Dappr builds with Rust 1.85 or newer: `rust-version` in `Cargo.toml`. CI
checks it with the dependencies an app on that Rust would get (Cargo picks
the newest versions that still support it). Raising it is a change for the
CHANGELOG.

## The site

[dappr.dev](https://dappr.dev) is built from [`site/`](site/): the front
page (`index.html` and `site.css`, over the same Pico and `dappr.css` every
app gets), the small app it runs (`site/demo`, a workspace crate), every
example, and the book. To build it into `site/dist` and serve it at
<http://localhost:8000>:

```bash
just site
```

`python3 site/build.py --page` builds only the front page and its app,
which is quicker while working on the page. The code shown next to the
running app is `site/demo/src/lib.rs` itself, written into the page by the
build, so the two can't drift apart. The gallery comes from the list in
`examples/README.md`, and each example page gets a bar leading back to the
site and to its source.

Cloudflare serves it, as a Worker with static files only, set up in
[`site/wrangler.toml`](site/wrangler.toml). The *Site* workflow
([`.github/workflows/site.yml`](.github/workflows/site.yml)):

- builds it on a pull request that changes `site/`, `examples/`, `book/` or
  the stylesheets, and deploys nothing;
- builds and deploys it when a `v*` tag is pushed;
- builds and deploys the chosen branch when run by hand: Actions, *Site*,
  *Run workflow*. This also goes live on dappr.dev, so it is the way to
  update the site between releases, from `main`. (To look at a build first,
  use `just site`.)

It deploys with two repository secrets: `CLOUDFLARE_TOKEN`, an API token
made from the *Edit Cloudflare Workers* template and scoped to the account,
and `CLOUDFLARE_ID`, the account ID.

### Setting up Cloudflare, once

1. In Workers & Pages, choose a workers.dev subdomain if the account has
   none. The first deploy creates the `dappr` Worker, served at
   `dappr.<subdomain>.workers.dev`; `site/_headers` keeps that address out
   of search engines.
2. dappr.dev itself is the `[[routes]]` entry in `site/wrangler.toml`. Add
   the dappr.dev zone to the token's zone resources: the next deploy
   attaches the domain, and Cloudflare creates its DNS record and
   certificate. (There must be no CNAME record for `dappr.dev` already.)
3. www.dappr.dev to dappr.dev, in the dappr.dev zone:
   - a DNS record `A`, name `www`, content `192.0.2.0`, proxied: it only
     gives the redirect something to answer;
   - a redirect rule (Rules, Redirect Rules): request URL `http*://www.*`
     (wildcard pattern), target URL `https://${2}`, status 301, query string
     preserved.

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
   *Unreleased* section turned into the version's, with its date. After a
   breaking version (0.2.0) is published, raise the one in
   `template/Cargo.toml` too.
3. Once that is merged, from an up-to-date `main`:

   ```bash
   cargo publish -p dappr-macros -p dappr
   ```

   Cargo (1.90 or later) publishes them in order, and waits for
   `dappr-macros` to be available before publishing `dappr`.

4. Tag the merge commit `v<version>` and push the tag. That also deploys
   the site (see [The site](#the-site)), and from then on
   `just api-check` compares with that release.

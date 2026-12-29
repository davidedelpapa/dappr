# {{project-name | title_case}}

A data app made with [Dappr](https://dappr.dev): Rust, compiled to WebAssembly,
running in the browser.

## Run it

Once, install the WebAssembly target and [Trunk](https://trunkrs.dev/):

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install trunk
```

Then, in this folder:

```bash
trunk serve --open
```

The page reloads as you save. The app is `src/lib.rs`, and its data is
`visits.csv`. [The Dappr book](https://dappr.dev/book/) has an example for every
input, chart and table.

## Put it online

`.github/workflows/deploy.yml` builds the app and publishes it on GitHub Pages,
at every push to `main`:

1. Make a repository on GitHub, and push this folder to its `main` branch.
2. In the repository's *Settings*, *Pages*, choose **GitHub Actions** as the
   source.
3. In its *Actions* tab, run **Deploy** (*Run workflow*), or push again.

The app is then at `https://YOUR-NAME.github.io/YOUR-REPOSITORY/`.

There is no server. To put the app somewhere else, copy what this writes to
`dist/`:

```bash
trunk build --release --public-url ./
```

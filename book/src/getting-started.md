# Installation and your first app

## What you need

A Dappr app is a Rust library compiled to WebAssembly and served as a web
page. You need two things besides Rust itself:

```bash
# The WebAssembly target for the Rust compiler
rustup target add wasm32-unknown-unknown

# Trunk builds the app and serves it while you work on it
cargo install trunk
```

That is all. There is no Node.js, no bundler and no JavaScript to write.

## From the template

The quickest start is the
[starter template](https://github.com/davidedelpapa/dappr/tree/main/template): a
small app over a CSV file, to swap for your own data, with a workflow that puts
it online on GitHub Pages.
[cargo-generate](https://cargo-generate.github.io/cargo-generate/) makes an app
from it. It needs a recent Rust, so update first:

```bash
rustup update stable
cargo install cargo-generate
cargo generate davidedelpapa/dappr template --name my-dapp
cd my-dapp
trunk serve --open
```

Its `README.md` says how to put it online. The rest of this chapter makes an app
by hand, one file at a time.

## A new app

Create a library crate:

```bash
cargo new --lib my_dapp
cd my_dapp
```

### `Cargo.toml`

The crate must build as a `cdylib` (for the browser):

```toml
[package]
name = "my_dapp"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
dappr = "0.1"
```

Dappr is the only dependency; `cargo add dappr` adds it for you.

### `index.html`

Next to `Cargo.toml`, a page for Trunk to fill in:

```html
<!doctype html>
<html lang="en">
    <head>
        <meta charset="UTF-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1.0" />
        <title>My Dapp</title>
        <link data-trunk rel="rust" />
    </head>
    <body>
        <main id="dapp" class="container"></main>
    </body>
</html>
```

There is no stylesheet to link: Dappr adds its own when the app starts. The
`<main id="dapp">` is where the app goes; if you leave it out, Dappr creates
one.

### `src/lib.rs`

```rust
use dappr::prelude::*;

#[dappr::main]
fn app(dapp: &Dapp) {
    title!("My first Dapp");
    subtitle!("Data apps in Rust, made easy.");

    let name = dapp.text_input("Your name");
    text!("Hello, {}!", name.value());
}
# fn main() {}
```

`#[dappr::main]` makes the function the app: the browser runs it when the
page loads, and hands it the page, `dapp`. Name it as you like. It can also
return a `Result`, so that `?` works in it and an error shows on the page:
see [Notices and errors](notices.md#errors-from-the-app-function).

### Run it

```bash
trunk serve --open
```

Trunk builds the app, opens it in the browser, and rebuilds and reloads it
every time you save a file.

For a smaller, faster build to put online:

```bash
trunk build --release
```

The `dist/` folder then holds everything: copy it to any static web host.

## The examples in the repository

The Dappr repository has an `examples/` folder with one small app per topic.
With [just](https://just.systems) installed, run any of them from the
repository root:

```bash
just --list              # every recipe
just example-inputs      # one example
```

| Example | Shows |
|---|---|
| `hello` | the smallest app |
| `layout` | sidebar, columns, cards, expanders |
| `inputs` | every typed input, computing a total |
| `data` | a CSV explorer with filters and a table |
| `loading` | fetching a file, uploading one |
| `charts` | every kind of chart, and headline figures |
| `chart-crates` | charts from `poloto` and `plotters` |
| `prose` | Markdown and LaTeX |
| `lifecycle` | adding and removing components while the app runs |

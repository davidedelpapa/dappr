# Hello Dappr

The smallest Dappr app: a title, a text box, and a greeting that follows what you type.

**[Try it live](https://dappr.dev/examples/hello_dappr/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Hello Dappr: a text box holding &quot;Ada&quot; and the line &quot;Hello, Ada!&quot; below it" src="screenshot-light.png">
</picture>

## What it shows

- `#[dappr::main]` makes `app` the app: the browser runs it when the page loads, and hands it the page, `dapp`. `text!` writes to the page without naming it.
- An input hands you a Signal: the greeting below it updates on every keystroke, with no event handling to write.
- That is the whole app: no HTML, no JavaScript, no build script, and `dappr` is its only dependency.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
use dappr::prelude::*;

#[dappr::main]
fn app(dapp: &Dapp) {
    title!("Hello Dappr!");
    subtitle!("Data apps in Rust made easy.");
    let input = dapp.text_input("What's your name?");
    text!("Hello, {}!", input.value());
}
```

## Run it

From the repository root:

```bash
just example-hello
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Inputs: a pizza order](../inputs/) · [Layout](../layout/) · [All examples](../)

# Hello Dappr

The smallest Dappr app: a title, a text box, and a greeting that follows what you type.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Hello Dappr: a text box holding &quot;Ada&quot; and the line &quot;Hello, Ada!&quot; below it" src="screenshot-light.png">
</picture>

## What it shows

- `dapp!` opens the page, and `text!` writes to it.
- An input hands you a Signal: the greeting below it updates on every keystroke, with no event handling to write.
- That is the whole app: no HTML, no JavaScript, no build script.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
dapp!(dapp, {
    text!("Hello Dappr!", _title);
    text!("Data apps in Rust made easy.", _subtitle);
    let input = dapp.input("What's your name?");
    text!("Hello, {}!", input.text());
});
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

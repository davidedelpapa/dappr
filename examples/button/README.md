# Buttons

A button, a click handler, and text that reacts to the click.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Dappr buttons: a &quot;Press me!&quot; button and two lines saying it was pressed" src="screenshot-light.png">
</picture>

## What it shows

- `button.pressed(..)` runs your code on each click.
- A component can be added from inside a handler: each click writes a new line.
- The button's own Signal fires on every click, so text can follow it.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
let button = dapp.button("Press me!");
button.pressed(move || {
    text!("Button pressed"); // a new line on every press
});
text!(button.get_signal().map(|pressed| {
    if *pressed {
        "Button has been pressed"
    } else {
        "Button not pressed yet"
    }
}));
```

## Run it

From the repository root:

```bash
just example-button
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Component lifecycle](../lifecycle/) · [Inputs: a pizza order](../inputs/) · [All examples](../)

# Buttons

A button, the count of its presses, and a callback that adds to the page.

**[Try it live](https://dappr.dev/examples/button/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Dappr buttons: a &quot;Press me!&quot; button, the line &quot;Pressed 2 times&quot;, and the lines &quot;Press number 1&quot; and &quot;Press number 2&quot;" src="screenshot-light.png">
</picture>

## What it shows

- `button.clicks()` counts the presses: a `Signal<u32>`, from 0. Text follows it, through `map`.
- `button.pressed(..)` runs your code on each click, after the count has gone up.
- A component can be added from inside a callback: each click writes a new line.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
let button = dapp.button("Press me!");

// How many times it has been pressed: a Signal to follow.
text!(button.clicks().map(|count| match count {
    0 => "Not pressed yet".to_string(),
    1 => "Pressed once".to_string(),
    n => format!("Pressed {n} times"),
}));

// A callback runs on every press, after the count has gone up, and can
// add to the page: a new line each time.
let clicks = button.clicks();
button.pressed(move || {
    let n = clicks.get();
    text!("Press number {n}");
});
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

Next: [Events: pins on a map](../events/) · [Component lifecycle](../lifecycle/) · [All examples](../)

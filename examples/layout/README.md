# Layout

Sidebar, columns, cards and expanders, nested as deep as you like.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Layout example: a sidebar holding &quot;Ada&quot; and &quot;Rome&quot;, two cards greeting Ada in Rome, a wide column with three nested cards, and a narrow one with a click counter" src="screenshot-light.png">
</picture>

## What it shows

- `dapp.sidebar()` holds the controls; the page reacts to them.
- `dapp.columns()` takes its column count from the pattern you bind it to: `let [left, right] = dapp.columns();`.
- Weighted columns, cards with titles, and an expander.
- Two ways to fill a container: call its methods, or open a `with` block in which `text!` writes into it.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
let sidebar = dapp.sidebar();
sidebar.h4_static("Settings");
let name = sidebar.input("Your name");
let city = sidebar.input("Your city");

// Two equal columns. The count comes from the pattern on the left.
let [left, right] = dapp.columns();

// Style 1: methods on the container.
let greeting = left.card_titled("Greeting");
greeting.text(
    "Hello, {}!",
    name.text(),
    Some("Type your name in the sidebar."),
);

// Style 2: a `with` block, so `text!` lands in the container.
right.card_titled("Location").with(|_| {
    text!(
        "You are in {}.",
        city.text(),
        "Type your city in the sidebar."
    );
});

// Weighted columns: the first is three times as wide as the second.
let [wide, narrow] = dapp.columns_weighted([3, 1]);
```

## Run it

From the repository root:

```bash
just example-layout
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Data: an orders explorer](../data/) · [Component lifecycle](../lifecycle/) · [All examples](../)

# Layout

Sidebar, columns, cards and expanders, nested as deep as you like.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Layout example: a nav bar with the links Cards, Columns and More, a sidebar holding &quot;Ada&quot; and &quot;Rome&quot;, two cards greeting Ada in Rome, a wide column with three nested cards, and a narrow one with a click counter" src="screenshot-light.png">
</picture>

## What it shows

- `dapp.sidebar()` holds the controls; the page reacts to them.
- `dapp.columns()` takes its column count from the pattern you bind it to: `let [left, right] = dapp.columns();`.
- Weighted columns, cards with titles, and an expander.
- Two ways to fill a container: call its methods, or open a `with` block in which `text!` writes into it.
- A menu in the nav bar: links and a dropdown that jump to parts of the page by their `id`. On a phone it folds behind a ☰ button.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
let sidebar = dapp.sidebar();
sidebar.subheader("Settings");
let name = sidebar.text_input("Your name");
let city = sidebar.text_input("Your city");

// The nav bar's menu: links, and a dropdown of more. A link to `#id`
// jumps to the part of the page with that id; on a phone the menu folds
// behind a ☰ button.
dapp.nav().link("Cards", "#cards").link("Columns", "#columns");
dapp.nav()
    .dropdown("More")
    .link("Help", "#help")
    .link("Layout in the book", BOOK);

// Two equal columns. The count comes from the pattern on the left.
let [left, right] = dapp.columns();

// Style 1: methods on the container.
let greeting = left.card_titled("Greeting");
greeting.text(live!("Hello, {}!", name.value()));

// Style 2: a `with` block, so `text!` lands in the container.
right.card_titled("Location").with(|_| {
    text!("You are in {}.", city.value());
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

# Text

Every kind of text, each with a method and a macro, fixed or following an input.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Dappr text examples: a title and muted subtitle, headings, a paragraph and a caption, and a text box holding &quot;Ada&quot; with lines that follow it" src="screenshot-light.png">
</picture>

## What it shows

- One method per kind of text: `title`, `subtitle`, `header`, `subheader`, `text` and `caption`. Each takes fixed text, or a Signal to follow.
- A macro of the same name writes to the page, or to the container being filled, and reads its text as `println!` does: each `{}` is filled in with the next Signal.
- Text that follows a Signal shows its current value at once, then changes with it as you type.
- Format specs (`{:.0}`) and named variables (`{badge}`) work as in `format!`.
- `live!` writes a `Signal<String>` from a template, for the methods.
- `markdown!` and `dapp.html(..)` for richer text.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
title!("Dappr text examples");
subtitle!("Every kind of text, fixed or following what you type");

header!("Text that follows an input");
let name = dapp.text_input("Your name").with_value("Ada".to_string());
let letters = name.value().map(|name| name.chars().count());

// Each {} is filled in with the next Signal: at once, and again on
// every change.
text!("Hello, {}! That is {} letters.", name.value(), letters);

// Format specs work too, and {badge} fills in a plain variable.
let badge = 12;
let share = letters.map(move |count| *count as f64 * 100.0 / badge as f64);
text!("They fill {:.0}% of a {badge}-letter badge.", share);

// The methods take a Signal of text; live! writes one from a template.
let capitals = name.value().map(|name| name.to_uppercase());
dapp.caption(live!("In capitals: {}", capitals));
```

## Run it

From the repository root:

```bash
just example-text
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Markdown and LaTeX](../prose/) · [Raw and sanitized HTML](../html/) · [All examples](../)

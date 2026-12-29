# Text

Every kind of text, each with a method and a macro, fixed or following an input, and the four notices.

**[Try it live](https://dappr.dev/examples/text/)**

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
- Notices: `error`, `warning`, `info` and `success`, below.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
title!("Dappr text examples");
subtitle!("Every kind of text, fixed or following what you type");

header!("Text that follows an input");
let name = dapp.text_input("Your name").with_value("Ada");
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

## Notices

At the bottom of the page: a coloured box with an icon for each kind, and a
warning that follows the name, shown only while it is too long for the badge.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="notices-dark.png">
  <img alt="Notices: a red error, an amber warning, a blue info notice and a green success notice, each with its own icon, then a second warning saying the name typed in is too long for the badge" src="notices-light.png">
</picture>

```rust
header!("Notices");
// An app whose #[dappr::main] function returns `Err` shows the error in
// an error notice too.
dapp.error("An error notice: something failed, such as data that would not load.");
dapp.warning("A warning notice: the result may not be what you expect.");
dapp.info("An info notice: a note on how to read the page.");
dapp.success("A success notice: an action worked.");

// A notice follows a Signal too, and `visible` shows it only while a
// condition holds: type a name longer than the badge.
let too_long = letters.map(move |count| *count > badge);
dapp.warning(live!("\"{}\" is too long for the badge.", name.value()))
    .visible(too_long);
```

Notices are methods only: `error!` and `info!` are the logging crates'
macros.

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

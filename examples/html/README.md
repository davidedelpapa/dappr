# Raw and sanitized HTML

HTML of your own, shown as it is, and HTML from elsewhere, sanitized first.

**[Try it live](https://dappr.dev/examples/html/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Raw HTML example: injected headings and paragraphs, two sanitized lines, and typed HTML shown with its tags removed" src="screenshot-light.png">
</picture>

## What it shows

- `dapp.html` shows HTML you wrote, as it is.
- `dapp.sanitized_html` cleans HTML at a chosen level: `Basic` keeps formatting, `Restricted` drops links and blocks but keeps inline markup.
- Both take fixed HTML or a Signal to follow: what you type into the box is shown with every tag removed (`Sanitize::RemoveAll`), as you type.
- Sanitizing needs the `sanitize` feature, on by default in this example. It is a full HTML parser, so it adds about 550 KiB gzipped to an app that sanitizes; an app that only shows its own HTML pays nothing for it.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
dapp.html("<h2>This is an example of injected raw HTML</h2>");

dapp.sanitized_html(
    "<h1>This is an example of sanitized HTML instead.</h1>",
    Sanitize::Basic,
);
// ...
// HTML typed by the user: every tag is removed, as you type.
let input = dapp
    .text_input("Insert some HTML code")
    .with_value("<b>Bold</b> and <i>italic</i>");
dapp.sanitized_html(
    live!("Your HTML, with every tag removed: {}", input.value()),
    Sanitize::RemoveAll,
);
```

## Run it

From the repository root:

```bash
just example-html
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Markdown and LaTeX](../prose/) · [Text](../text/) · [All examples](../)

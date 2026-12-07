# Text

Every kind of text the `text!` macro writes: titles, headings, paragraphs, and text that follows an input.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Dappr text examples: headings from H1 to H5, a paragraph and a div, a text box holding &quot;Dappr&quot;, and text that follows it" src="screenshot-light.png">
</picture>

## What it shows

- `text!` with a specifier writes a title, a subtitle, headings `_h1` to `_h5`, `_p` or `_div`.
- With a template and a Signal, the text follows an input as you type.
- With an initial text, it shows something before the first keystroke.
- This example shows the text API as it is today; a simpler one, with names such as `header` and `caption`, is planned.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
text!("Dappr text examples", _title);
text!("H2 example", _h2);

let input = dapp.input("Insert some text to render here");
text!(
    "Responsive H2 example template; text inserted: {}",
    input.text(),
    _h2
);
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

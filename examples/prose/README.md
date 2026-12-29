# Markdown and LaTeX

Write the words around your numbers: Markdown with math, equations that follow the inputs, and a live preview editor.

**[Try it live](https://dappr.dev/examples/prose/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Markdown and LaTeX: a compound-interest report with an equation and a table, inputs for the sum, rate and years, and the formula filled in with the result" src="screenshot-light.png">
</picture>

## What it shows

- `dapp.markdown` renders tables, task lists and `$...$` / `$$...$$` math, with no JavaScript to load.
- `dapp.latex` shows one equation; here it follows three inputs and shows the result.
- `markdown!` with a template fills in a Signal, format spec and all: `markdown!("That is **{:.2}** earned in interest.", gain)`.
- A textarea feeds a live Markdown preview.
- Markdown is safe with text from anywhere: `<b>tags</b>` stay text and `javascript:` links are dropped.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
// ---- Fixed text ----
dapp.markdown(REPORT);

// ...
result.with(|_| {
    // The same formula, with the chosen numbers in it.
    let equation = computed!(principal, rate, years => {
        let amount = principal * (1.0 + rate / 100.0 / 12.0).powf(12.0 * years);
        format!(
            r"A = {principal} \left(1 + \frac{{{:.3}}}{{12}}\right)^{{12 \cdot {years}}} = {amount:.2}",
            rate / 100.0
        )
    });
    caption!("Paid monthly:");
    latex!(equation);

    // A template in Markdown: the Signal is filled in, and followed.
    let gain = computed!(principal, rate, years => {
        principal * (1.0 + rate / 100.0 / 12.0).powf(12.0 * years) - principal
    });
    markdown!("That is **{:.2}** earned in interest.", gain);
});

// ---- A live Markdown preview ----
let [editor, preview] = dapp.columns();
let notes = editor
    .textarea("Markdown")
    .rows(8)
    .with_value(STARTING_NOTES);
preview.card().markdown(notes.value());
```

## Run it

From the repository root:

```bash
just example-prose
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Text](../text/) · [Raw and sanitized HTML](../html/) · [All examples](../)

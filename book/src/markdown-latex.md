# Markdown and LaTeX

## Markdown

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.markdown(r#"
## Method

We fit a **linear** model to the last *twelve* months, then:

1. remove outliers,
2. refit.

| Region | Growth |
|---|---|
| North | 12% |
| South | 7% |

- [x] data checked
- [ ] report sent
"#);
# }
```

Headings, emphasis, lists, links, images, code, tables, task lists,
strikethrough and footnotes all work. Pico styles the result like the rest of
the page.

### Math inside Markdown

`$...$` is inline math, and `$$...$$` an equation on its own line:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.markdown(r#"
A sum $P$ at a yearly rate $r$, paid $n$ times a year, becomes after $t$ years:

$$A = P \left(1 + \frac{r}{n}\right)^{nt}$$

A price like $5 is not mistaken for math.
"#);
# }
```

### Markdown that follows a Signal

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let [editor, preview] = dapp.columns();
let notes = editor.textarea("Markdown").rows(10).with_value("# Notes".to_string());
preview.card().markdown(notes.value());      // a live preview
# }
```

`markdown!` writes to the current container, like the [text
macros](text.md#the-macros). Text given alone is shown as it is; a template
followed by Signals is filled in, as with `live!`:

```rust
# use dappr::prelude::*;
# fn demo() {
let total = Signal::new(1113.70);
markdown!("Some *emphasis*");
markdown!("That is **{}** earned in interest.", total);
# }
```

### Safe with text from anywhere

Markdown from users, files or APIs can be shown as it is:

- HTML written inside the Markdown is shown **as text**, not inserted.
- Links and images whose address would run script (`javascript:` and the like)
  point nowhere.

For Markdown that is part of your app, and should be able to contain HTML:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.markdown_with_html("Water is H<sub>2</sub>O.");
# }
```

Never pass text from a user to `markdown_with_html`.

## LaTeX

`dapp.latex` shows one equation, centred on its own line:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.latex(r"\bar{x} = \frac{1}{n} \sum_{i=1}^{n} x_i");
dapp.latex(r"e^{i\pi} + 1 = 0");
# }
```

Raw strings (`r"..."`) save you from doubling every backslash.

### An equation that follows the inputs

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let n = dapp.slider("n", 1.0, 9.0, 2.0).value();
dapp.latex(n.map(|n| format!(r"\int_0^1 x^{{{n}}} \, dx = \frac{{1}}{{{}}}", n + 1.0)));
# }
```

In `format!`, braces that belong to LaTeX are doubled (`{{` `}}`), and single
ones are Rust's. It reads poorly but works; building the string with `+` or
`replace` is an alternative.

`latex!` writes to the current container. Followed by Signals, its text is a
template, with the same doubled braces: `latex!(r"x^{{{}}}", n)`. Given alone,
the LaTeX is shown as it is, braces and all: `latex!(r"e^{i\pi} + 1 = 0")`.

### How it works, and fonts

Equations are drawn as MathML, which browsers display themselves: there is no
script, stylesheet or font to add to `index.html`. A mistake in the LaTeX is
shown in red where the equation would be, rather than failing.

Equations look best where a math font is installed (Cambria Math on Windows,
STIX Two Math on macOS, Latin Modern Math on many Linux systems). Without one,
large brackets do not stretch to the height of a fraction.

LaTeX, like Markdown, is safe with text from anywhere.

![Markdown, an equation that follows sliders, and a live preview](images/prose.png)

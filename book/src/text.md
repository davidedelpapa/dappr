# Text

Text comes in two kinds: **static** text, written once, and **reactive** text,
which follows a Signal.

## Static text

Each kind of text has a method ending in `_static`:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.title_static("Quarterly report");       // the page title (an <h1>)
dapp.subtitle_static("Sales, Q3 2026");      // a line under it
dapp.h2_static("Summary");                   // headings: h1_static .. h5_static
dapp.p_static("Revenue grew in every region.");
dapp.div_static("A plain block of text.");
dapp.date_static("2026-10-01");
# }
```

There are also names that follow the structure of a document, if you prefer
them: `part_static` (h2), `chapter_static` (h3), `paragraph_static` (h4) and
`subparagraph_static` (h5).

## Reactive text

Without `_static`, the same methods take a **template**, a **Signal** and an
**initial text**. Every `{}` in the template is replaced by the signal's value
whenever it changes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let count = Signal::new(0);
dapp.h3("Clicked {} times", count.clone(), Some("Clicked 0 times"));

let plus = dapp.button("Click me");
plus.pressed(move || count.set(count.get() + 1));
# }
```

> **The initial text matters.** Reactive text shows the initial text until the
> signal *changes* for the first time; it does not show the signal's current
> value on its own. Pass `None` and the text starts out empty. Until this
> changes, give an initial text that says what the current value means.

The value can be of any type that implements `Display`: numbers, strings, your
own types.

## `text!`: the shorthand

`text!` does the same with less typing, and without naming the page:

```rust
# use dappr::prelude::*;
# fn demo() {
dapp!(dapp, {
    text!("Quarterly report", _title);
    text!("Sales, Q3 2026", _subtitle);
    text!("A paragraph: with no specifier, text! is a paragraph.");

    let name = dapp.text_input("Name");
    // template, signal, initial text, and optionally a specifier
    text!("Hello, {}!", name.value(), "Hello, stranger!");
    text!("Welcome, {}", name.value(), "Welcome", _h3);
});
# }
```

The specifier at the end says what kind of text it is. Note the underscore:

| Specifier | Is |
|---|---|
| *(none)*, `_p` | a paragraph |
| `_title`, `_subtitle` | the page title and the line under it |
| `_h1` … `_h5` | headings |
| `_part`, `_chapter`, `_paragraph`, `_subparagraph` | headings h2 … h5 |
| `_div`, `_date` | a plain block, a date |
| `_md` | Markdown (see [Markdown and LaTeX](markdown-latex.md)) |
| `_latex` | a LaTeX equation |
| `_html` | raw HTML (see [Raw HTML](html.md)) |

`text!` takes one, two or three arguments before the specifier:

```rust,ignore
text!("Fixed text", _h2);                       // static
text!("Value: {}", signal);                     // reactive, starts empty
text!("Value: {}", signal, "Value: none yet");  // reactive, with an initial text
```

`_md` and `_latex` with a signal show its current value straight away, and take
no initial text.

## Where `text!` writes

`text!` writes to the page. Inside a container's
[`with` block](layout.md#filling-a-container-with-a-with-block), it writes to
that container instead. In practice: use `text!` for the flow of the page, and
methods (`card.p_static(..)`) when you hold a container.

## Styling text

Every text component is an HTML element underneath, and has the methods of the
`Component` trait: `id`, `add_class`, `set_attribute` and friends.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let note = dapp.p_static("Figures are provisional.");
note.add_class("secondary");
note.set_attribute("data-tooltip", "Updated nightly");
# }
```

Pico styles a few attributes out of the box: `data-tooltip` above shows a
tooltip on hover. See [Styling](styling.md) for your own CSS.

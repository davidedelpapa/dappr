# Text

Each kind of text has a method, and a macro of the same name. Both take fixed
text, or a Signal to follow.

## The kinds of text

| Method | Macro | Is |
|---|---|---|
| `title` | `title!` | the page title, an `<h1>` |
| `subtitle` | `subtitle!` | a muted line under the title |
| `header` | `header!` | a section heading, an `<h2>` |
| `subheader` | `subheader!` | a smaller heading, an `<h3>` |
| `text` | `text!` | a paragraph |
| `caption` | `caption!` | small, muted text: what a chart or a table shows |
| `link` | | a link on a line of its own ([below](#links)) |
| `markdown` | `markdown!` | Markdown (see [Markdown and LaTeX](markdown-latex.md)) |
| `latex` | `latex!` | a LaTeX equation |
| `html`, `sanitized_html` | | HTML (see [Raw HTML](html.md)) |

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.title("Quarterly report");
dapp.subtitle("Sales, Q3 2026");
dapp.header("Summary");
dapp.text("Revenue grew in every region.");
dapp.subheader("By region");
dapp.caption("Figures are provisional until the 10th.");
# }
```

Every container has the same methods: `card.header("Totals")` puts a heading
in a card.

## Text that follows a Signal

Give the same methods a Signal instead of text, and the text follows it. It
shows the current value at once, and each new one as it comes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let name = dapp.text_input("Your name").value();
let shout = name.map(|name| name.to_uppercase());
dapp.text(shout);
# }
```

A Signal of a number, a `bool` or a `char` is text too: `dapp.text(&count)`.

To put the value inside a sentence, write the text from a template with
[`live!`](signals.md#text-from-a-template-live). Each `{}` is filled in with
the next Signal, as `format!` would, and the text is written again whenever
one of them changes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let plus = dapp.button("Click me");
// clicks() counts the presses: a Signal, see Buttons and events.
dapp.subheader(live!("Clicked {} times", plus.clicks()));
# }
```

Everything `format!` understands works: `{:.2}`, `{:>8}`, and `{name}` to fill
in a plain variable.

## Links

`link(label, address)` adds a link on a line of its own. Both can follow a
Signal:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.link("Dappr on GitHub", "https://github.com/davidedelpapa/dappr");

let name = dapp.text_input("Crate").with_value("serde").value();
dapp.link(
    live!("{} on crates.io", name),
    name.map(|name| format!("https://crates.io/crates/{name}")),
);
# }
```

- **The address may come from the data.** Web and mail addresses become links,
  and so do those on the same site (`report.html`, `?tab=versions`, `#top`).
  Without an address, or with any other, such as `javascript:`, only the label
  shows, as plain text.
- **The page opens in the app's place,** as links do. For a new tab, chain
  `.set_attribute("target", "_blank")`.
- **Elsewhere:** for a link within a sentence, use `markdown`; for the cells of
  a table, [`.link(..)`](data.md#searching-pages-headers-formats-links-and-clicks);
  for the bar at the top, [`nav().link(..)`](layout.md#a-menu).

## The macros

Each macro writes to the page without naming it, and reads its text as
`println!` does: a template, whose `{}` are filled in by the Signals after it.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
title!("Quarterly report");
subtitle!("Sales, Q3 2026");

let name = dapp.text_input("Name");
text!("Hello, {}!", name.value());     // follows the box
caption!("{} letters", name.value().map(|name| name.chars().count()));
# }
```

`text!("Hello, {}!", name.value())` is `dapp.text(live!("Hello, {}!",
name.value()))`, written to the current container. As with `println!`:

- a plain variable can be named in the template: `text!("Region: {region}")`;
- braces you want to show are doubled: `text!("Write {{}} for a value")`.

Anything other than a template is shown as it is: a `String`, or a Signal to
follow, as in `text!(shout)`.

`markdown!` and `latex!` differ in one way: LaTeX is full of braces, so text
given alone is shown as it is, `latex!(r"\frac{a}{b}")`. Only a template
followed by Signals is filled in.

## Where the macros write

The macros write to the page. Inside a container's
[`with` block](layout.md#filling-a-container-with-a-with-block), they write to
that container instead. In practice: use the macros for the flow of the page,
and methods (`card.text(..)`) when you hold a container.

## Styling text

Every text component is an HTML element underneath, and has the methods of the
`Component` trait: `id`, `add_class`, `set_attribute` and friends.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let note = dapp.text("Figures are provisional.");
note.add_class("secondary");
note.set_attribute("data-tooltip", "Updated nightly");
# }
```

Pico styles a few attributes out of the box: `data-tooltip` above shows a
tooltip on hover. See [Styling](styling.md) for your own CSS.

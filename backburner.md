# Backburner

Things we decided are worth doing, but not yet. Revisit at the end of the
current round of work.

## A segmented look for tabs

**What:** a second look for `dapp.tabs`, next to the underlined one: the
labels sit in one rounded pill and the tab shown is filled in, like a
segmented control. It suits two or three short tabs, where it reads as a
switch between views ("Chart / Table", "Daily / Weekly").

```text
 ╭──────────┬───────────┬──────────╮
 │█Overview█│ Downloads │ Versions │
 ╰──────────┴───────────┴──────────╯
```

**Why it is here and not done:** chosen against in Dec 2026 for 0.1.0. The
underlined look works for any number of tabs and scrolls sideways on a phone;
a pill of many labels does not fit a narrow screen.

**Sketch:** an opt-in on the tab group rather than a new method, for example
`dapp.tabs([...])` plus a way to pick the look (a class on the tab list such
as `dappr-tabs-segmented`, set from Rust). Only CSS changes: in
`dappr-macros/src/assets/dappr.css`, the tab list gets a border and
`--pico-border-radius`, the tabs lose their underline, and the selected one
takes `--pico-primary-background` with `--pico-primary-inverse` text. Keep
the same markup, roles and keyboard handling, so nothing else changes.

## Fuzzy matching for suggestions

**What:** a third way for `suggest` and `multiselect` to match what is
typed: the letters in order, anywhere in the name (`srdj` finds `serde_json`),
ranked by how close the match is (letters at the start of a word or right
after one another count more). Forgiving of typos and abbreviations.

**Why it is here and not done:** chosen against in Dec 2026 for 0.1.0, in
favour of "starts with, then contains", which is predictable and fast on
Crate Pulse's 180,000 names. Fuzzy matching suits other data better:
long names people only half remember (people, places, products, file
paths), or codes typed in short.

**Sketch:** an opt-in on the input, not a new input: for example
`.matching(Match::Fuzzy)` next to the default `Match::StartsThenContains`
(and perhaps `Match::Contains`, keeping the data's own order, for apps that
sort their options by importance). Score each name in one pass, keep the
best ten in a small heap as the default matcher does, and measure on
180,000 names before making it a choice: it costs more per name than a
prefix check. Highlighting the matched letters in the list would help people
see why a name came up.

## Hiding a chart's "Show data"

**What:** a way to leave out the "Show data" table under a chart, for
example `.show_data(false)`. Crate Pulse shows a crate's weekly downloads as
an area chart, with a table of its own below it that has the same numbers
and the growth: "Show data" then repeats them.

**Why it is here and not done:** Crate Pulse can do without it for now. The
table is there on purpose, so that no value can only be read by hovering or
by telling colours apart, and hiding it should stay the exception. Until
then, an app can hide it with CSS, though that relies on a class name that
is internal to Dappr:

```css
.no-chart-data .dappr-chart-data { display: none; }
```

with `chart.add_class("no-chart-data")` on the chart.

**Sketch:** a chainable method on `Chart`, on by default, that hides the
`<details class="dappr-chart-data">` built in `src/components/chart.rs`. Its
documentation should say to turn it off only where the page shows the values
some other way.

**Or, further:** let "Show data" carry more than what is plotted, with extra
columns (the growth) and formats as `Table::format` has them. An app would
then not need a second table at all. More work, and the switch does not rule
it out.

## From rustream, not yet brought over

Rustream (https://codeberg.org/davidedelpapa/rustream) was the first version
of this project, built on Yew. Most of it now exists in Dappr in some form
(tables, CSV, JSON, Markdown, LaTeX, SVG, canvas, cards, sections, the
navigation bar). What is still missing:

### Page with an automatic table of contents

**What rustream had:** `<Page>` collected every `<Title>` and `<Header>`
inside it (id, text, level) into a context, and `<Toc>` rendered that list as
links (`src/components/layout.rs`: `PageState`, `TOCEntry`, `PageAction`).

**Sketch for Dappr:** `dapp.toc()` returning a component that lists the
headings of the page (or of a container), each linking to its heading. Give
headings an `id` derived from their text when they are created, and keep the
list in a `Signal` so headings added later appear too. A natural home for it
is the sidebar. Markdown headings should be included.

### A pretty-printed JSON view

**What rustream had:** `<ViewJson>` showed a parsed JSON value indented in a
`<pre>` (`src/components/dataview.rs`).

**Sketch for Dappr:** `dapp.json(text)` -- indented, in a `<pre><code>`, with
a clear message when the text is not valid JSON. Streamlit's `st.json` also
lets the reader collapse objects and arrays; nested `<details>` would do it.

### A generic data view

**What rustream had:** `<DataView<T>>` showed any `Display` value in a `<pre>`
or a `<div>`.

**Probably not needed:** `text!("{value}")` already shows any `Display`
value, and `Signal::display()` turns a Signal of one into text to follow.
Listed so it is a decision, not an oversight.

## Other things parked along the way

- **A bundled math font** for LaTeX, as an opt-in Cargo feature, for viewers
  whose machine has none (about 400 KB). Without one, brackets do not stretch.
- **A sparkline in the metric tile**, showing the recent trend.
- **Syntax highlighting** for code blocks in Markdown.

## Mermaid diagrams

**What:** `dapp.mermaid(text)`, the counterpart of Streamlit's Mermaid
components. Parked until a renderer is chosen (measured Nov 2026):

| Option | Wasm cost (smallest build) | State |
|---|---|---|
| `mermaid-rs-renderer` 0.3.1 (MIT) | about 2.0 MB, 0.73 MB gzipped, all diagram types | Panics in the browser on `std::time::Instant`; works once three imports are swapped for `web-time`, so it needs a fork or an upstream fix. Accepts invalid input silently; emits `javascript:` links from `click`. Plain SVG, easy to sanitise. |
| `merman` 0.10.0 (MIT / Apache-2.0) | about 4.8 MB, 1.8 MB gzipped, flowchart only; more per diagram type | Works in the browser as is, closest to real Mermaid, proper errors. Labels are HTML in `<foreignObject>`, harder to sanitise. Keep its ELK layout feature off (EPL-2.0). |
| Mermaid's own JavaScript, loaded on first use | none | Reference rendering, but needs a CDN or a copy served with the app, which breaks "nothing to add to `index.html`". Not tested. |
| `flowmaid` | not measured | GPL-3.0: does not fit Dappr's MIT licence. |

Whichever Rust crate is used, its SVG must go through an allowlist before it
reaches the page, as LaTeX output does.

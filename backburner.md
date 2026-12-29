# Backburner

Things we decided are worth doing, but not yet. Revisit at the end of the
current round of work.

## For the 0.1.0 release: show Crate Pulse

**What:** present [Crate Pulse](https://davidedelpapa.github.io/CratePulse/)
([source](https://github.com/davidedelpapa/CratePulse)) as the full app built
with Dappr, next to the thirteen small examples:

- **Site** (`site/index.html`): a section of its own above "Thirteen apps, one
  file each", with a screenshot in light and in dark, two sentences on what it
  does, and links to the app and its source. Linked, not built into the site,
  so that each is updated without the other.
- **Book:** one line in `introduction.md`, and a short closing section in
  `complete-app.md` that says which parts of Crate Pulse use which chapter
  (loading a file per crate, weekly downloads, suggestions, links to a crate's
  page).
- **`README.md`:** a line with both links.

**When:** once Crate Pulse is rewritten with what #56 added, and before 0.1.0
is published: the README on crates.io stays as it was published.

**Check first:**

- the app and its source both open without signing in, at the addresses above;
- the app says where its data comes from and how recent it is, and that it is
  not an official crates.io project;
- the screenshots are of the rewritten app.

## To decide before the API is frozen

Nothing on this list needs a break in the API. These would cost something if
done after 0.1.0:

- **Labels that follow a Signal.** `button`, `card_titled`, `expander` and a
  chart's `title` take a `&str`, where `title`, `text` and `metric`'s value
  take `impl IntoSignal<String>`. Crate Pulse makes a button with an empty
  label and calls `bind_text`. Changing them later breaks calls that lean on
  `&str` being the type, such as `for name in &["a", "b"] { dapp.button(name) }`
  (a `&&str`), and a `&Cow<str>` or `&Rc<str>`. Tried in Dec 2026: the
  workspace and Crate Pulse compile unchanged with the four changed. Add
  `IntoSignal<String>` for `&&str` with it.
- **A series that keeps its colour.** With `series_by`, colours go by the
  order the names appear in, so taking out one crate recolours the others. No
  API changes, but the charts of published apps would. Keep each name's colour
  for as long as the chart shows it.
- **`Theme` is not `#[non_exhaustive]`,** so another theme would break a
  `match` on it. (`Loadable` is closed on purpose: its four states are all
  there are, and apps match on them.)
- **Dates as cells of their own.** `Cell` can grow a variant, but if loading a
  CSV started to give it, `row.text("date")` would find nothing. After 0.1.0
  it has to be asked for, as an option.

## A footer

**What:** `dapp.footer()`: one per app, like `sidebar`, and a container to
fill: `dapp.footer().markdown("Built with [Dappr](…)")`. It goes below the
page, in the page's column when there is a sidebar, as wide as `page_width`
says, in muted text.

**Why:** Crate Pulse has a `<footer>` in its `index.html` and a style of its
own, `body > footer { grid-column: 2; }`. That relies on how the sidebar is
laid out: with the sidebar hidden, it leaves an empty strip on the left, as
the page still gets a second column.

**Sketch:** a `<footer>` after the app's root in its parent, made on the first
call. Next to the sidebar it takes the last column (`grid-column: -2 / -1`),
which is the only one when the sidebar is hidden.

## Written by hand in Crate Pulse

Small helpers its source has, that other apps would need too:

- **A link:** `dapp.link("Open in crates.io", url)`, following a Signal. Now a
  Markdown text made for the purpose.
- **A copy button:** `dapp.copy_button("Copy", &text)`, which says "Copied!"
  for a moment. Now a function of its own, `web-sys` features and a label
  that is changed twice.
- **A Signal that waits for a pause:** `signal.debounced(500)`, for looking
  something up once typing stops. Now `delayed`, with `downgrade`, `keep` and
  `set_after_delay`.
- **A table inside a larger JSON:** `DTable::from_json_at(text, "/versions")`.
  Now parsed with `serde_json`, written back to text, and parsed again.

## A bar above the table, with the search and the rows per page

**What:** an optional selector for the rows per page, built into the table
and on the same line as the search box: the search on the left, the selector
on the right. The two together make a compact "utility bar" above the table.

```text
 🔍 [ tok                 ]            Rows [ 25 ▾ ]
 | crate      | downloads |
 | tokio      |      180M |
 | tokio-util |       95M |
 Rows 1–25 of 1,000               [Previous] [Next]
```

**Why it is here and not done:** suggested in Dec 2026, for later. Until then
`page_size` follows a Signal, so an app can put its own `select` anywhere:
`.page_size(rows.value())`.

**Sketch:** `Table::page_sizes(&[25, 50, 100])`, starting on the first size,
or on the one given to `page_size` if that is set too. `search` and
`page_sizes` share one `<div>` before the table, made by whichever is called
first: a flex row with `justify-content: space-between` that wraps on a
phone, like `.dappr-table-foot` below the table. Picking a size does what
`page_size` does with a Signal: back to the first page. Open questions: an
"All" choice, and whether the bar should hold more later (a CSV download, a
choice of columns).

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
- **The panic test's hook hides other tests' panics** (after 0.1.0). In
  `src/app/panic.rs`, `a_panic_is_described_by_its_message_and_place` sets
  a global panic hook for a moment. A test that fails on another thread in
  that moment loses its message from the test output; it still fails. The
  fix: keep the hook that was there and hand it every panic from another
  thread.

  ```rust
  let previous = std::panic::take_hook();
  let this_test = std::thread::current().id();
  std::panic::set_hook(Box::new(move |info| {
      if std::thread::current().id() == this_test {
          SEEN.with(|seen| seen.borrow_mut().push(describe(info)));
      } else {
          previous(info);
      }
  }));
  // ... the two catch_unwind calls, as now ...
  let _ = std::panic::take_hook(); // back to the default hook
  ```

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

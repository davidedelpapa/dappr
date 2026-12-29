# Dappr

[![Dappr on crates.io](https://img.shields.io/crates/v/dappr.svg)](https://crates.io/crates/dappr)
[![API documentation on docs.rs](https://img.shields.io/docsrs/dappr)](https://docs.rs/dappr)

Data Apps made easy (in Rust)

Dappr aims to be for Rust what [Streamlit](https://streamlit.io/) is for Python:
you describe a page top to bottom, widgets hand you reactive values, and the
framework takes care of the rest. Apps compile to WebAssembly and run entirely
in the browser.

```rust
use dappr::prelude::*;

#[dappr::main]
fn app(dapp: &Dapp) {
    title!("Hello Dappr!");
    let input = dapp.text_input("What's your name?");
    text!("Hello, {}!", input.value());
}
```

`#[dappr::main]` makes the function the app, run when the page loads with the
page to fill. The snippets below are what goes inside it.

## Thirteen apps, one file each: see what Dappr can do

From a hello-world to an orders explorer with charts, every example is a
single `src/lib.rs` you can read in a few minutes and run with one command.
Each comes with screenshots and a walk-through of the code that matters.

<table>
<tr>
<td width="33%" align="center">
<a href="https://dappr.dev/examples/data/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/davidedelpapa/dappr/main/examples/data/screenshot-dark.png"><img alt="An orders explorer: filters in the sidebar, headline figures and the table" src="https://raw.githubusercontent.com/davidedelpapa/dappr/main/examples/data/screenshot-light.png" width="280"></picture></a><br>
<a href="https://dappr.dev/examples/data/">Orders explorer</a>
</td>
<td width="33%" align="center">
<a href="https://dappr.dev/examples/charts/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/davidedelpapa/dappr/main/examples/charts/screenshot-dark.png"><img alt="Charts: a line chart with its read-out open, above a stacked bar chart" src="https://raw.githubusercontent.com/davidedelpapa/dappr/main/examples/charts/screenshot-light.png" width="280"></picture></a><br>
<a href="https://dappr.dev/examples/charts/">Charts</a>
</td>
<td width="33%" align="center">
<a href="https://dappr.dev/examples/prose/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/davidedelpapa/dappr/main/examples/prose/screenshot-dark.png"><img alt="Markdown and LaTeX: a compound-interest report with live equations" src="https://raw.githubusercontent.com/davidedelpapa/dappr/main/examples/prose/screenshot-light.png" width="280"></picture></a><br>
<a href="https://dappr.dev/examples/prose/">Markdown and LaTeX</a>
</td>
</tr>
</table>

**[Try all thirteen live on dappr.dev](https://dappr.dev/#examples)**, or
[read their source](https://github.com/davidedelpapa/dappr/tree/main/examples).

For a full app made with Dappr, open
**[Crate Pulse](https://davidedelpapa.github.io/CratePulse/)**: the downloads of
every crate on crates.io, one at a time or compared, live. Its
[source](https://github.com/davidedelpapa/CratePulse) is on GitHub, and
[a chapter of the book](https://github.com/davidedelpapa/dappr/blob/main/book/src/crate-pulse.md)
builds a small version of it step by step.

## The Dappr book

A guide with an example for every component, from the first app to a complete
one, step by step: read it [on dappr.dev](https://dappr.dev/book/) or
[on GitHub](https://github.com/davidedelpapa/dappr/blob/main/book/src/introduction.md).

Every code example in it is compiled, and run where it can be, by
`cargo test`, and its links are checked, so the book keeps up with the crate.

## Getting started

An app is a Rust library compiled to WebAssembly and served with
[Trunk](https://trunkrs.dev/). Once, update Rust, then install the WebAssembly
target, Trunk, and
[cargo-generate](https://cargo-generate.github.io/cargo-generate/), which makes
an app from a template and needs a recent Rust:

```bash
rustup update stable
rustup target add wasm32-unknown-unknown
cargo install trunk cargo-generate
```

Then make an app from the
[starter template](https://github.com/davidedelpapa/dappr/tree/main/template),
and run it:

```bash
cargo generate davidedelpapa/dappr template --name my-app
cd my-app
trunk serve --open
```

It is a small app over a CSV file, to swap for your own data, with a workflow
that puts it online on GitHub Pages. To start from an empty crate instead, the
book's chapter [Installation and your first
app](https://dappr.dev/book/getting-started.html) goes through each file, and
[How a Dappr app works](https://dappr.dev/book/how-it-works.html) explains what
happens when the page loads.

## Text

Each kind of text has a method, on the page and on every container, and a
macro of the same name that writes to the page (or to the container being
filled). Each takes fixed text, or a Signal to follow:

```rust
title!("Quarterly report");
subtitle!("Sales, Q3 2026");
header!("Summary");
text!("Revenue grew in every region.");

let target = dapp.number("Target", 1200.0).value();
let region = "North";
// As with println!, each {} is filled in with the next Signal, and
// {region} with a variable. The text follows the Signal as it changes.
text!("{region} aims for {:.2} this quarter.", target);
caption!("Figures are provisional.");
```

The kinds are `title`, `subtitle`, `header`, `subheader`, `text` and
`caption`, plus `markdown`, `latex` and `html` below; `dapp.link(label, url)`
adds a link. A Signal shows its current value at once, then each new one. For the methods, `live!` writes a
`Signal<String>` from a template: `card.text(live!("{} orders", count))`.
See the [`text` example](https://github.com/davidedelpapa/dappr/tree/main/examples/text).

## Data

`DTable` is a small table of typed cells. Load one from CSV or JSON (or build
it row by row), shape it with `filter`, `sort_by`, `group_by`, joins and
pivots, and show it with `dapp.table`. Give `dapp.table` a `Signal<DTable>` and the table
on the page follows your inputs:

```rust
#[dappr::main]
fn app(dapp: &Dapp) -> Result<(), DataError> {
    // If the file cannot be read, the page shows why.
    let orders = DTable::from_csv(include_str!("../orders.csv"))?;

    let region = dapp.select("Region", &["North", "South"]).value();
    let min_units = dapp.slider("Minimum units", 1.0, 12.0, 1.0).value();

    // Recomputed whenever any listed signal changes.
    let shown = computed!(region, min_units => {
        orders
            .filter(|row| row.text("region") == Some(region) && row.number("units") >= Some(min_units))
            .sort_by("units", true)
    });

    text!("{} orders", shown.map(|table| table.n_rows()));
    dapp.table(&shown);
    Ok(())
}
```

- **Loading:** `DTable::from_csv`, `from_tsv`, `from_json`, and `from_json_at`
  for a table inside a larger JSON; `CsvOptions` for other delimiters, files
  without headers, strict row lengths. Numbers and booleans are recognised;
  empty fields are missing values.
- **Working with it:** `group_by("region").sum("units")` or `.agg([Agg::…])`
  for totals, averages and counts per group; `dates_to("date",
  Period::Month)` for weeks, months and years, and `fill_dates` for the ones
  with no rows; `join` / `left_join` / `outer_join`; `pivot` and `unpivot`;
  running totals, changes and moving averages with `with_window`;
  `with_column`, `fill_missing`, `append`, `describe` and more. Each gives a
  new table, so they chain.
- **Columns:** `sum`, `mean`, `median`, `quantile`, `std`, `min`, `max`,
  `unique`, `value_counts`.
- **The table on the page:** click a header to sort by its column.
  `.search()` adds a search box, `.page_size(25)` splits it into pages,
  `.label("downloads", "Downloads")` changes a header,
  `.format("downloads", Format::Compact)` writes a column's numbers (`312M`),
  `.link(column, |row| …)` makes its cells links, and `.row_clicked(|row| …)`
  or `.selected()` follows the row clicked.
- **At runtime:** `fetch_table(url)` downloads a table, and
  `dapp.file_upload("Your data").table()` reads a file the user picks (it
  stays in the browser). Both give a `Signal<Loadable<DTable>>`:
  `dapp.load_status(&data)` shows a spinner while it loads, or an error
  notice if it fails, and `dapp.table(&data)` shows the table once it is
  there. Pass `fetch_table` a `Signal<String>` to fetch again whenever the
  URL changes, or a `Request` for an API that wants a POST, headers or a
  JSON body: `Request::post(url).header(..).json(&query)`. `fetch_tables(urls)`
  follows a list, such as the crates picked to compare, and fetches only what
  is new to it. See the [`loading` example](https://github.com/davidedelpapa/dappr/tree/main/examples/loading).
- **Cargo features:** `csv` and `json` are on by default; `ndarray` adds
  `DTable::from_ndarray`. Use `default-features = false` to drop the parsers
  you do not need (they cost nothing in an app that never calls them, but
  they do take time to compile).

See the [`data` example](https://github.com/davidedelpapa/dappr/tree/main/examples/data).

## Notices and errors

`error`, `warning`, `info` and `success` show a coloured box with an icon,
with fixed text or a Signal to follow:

```rust
dapp.info("Figures are in euros, before tax.");
dapp.warning("No order matches: lower the minimum.")
    .visible(shown.map(|table| table.n_rows() == 0));
```

The app function can return a `Result`, as above: `?` then works in it, and an
error is shown on the page in an error notice, below what the app had built,
instead of leaving the page blank. Data that fails to load later gets the same
notice from `dapp.load_status`. See the [`text` example](https://github.com/davidedelpapa/dappr/tree/main/examples/text).

## Charts

Each chart takes a table, the column for the x-axis, and the columns to plot.
Like `dapp.table`, they follow a `Signal<DTable>`:

```rust
dapp.line_chart(&monthly, "month", &["north", "south", "east"])
    .title("Units sold per month")
    .y_label("Units");

// The same numbers as parts of a whole.
dapp.bar_chart(&monthly, "month", &["north", "south", "east"]).stacked();

// Dates on x (2026-03-05, 2026-03, 2026-03-05 14:30) get a time axis.
dapp.area_chart(&per_day, "date", "revenue");

// Bars compare totals: add up the orders of each region first.
let by_region = selected.map(|orders| orders.group_by("region").sum("revenue"));
dapp.bar_chart(by_region, "region", "revenue");

dapp.scatter_chart(&selected, "units", "revenue");

// How one column's values are spread.
dapp.histogram(&selected, "revenue").bins(10);

// Long category names: sideways bars, largest first.
dapp.bar_chart(&by_product, "product", "revenue").horizontal();

// A row per day and region: one line per region, orders added up.
dapp.line_chart(&selected, "date", "revenue").series_by("region");

// Numbers that span powers of ten: a log scale.
dapp.bar_chart(&by_crate, "crate", "downloads").log_y();

// When the point is one number, a figure says it better than a chart.
dapp.metric("Revenue", format_compact(48_250.0)).delta(12.5, "% vs last month");
```

| Chart | Use it for |
|---|---|
| `line_chart` | change along an ordered x: time, steps |
| `area_chart` | the same, for an amount; best with one or two columns |
| `bar_chart` | comparing categories; `.stacked()` for parts of a whole, `.horizontal()` for long names |
| `scatter_chart` | how two numeric columns relate |
| `histogram` | how the values of one column are spread |
| `metric` | one headline number, with its change |

Every chart sizes itself to its place on the page, follows the light or dark
theme, and comes with a legend (for several series), a read-out that follows
the pointer or the arrow keys, and a "Show data" table.
`.format(Format::Percent(1))` says how the values are written. Colours are
assigned in a fixed order chosen to stay distinguishable for colour-blind
readers, which is why a line, area or bar chart draws at most 8 series and a
scatter chart 3.

Dates are recognised when they cannot be misread: `2026-03-05` and
`05.03.2026`, each with or without a time (`2026-03-05 14:30`), and
`5 Mar 2026`. A time with an offset (`14:30+01:00`) is placed by that
offset, so data logged in different time zones lines up. The axis is drawn in
the offset the times share, or in UTC when they differ; choose with
`.time_in_utc()` or `.time_offset("+05:30")`. The read-out shows each time as
written. For anything else, such as
`03/05/2026`, say how it is written: `.date_format("%m/%d/%Y")`. The last
section of the [`charts` example](https://github.com/davidedelpapa/dappr/tree/main/examples/charts) reads each of these.

For anything these do not cover, use a plotting crate: `dapp.svg(text)` shows
SVG output (for example from `poloto`), and `dapp.canvas(w, h)` gives you a
canvas to draw on (for example with `plotters`). See the [`charts`](https://github.com/davidedelpapa/dappr/tree/main/examples/charts) and
[`chart_crates`](https://github.com/davidedelpapa/dappr/tree/main/examples/chart_crates) examples.

## Adding and removing things while the app runs

A page does not have to be built once. Create components later with
`container.with(..)`, and remove them with `unmount()` or `container.clear()`:

```rust
let results = dapp.container();
dapp.button("Search").pressed(move || {
    results.clear();                       // out with the old
    results.with(|results| {
        results.table(matches.map(top_ten)); // in with the new
    });
});
```

A component is a handle, as a signal is: `results.clone()` is the same
container, so you can use it in a callback and outside it.
`clone!(results, count => move || ..)` hands a callback clones of what it
lists, and `count.update(|n| *n += 1)` changes a signal from its current
value.

What a component needs in order to stay live -- its link to a signal, its event
listeners, signals derived just for it with `map`, `zip` or `computed!` -- lasts
exactly as long as the component is on the page, and is freed when it leaves.
You do not manage subscriptions. Rebuilding a region a thousand times leaves
nothing behind.

A signal lives while something uses it: a handle you hold, a component showing
it, or a `Subscription` you kept. See the [`lifecycle` example](https://github.com/davidedelpapa/dappr/tree/main/examples/lifecycle).

## Markdown and LaTeX

```rust
dapp.markdown("## Method\n\nWe fit a **linear** model, $y = ax + b$.");
dapp.latex(r"\hat{a} = \frac{\sum (x_i - \bar{x})(y_i - \bar{y})}{\sum (x_i - \bar{x})^2}");

// Both follow a Signal<String>: a live preview of what the user types.
let notes = dapp.textarea("Notes (Markdown)");
dapp.markdown(notes.value());

// markdown! writes to the page; a template follows its Signals.
markdown!("Total: **{:.2}**", total);
```

- **Markdown** covers headings, emphasis, lists, links, images, code, tables,
  task lists and footnotes; `$...$` and `$$...$$` are math.
- **Safe by default.** HTML written inside Markdown is shown as text, links
  that would run script go nowhere, and LaTeX cannot add markup, so text from
  users, files and APIs can be shown as is. `dapp.markdown_with_html` allows
  HTML, for text that is part of your app.
- **Nothing to add to `index.html`.** Math is drawn as MathML, which browsers
  display themselves. It looks best where a math font is installed (Cambria
  Math, STIX Two Math, Latin Modern Math); most desktops have one.
- **Cargo features:** `markdown` and `latex`, both on by default. Together
  they add about 175 KiB, gzipped, to an app that uses them, and nothing to one
  that does not.

See the [`prose` example](https://github.com/davidedelpapa/dappr/tree/main/examples/prose).

## Inputs

Inputs are typed: each returns a `Field<T>` whose `.value()` is a reactive
`Signal<T>`, so you compute with numbers and booleans, not strings.

```rust
let price = dapp.number("Price", 9.5).min(0.0).step(0.5);     // f64
let quantity = dapp.integer_slider("Quantity", 1, 20, 3);     // i64
let gift = dapp.checkbox("Gift wrap (+2)", false);            // bool
let unit = dapp.select("Currency", &["EUR", "USD"]);          // &str

// Recomputed whenever one of them changes; each name is the current value.
let total = computed!(
    p = price.value(),
    q = quantity.value(),
    wrap = gift.value()
    => p * q as f64 + if wrap { 2.0 } else { 0.0 }
);
text!("Total: {:.2} {}", total, unit.value());
```

Available: `text_input`, `textarea`, `number`, `slider`, `integer`,
`integer_slider`, `checkbox`, `switch`, `select`, `radio`, `multiselect`. `number` and
`slider` give an `f64`; `integer` and `integer_slider` give an `i64`, step by
1 and show no decimals. Options of `select` and `radio` can be any type that is
`Display + Clone + PartialEq`, including your own enums. `Signal::map` and
`Signal::zip` derive new values from inputs, and `computed!` from any number
of them: list Signals by name, or name an expression as above.
`name.value().debounced(400)` waits for a pause in the typing, for looking
something up. See the [`inputs` example](https://github.com/davidedelpapa/dappr/tree/main/examples/inputs).

For long lists of options, `text_input("Crate").suggest(&names)` lists the
best matches as you type, and `multiselect("Compare", &names)` picks several,
shown as chips; both stay quick with hundreds of thousands of names. Add
`.match_as(|text| text.replace('_', "-"))` for spellings that mean the same.

Any input can live in the page's address: `dapp.select("Region",
&regions).in_address("region")` opens on `?region=North` and writes the
address when the choice changes, so a copied link opens the app as it was.

A button runs code on each press with `pressed(..)`, and counts the presses
with `clicks()`, a `Signal<u32>`: `text!("Pressed {} times", add.clicks())`.
`copy_button("Copy", &text)` puts a text on the clipboard. See the
[`button` example](https://github.com/davidedelpapa/dappr/tree/main/examples/button).

Any component listens to any browser event with `add_event_listener`, and the
callback gets an `Event` that says which key, which mouse button, where the
pointer was in the component, and what a field holds. See the
[`events` example](https://github.com/davidedelpapa/dappr/tree/main/examples/events).

What a component shows can be a fixed value or a Signal to follow, and the
same method takes either: `dapp.table(&orders)` or `dapp.table(&shown)`,
`dapp.metric("Rows", 42)` or `dapp.metric("Rows", shown.map(|t| t.n_rows()))`.
Numbers and booleans are shown as `format!("{}")` writes them; a Signal of
your own type, with `.display()`.

## Layout

Layout methods return a `Container`, which has every method the page has, so
layouts nest:

```rust
let sidebar = dapp.sidebar();
let name = sidebar.text_input("Your name");

let [left, right] = dapp.columns();          // or dapp.columns_weighted([2, 1])
left.card_titled("Greeting").text(live!("Hello, {}!", name.value()));

// `with` makes the macros write into a container, like Streamlit's `with col:`
right.with(|col| {
    subheader!("Right column");
    col.button("Click me");
});

dapp.expander("Details").text("Hidden until opened.");

// One panel shown at a time; the number of tabs comes from the pattern.
let [chart, data] = dapp.tabs(["Chart", "Data"]);
```

Available: `container`, `section`, `columns`, `columns_weighted`, `columns_n`,
`card`, `card_titled`, `expander`, `expander_open`, `tabs`, `tabs_in_address`
(the tab shown in the address, `?tab=data`), `sidebar`, `footer`. The nav bar
across the top is there in every app: `dapp.nav().title("Orders")` gives it a
title, and `link(..)` and `dropdown(..)` a menu, which folds behind a ☰ on
phones. See the [`layout` example](https://github.com/davidedelpapa/dappr/tree/main/examples/layout).

Any component, a container included, can be shown or hidden by a condition
with `visible`, and fields and buttons can be disabled by one with
`disabled`. Both take a `bool` or a `Signal<bool>` to follow:

```rust
let custom = sidebar.switch("Custom range", false);
let range = sidebar.container().visible(custom.value());
range.number("From", 0.0);
range.number("To", 100.0);

let agree = dapp.checkbox("I agree", false);
dapp.button("Send").disabled(agree.value().map(|ok| !ok));
```

A hidden component keeps its state, and takes no room on the page.

## Styling

Apps are styled out of the box. [Pico CSS](https://picocss.com) comes with
Dappr and is added to the page when the app starts, so your `index.html` needs
no stylesheet link and your crate needs no `build.rs`.

The page follows the viewer's light or dark setting. Every app has a nav bar
at the top whose button lets them pick (and remembers it);
`dapp.set_theme(Theme::Dark)` picks for them, and `dapp.dark_mode()` is a
`Signal<bool>` for drawings in colours of your own.

For your own CSS, `style!` scopes it and generates matching class names:

```rust
style!("badge", ".pill { border-radius: 999px; }");
// badge::pill == "badge-pill", badge::CSS == ".badge-pill{border-radius:999px}"

dapp.style(badge::CSS);
dapp.button("New").add_class(badge::pill);
```

## How big is an app?

`hello_dappr` is about 42 KiB of WebAssembly, gzipped, and the `charts` example
about 200 KiB. The largest Cargo feature is `sanitize`: its sanitizer is a full
HTML parser, about 550 KiB gzipped. Turning the feature on costs nothing until
the app sanitizes, and HTML that is part of your app needs
no sanitizing: `dapp.html` shows it as it is.

## Versions

An app that builds with Dappr 0.1.0 builds with every later 0.1.x: new things
come, nothing goes. [What stays the
same](https://github.com/davidedelpapa/dappr/blob/main/book/src/versions.md) says what that covers.

## Contributing

How to build, test and measure Dappr, and how a change gets in, is in
[CONTRIBUTING.md](https://github.com/davidedelpapa/dappr/blob/main/CONTRIBUTING.md).

## License

Copyright (c) 2024-2026 Davide Del Papa under the terms of the MIT License (see the [LICENSE](https://github.com/davidedelpapa/dappr/blob/main/LICENSE) file).

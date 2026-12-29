# Changelog

All notable changes to Dappr are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/): an app that builds with 0.1.0
builds with every later 0.1.x.

## [Unreleased]

### Added

- A starter template: `cargo generate davidedelpapa/dappr template` makes a
  small app over a CSV file, with a workflow that publishes it on GitHub Pages.
- Forms for bugs and ideas, a security policy, a code of conduct, and in
  `CONTRIBUTING.md` how soon to expect an answer.

### Changed

- The README and each example's page open the examples live on dappr.dev.

## [0.1.0] - 2026-12-29

The first release on crates.io. If your app used Dappr from the git repository
before it, *Changed* and *Removed* say what to write instead.

The starting point was the first commit (12 Nov 2026): a `Dapp` page with
titles, headings, paragraphs and raw or sanitized HTML, the `dapp!` and
`text!` macros, a text input and a button, `Signal` and `Dispatcher`, and the
`style!` / `style_file!` macros over a vendored Pico CSS.

### Added

#### Text ([#27])

- One method per kind of text, each taking fixed text or a Signal to follow:
  `title`, `subtitle`, `header` (`<h2>`), `subheader` (`<h3>`), `text` and
  `caption`. `subtitle` and `caption` are smaller, muted lines.
- A macro of the same name for each, and `markdown!` and `latex!`, writing
  to the current container. The text macros read their text as `println!`
  does: `text!("Hello, {}!", name)` follows the Signal `name`, and
  `text!("Region: {region}")` fills in a variable. `markdown!` and `latex!`
  show text given alone as it is, braces and all.
- `live!("{} of {} done", done, total)`: a `Signal<String>` written from a
  template and kept up to date, for the methods. Format specs and named
  variables work as in `format!`; it follows up to four Signals, borrowed.
- Text following a Signal shows its current value at once. Text that can
  never change (a string, or a Signal no one else holds) is written once,
  with nothing bound to it.
- `Component::bind_text` gives any component text, fixed or following a
  Signal; calling it again replaces the earlier text.
- `html` and `sanitized_html` take fixed HTML or a Signal to follow.
- `dapp.link(label, address)`: a link on a line of its own (a `Link`), both
  parts fixed or following a Signal. An address that is empty or could run
  code, such as `javascript:`, leaves the label as plain text ([#63]).

#### Styling

- Pico CSS is added to the page by `Dapp::new()`, so an app needs no
  stylesheet link and no `build.rs`. ([#1])
- `style!` / `style_file!` really scope their CSS: the generated module holds
  the scoped class names and a `CSS` constant with matching selectors, added
  to the page with the new `Dapp::style()`. ([#1])
- Light and dark, picked by the app or the viewer ([#38]):
  - `set_theme(Theme::Dark)`: `Theme::System` (the default, following the
    viewer's setting), `Light` or `Dark`, fixed or following a Signal.
    `Theme` reads as "System", "Light" and "Dark", for a `select` or `radio`.
  - `theme_switch("Dark mode")`: a switch for the viewer, kept in the
    browser (`localStorage`) for their next visit.
  - `dark_mode()`: a `Signal<bool>`, `true` while the page is dark, for
    drawings from other crates that use colours of their own. The
    `chart_crates` example's poloto and plotters drawings now follow it.

#### Layout ([#2])

- `container`, `section`, `card`, `card_titled`, `expander`, `expander_open`.
- `columns` / `columns_weighted`, with the column count taken from the
  binding pattern: `let [left, right] = dapp.columns();`.
- `columns_n(n)`: equal columns as a `Vec`, for a count known only as the
  app runs, such as one column per region in the data. ([#37])
- `sidebar`: one per app, left of the page, above it on narrow screens.
- A nav bar across the top of every app, which stays in view while the page
  scrolls, with a button that turns the page light or dark and keeps the
  viewer's choice. `dapp.nav()` gives it: `title(..)` (fixed or following a
  Signal) and `theme_button()`; `visible(false)` hides either. An app opened
  with `?embed=true` starts with it hidden. ([#39])
- A menu in the nav bar: `dapp.nav().link(label, href)`, and
  `dropdown(label)` for a label that opens a list of links (a `NavDropdown`).
  A link to `#an-id` jumps to that part of the page, and picking a link closes
  its dropdown. Below 768px the menu folds behind a ☰ button. ([#40])
- Tabs: `let [chart, data] = dapp.tabs(["Chart", "Data"]);`, one panel shown
  at a time, with the tab count taken from the binding pattern. Each `Tab` is
  a container, with `select()` and `shown()` (a `Signal<bool>`). Arrow keys,
  Home and End move between the labels. `dapp.tabs_in_address(name, labels)`
  keeps the tab shown in the address (`?tab=release-notes`), and each tab the
  viewer picks is a step that Back undoes. ([#47])
- `Dapp::with` runs a block with a container as the target of `text!` and
  `dapp!`, the counterpart of Streamlit's `with` block. Containers nest to any
  depth.
- `visible(..)` on every component shows or hides it, from a `bool` or by
  following a `Signal<bool>`: `sidebar.container().visible(source.map(..))`.
  A hidden component keeps its state and takes no room; a hidden sidebar
  gives its width to the page, and a hidden column its share to the other
  columns. Calling it again replaces the previous condition. ([#25])
- Centering and widths ([#51]):
  - `centered()` on every component puts its text, and the component itself
    when it is narrower than its row, in the middle of the row. On a
    container it centers everything in it, while the container keeps its
    width.
  - `max_width(rem)` on every component: at most that wide, in the middle of
    its row, for a form or a login box.
  - `Container::middle()`: at least as tall as the window below the nav bar,
    with its content in the middle of that height.
  - `dapp.page_width(PageWidth::Narrow)`: a 46rem reading column, as
    Streamlit's default layout; `Full` is the whole window, as its
    `layout="wide"`; `Normal`, Pico's container, stays the default.
  - A button in a plain `container()` now has room below it, as it has
    everywhere else.
- `dapp.footer()`: one per app, below everything else, in small muted text.
  It is as wide as the page, stays beside the sidebar, sits at the bottom of
  the window on a short page, and starts hidden with `?embed=true` ([#63]).
- The labels of `button`, `card_titled`, `expander` and `expander_open`, and a
  chart's `title`, `x_label` and `y_label`, take a Signal to follow as well as
  a fixed text ([#63]).

#### Inputs and derived values ([#3])

- Typed inputs returning a `Field<T>`, bound both ways to a `Signal<T>`:
  `text_input` and `textarea` (`String`), `number` and `slider` (`f64`, with
  `min`/`max`/`step`), `integer` and `integer_slider` (`i64`, the same
  without decimals; [#22]), `checkbox` and `switch` (`bool`), and `select` and
  `radio` (the chosen option itself, for any `Display + Clone + PartialEq`
  type).
- `Signal::map` and `Signal::zip` derive values from inputs; `computed!`
  derives one from any number of signals.
- `Signal::distinct` follows a Signal only when its value really changes, so
  that setting the value it already has does not, for instance, fetch a URL
  again: `fetch_table(url.distinct())` ([#59]).
- `Signal::debounced(ms)` follows a Signal once it has settled: a value is
  passed on when no other has come for that long, so that a name is looked up
  when the typing stops, not at every letter ([#63]).
- `dapp.copy_button(label, text)`: a button that puts a text on the clipboard,
  as it is at that moment, and says "Copied!" for two seconds ([#63]).
- `computed!` also takes `name = expression` in its list, for a Signal that
  is not in a variable of its own, such as a field's `.value()`, mixed freely
  with plain names: `computed!(price, units = quantity.value() => ..)`. The
  expression runs once; a plain name is not moved. The README and the
  `inputs` example use it in place of nested `zip`s. ([#31])
- One trait, `IntoSignal<T>`, for every argument that can follow a Signal:
  each takes a fixed value or a Signal, by value or by reference. Numbers,
  booleans and characters, and Signals of them, can be shown as text (a
  metric's value, Markdown, SVG), and `Signal::display()` does the same for
  your own types. `Metric::delta` also takes whole numbers and Signals of
  them, such as an `integer` input's. ([#23])
- `disabled(..)` and `set_disabled(..)` on fields, and now on buttons, take
  a `bool` or a `Signal<bool>` to follow: `.disabled(agree.map(|ok| !ok))`.
  A plain `bool` works as before. ([#25])
- `button.clicks()`: a `Signal<u32>` counting the presses, from 0, for text
  and other components to follow. It goes up before the `pressed` callbacks
  run, so they see the new count; a disabled button does not count; setting
  the Signal starts again; clones of a button share it. The book, the docs
  and the examples use it instead of a counter Signal of their own. ([#31])
- `clone!(score, log => move || ..)` gives a callback clones of its own of
  what it lists, in place of a `let score_for_button = score.clone();` per
  handle. Like `computed!`, it takes `name = expression` too:
  `clone!(log, presses = add.clicks() => move || ..)`. A closure without
  `move` is pointed out with a message saying so. ([#33])
- `Signal::update(|v| ..)` and `Field::update(|v| ..)` change the value in
  place, from the current one, then notify as `set` does:
  `score.update(|s| *s += 1)`, `cart.update(|c| c.items.push(item))`. The
  book, the docs and the examples use both. ([#33])
- Inputs in the page's address: `field.in_address("region")` opens the field
  on `?region=North` and writes the address when it changes, so a copied link
  opens the app as it was shared. A value the field cannot show is ignored,
  and at its starting value the parameter is left out. `dapp.query_param(name)`
  gives the parameter as a `Signal<String>`, both ways. The address changes
  in place, with no history entry per change, and follows Back and Forward.
  The `data` example keeps its region and search in the address. ([#43])
- Suggestions as you type: `text_input("Crate").suggest(&names)` lists the
  best matches under the box, to pick with a click or with the arrow keys and
  Enter. Names that start with the text come first, shortest first, then
  names that contain it; ten at a time, with a note of how many more match,
  so a list of 180,000 names answers each key in a few milliseconds. The
  value stays the text in the box. The options can be a `Vec`, a slice, an
  array, or a Signal of a `Vec` that the list follows as it loads. ([#48])
- `dapp.multiselect("Compare", &names)` picks several options: a
  `MultiSelect<T>`, which works as a `Field<Vec<T>>`. The values picked show
  as chips that a click takes out; a box under them suggests more, leaving
  out those already picked. `in_address` keeps them as `?crates=serde,tokio`;
  commas in any parameter are now written as they are, not as `%2C`.
  The `inputs` example has suggestions on the name and a multi-select of
  extra toppings. ([#48])
- `match_as(|text| text.replace('_', "-"))`, after `suggest` or on a
  `multiselect`, matches spellings that mean the same: the function prepares
  every option and what is typed before the two are compared. The list still
  shows the options as they are, with the part that matched in bold. ([#62])
- A list of options, or any argument that takes a `Vec`, can also be given
  as a slice or an array: `&["a", "b"]`, `&names[..]`. ([#48])

#### Data ([#3], [#4])

- `DTable`, a small column-oriented table of typed cells, with `filter`,
  `sort_by`, `select`, `head`, row access by column name and column
  statistics. Carried over from [rustream], the first version of this
  project.
- Loading from CSV and TSV (`CsvOptions`: delimiter, headers, flexible rows,
  trimming, type inference) and from JSON (a list of records, an object of
  columns, or a list of rows), plus `DTable::from_ndarray`. Cargo features
  `csv`, `json` (on by default) and `ndarray`.
- `DTable::from_json_at(text, "/versions")` reads the table from one part of a
  larger JSON, as the answers of many web APIs have it ([#63]).
- `dapp.table` shows a `DTable` or follows a `Signal<DTable>`. Cell text is
  always escaped, numbers are right-aligned without floating-point noise, and
  long tables are capped with a note.
- Data that arrives while the app runs: `Loadable<T>` (`Idle`, `Loading`,
  `Ready`, `Failed`); `fetch_table` / `fetch_text`, which fetch again when a
  URL signal changes and never let a slow old response overwrite a newer one;
  `dapp.file_upload`, whose file stays in the browser; `parse_table`, which
  picks JSON, TSV or CSV from the file name or type; and `dapp.load_status`,
  a spinner while loading and an error notice with the reason on failure
  ([#31]).
- `when_ready!(crates, downloads => ..)`, `computed!` for loads: a value
  worked out once every source has arrived, as a `Signal<Loadable<_>>`
  that fails as soon as one source fails and loads again whenever one does,
  so one `load_status` covers them all. `Loadable::zip` combines two
  values by the same rules. ([#50])
- `fetch_tables` and `fetch_texts` take a list of URLs or requests, or a
  Signal of one, and give one `Loadable` for each, in the same order. When
  the list changes, only what is new to it is fetched: what stays keeps its
  answer. `Loadable::all` makes the answers one `Loadable`, to wait for them
  all or for one spinner and one error. ([#61])
- `Request`, for an API that wants more than a URL: `Request::post(url)` (or
  `get`, `put`, `patch`, `delete`) with `.header(name, value)`,
  `.json(&value)` (anything serde serializes; sets the `Content-Type`) or
  `.body(text)`. `fetch_table` and `fetch_text` take one, or a Signal of
  one, wherever they took a URL, which still works as a `GET`;
  `request.send().await` sends one and gives back the reply's text. Its
  `Debug` output leaves out header values and the body. ([#42], [#53])
- Tables to work with ([#46]):
  - every table sorts by a column when its header is clicked: numbers
    largest first, text A to Z, then the other way, then the data's own
    order, with missing values last; `Table::sort_by` starts it sorted;
  - `Table::search` adds a search box that keeps the rows with every word
    typed, in any column, and says how many match;
  - `Table::format` writes a column's numbers in a `Format`: `Compact`,
    `Decimals(n)`, `Percent(n)` or your own with `Format::with`;
  - `Table::link` makes a column's cells links, to `http:`, `https:`,
    `mailto:` or same-site addresses only;
  - `Table::row_clicked` and `Table::selected` follow the row clicked or
    picked with the keyboard, and mark it.
  - drawing, sorting and searching are quicker: the rows are written as
    one escaped string, whole numbers are written the quick way, and the
    text searched is built once per row. With 200,000 rows, a sort or a
    keystroke takes about 60 ms in Chromium, and the book's *How much data
    fits* gives the numbers ([#50]);
  - in debug builds, a `format`, `link` or `sort_by` for a column the data
    does not have is reported in the browser's console, with the columns
    there are, instead of doing nothing silently ([#57]);
  - `Table::page_size` shows a long table in pages, with Previous and Next
    buttons and a note of the rows shown. Searching and sorting cover every
    row and go back to the first page, and a row the app picks with
    `selected` is shown on its page ([#58]). It takes a number or a Signal
    to follow, so that a `select` can drive it ([#60]);
  - `Table::label` changes the header shown for a column and leaves its name
    alone, and `Table::format_numbers` writes the numbers of every column
    with no format of its own, for columns not known in advance ([#59]);
- Working with tables, each method giving a new table ([#49]):
  - `group_by(keys)`, by one column or several, then `count`, `sum`,
    `mean`, `median`, `min` or `max`, or several at once with
    `agg([Agg::…])`: `count`, `sum`, `mean`, `median`, `min`, `max`,
    `first`, `last`, `n_unique`, `std` and `quantile`, each renamed with
    `.named(…)`. Groups come in order of first appearance; `head(n)` keeps
    the first rows of each, `apply` runs a function on each, `tables` hands
    them over. `DTable::agg` sums up the whole table in one row;
  - `dates_to(column, Period::…)` rounds dates down to the start of their
    day, week (from Monday), month, quarter or year, written `2026-03-01`;
    `read_dates(column, format)` rewrites dates such as `03/05/2026` that
    way;
  - `fill_dates(column, Period::…)`, on the table or per group, adds a row
    for each period that has none, from the first date to the last, and
    `fill_dates_between` from and to dates of your own. The other columns
    are missing there, for `fill_missing` or `fill_forward` ([#62]);
  - `join`, `left_join` and `outer_join`, on one key or several, with a pair
    for keys named differently; a clashing name from the other table gets
    `_right`;
  - `pivot(index, columns, values)` turns a long table wide, adding up
    repeats; `pivot_with` takes another aggregate; `unpivot` turns it long
    again;
  - `with_window(name, Window::…)`, on the table or per group: `cum_sum`,
    `diff`, `pct_change`, `rolling_mean`, `rolling_sum`, `lag`, `rank` and
    `share`;
  - `with_column`, `rename`, `drop`, `distinct`, `drop_missing`,
    `fill_missing`, `fill_forward`, `tail`, `slice`, `append` (columns
    matched by name) and `describe`;
  - `sort_by` and `select` take several columns, as `&["region", "units"]`
    or a `Vec<String>`; `DColumn` gains `median`, `quantile`, `std`,
    `count`, `n_unique` and `value_counts`.
  The book has a new chapter, *Grouping, joining and reshaping*.

#### Charts ([#5], [#6], [#7])

- `line_chart`, `area_chart`, `bar_chart`, `scatter_chart` and `histogram`,
  drawn from a `DTable` or following a `Signal<DTable>`. They size themselves
  to their place on the page and follow the light or dark theme.
- Every chart has a legend, a read-out that follows the pointer or the arrow
  keys, and a *Show data* table, so no value is reachable only by hovering or
  by telling colours apart. Eight series colours in a fixed order, checked
  for colour-blind separation.
- Bar charts can be `stacked()` (negative values stack below zero) and turned
  on their side with `horizontal()`. Histograms count into tidy ranges, with
  `bins(n)` to ask for more or fewer.
- Dates on the x-axis are placed by time, with ticks on round moments. ISO
  dates, named months (`5 Mar 2026`), dotted day-first dates (`05.03.2026`)
  and time-zone offsets are read without a date library; `Chart::date_format`
  and `parse_date_with` read any other form. The `charts` example shows each
  ([#17]).
- The date axis is drawn in the offset the times on x share, and in UTC when
  they differ; `Chart::time_in_utc` and `Chart::time_offset("+05:30")` choose
  ([#22]).
- `Chart::series_by(column)`: one series per value of a column, for data with
  a row per x and per thing (downloads per day and crate). Charting a
  `Signal<DTable>` filtered to what was picked compares series chosen while
  the app runs. Rows sharing an x and a series are added together, numbers
  and dates on x are put in order, and a line passes over an x where its
  series has no row. Line, area, bar and scatter charts ([#44]). A series
  keeps its colour for as long as the chart shows it, whichever others come
  and go ([#63]).
- `Chart::series_order(names)`: with `series_by`, the series in an order of
  the app's own, a list or a Signal of one. Each name has its colour before it
  has any rows, so series that are fetched one by one get the same colours on
  every visit, whichever arrives first ([#64]).
- `Chart::log_y` and `Chart::log_x`: log scales, for numbers that span powers
  of ten. Ticks at 1, 2 and 5 in each power of ten, or at powers of ten when
  those are too many. Values at or below zero are left out, with a note that
  says how many; bars and areas grow from the bottom of the axis; histograms
  with `log_x` get ranges that are even on the log scale ([#45]).
- `Chart::format` writes a chart's values in a `Format`, on their axis, in the
  read-out and under "Show data"; `Chart::show_data(false)` leaves that table
  out, for a page that shows the same values some other way ([#59]).
- `dapp.metric`: a headline figure with an optional `delta()`, marked by an
  arrow and sign as well as colour, and `lower_is_better()` for costs.
  `format_compact` shortens large numbers (`12.9K`, `4.2M`).
- `dapp.svg` and `dapp.canvas` for your own drawings, both able to follow a
  signal; the `chart_crates` example uses them with poloto and plotters.

#### Markdown and LaTeX ([#6])

- `dapp.markdown` (tables, task lists, footnotes, strikethrough, and `$…$` /
  `$$…$$` math) and `dapp.latex`. Math is rendered as MathML, which browsers
  display natively, so the page needs no script, stylesheet or font. Cargo
  features `markdown` and `latex`, on by default.
- Safe by default: raw HTML in Markdown is shown as text, unsafe link
  addresses become `#`, and the MathML passes through an allowlist.
  `dapp.markdown_with_html` opts in to HTML for trusted text.
- `text!` gains `_md` and `_latex` specifiers, with or without a template and
  signal. They became the `markdown!` and `latex!` macros in [#27].

#### Lifetimes ([#10])

- Subscriptions now last as long as what uses them. A derived signal (`map`,
  `zip`, `computed!`, `fetch_*`) stops listening and is freed when nothing
  uses it; a component's links to signals and its event listeners end when
  its element leaves the page.
- `unmount()` and the new `Container::clear()` end them at once; removal by
  any other code is noticed too, and an element that is only moved keeps
  them.
- Building blocks for your own derived signals: `Signal::keep` makes a
  subscription last exactly as long as a signal, and `Signal::downgrade` gives
  a `WeakSignal` that does not keep it alive. `Signal::subscriber_count` is
  public, for tests.
- A component built but never put on the page keeps its bindings, since it
  may still be added; `unmount()` lets it go. In debug builds, the browser
  console warns about one still off the page after 10 seconds. ([#21])

#### Components are handles ([#29])

- Every component is `Clone`: `Container`, `Field`, `Button`, `Text`,
  `Table`, `Chart` and the rest. As with a Signal, a clone is another handle
  to the same component, not a copy, so a callback can keep one without an
  `Rc`. Dropping a handle leaves the component on the page; `unmount()`
  through any handle removes it.

#### The app, notices and errors ([#30])

- `#[dappr::main]` on a function `fn app(dapp: &Dapp)` makes it the app: the
  browser runs it when the page loads, with the page to fill. It takes the
  place of a `#[wasm_bindgen(start)]` function wrapping `dapp!`, and an app's
  crate needs no `wasm-bindgen` dependency of its own. A function of the
  wrong shape (async, generic, without the page, taking it by value,
  returning anything else) gets a message saying what to write.
- The app function may return `Result<(), E>` for any `E: Display`. `?`
  then works in it, and an `Err` is shown on the page as an error notice,
  below what the app had built. It is written with `{:#}`, so an
  `anyhow::Error` shows its whole chain of causes.
- A panic is reported instead of stopping the app silently. Before, the
  browser showed only `RuntimeError: unreachable`, and the page stayed as it
  was. `#[dappr::main]` now installs a panic hook, so a panic, while the app
  function runs or later in a callback, is written to the console with its
  message and place (``called `Option::unwrap()` on a `None` value
  (src/lib.rs:7:43)``), and shown once at the end of the page as an error
  notice. It works in release builds too, and adds about 1 KiB gzipped to
  an app. ([#55])
- Notices: `error`, `warning`, `info` and `success`, on the page and on every
  container. Each is a tinted box with a coloured edge and its own icon, in
  light and dark, showing fixed text or following a Signal, and returns a
  `Notice`. A screen reader hears the kind before the text, and an error at
  once. There are no notice macros: `error!` and `info!` are the logging
  crates' names.

#### Rounding off the API ([#53])

- Every public type prints with `{:?}`: a Signal as its value
  (`Signal(42)`), a component or field as its element
  (`Button { element: <button id="save"> }`), a row by column
  (`Row 0 {"city": Text("Rome"), ..}`).
- Number inputs take whole numbers where they took decimals:
  `dapp.slider("Opacity", 0, 1, 0.8)`, `dapp.number("Price", 10).min(0)`.
  A field's `set` and `with_value`, and a multi-select's `with_value`, take
  anything that converts: `.with_value("Ada")`.
- The charts take one y column as a plain string, as well as a list:
  `dapp.line_chart(&sales, "month", "revenue")`.
- `dappr::web_sys`, the `web-sys` Dappr is built on, for a canvas's drawing
  context or an event's raw event without a second dependency to keep in
  step.
- Text is also taken as `&&str`, what a loop over `&["a", "b"]` gives, and by
  reference from a `Cow`, `Rc`, `Arc` or `Box` of `str` ([#63]).

#### Project

- A CI workflow that checks formatting, runs the native and browser tests,
  and builds every example ([#1]). The browser tests run in headless Chrome
  and headless Firefox ([#16]).
- Examples: `layout`, `inputs`, `data`, `loading`, `charts`, `chart_crates`
  and `prose`, each with a `just example-*` recipe.
- CI treats clippy and rustdoc warnings as errors, and also checks `dappr`
  with no default features: lints, documentation, and the native tests.
  The test suite now compiles and passes with any set of features; tests
  that need one (CSV, JSON, Markdown, LaTeX) say so. ([#15])
- A wasm size report: `just sizes` builds every example as it ships and
  prints the size of its wasm, as built and gzipped. CI does the same and
  puts the table in the run's summary, on a pull request with the change
  from the base branch. ([#17])
- Crate metadata for crates.io: licence (MIT), repository, descriptions,
  keywords and categories. Each crate carries the licence text. ([#12])
- This changelog.
- The Dappr book, in `book/`: a guide with an example for every component,
  read with `just book`. A `dappr-book` workspace crate compiles every code
  example in it as a doc test (and runs those that can run), and checks that
  every link leads to a chapter, a heading or an image; CI also builds it with
  mdBook. ([#26])
- Ready for crates.io and docs.rs ([#32]):
  - docs.rs builds the documentation with every feature, and marks each item
    that needs one;
  - the oldest supported Rust, 1.85, is declared as `rust-version`; CI builds
    both crates with it, with the dependency versions that support it;
  - each package holds only what it needs (`include`), and `dappr-macros` has
    a README of its own;
  - the README is written for crates.io, with absolute links, and the
    contributor's part moves to `CONTRIBUTING.md`: tools, tests, the minimum
    Rust version and how a release is made;
  - `just release-check` packages both crates as crates.io will see them,
    builds each from its package, and builds the documentation as docs.rs
    does. CI runs the same on every pull request.
- The site, dappr.dev, in `site/` ([#34]): a front page with a small app
  running next to its whole source, every example live with a bar leading
  back to the site and to its source, and the book. `just site` builds it;
  a workflow builds it on pull requests that touch it, and deploys it to
  Cloudflare on a release tag or by hand.
- Benchmarks, in `bench/` ([#52]): the same app (a filter, a bar chart and a
  table over 10,000 to 200,000 crates) in Dappr, stlite, Streamlit, Shiny for
  Python and Dash, measured in the same browser for time to first use,
  reaction to a new filter, and memory. Every version is pinned. `just bench`
  runs them; the book's *How Dappr compares* has the results.

### Changed

- The public API is frozen: an app that builds with 0.1.0 builds with every
  later 0.1.x. The book's new appendix *What stays the same* says what that
  covers. `tests/api.rs` uses every public function with its exact types, and CI
  compares each pull request with the last release (`just api-check`). ([#65])
- [Crate Pulse](https://davidedelpapa.github.io/CratePulse/), a full app made
  with Dappr, is on the site's front page, in the README and in the book, whose
  new appendix *Rebuilding Crate Pulse* builds a small version of it from
  crates.io's own answers. ([#64])
- The examples, the README and the book start apps with `#[dappr::main]`,
  and the examples no longer depend on `wasm-bindgen`. `dapp!` stays, for code
  that is not handed the page. The `data` example and the book's complete app
  load their table with `?`. ([#30])
- **Breaking:** the `dappr-core` crate is merged into `dappr`. Its features
  (`csv`, `json`, `latex`, `markdown`, `ndarray`, `sanitize`) are now
  `dappr`'s, with the same names and defaults. The prelude exports the same
  names as before, so an app that imports only `dappr::prelude::*` needs no
  change. Other paths move: ([#11])

  | Before | After |
  |---|---|
  | `dappr_core::<module>::…` | `dappr::<module>::…` |
  | `dappr::layout::Container` | `dappr::app::layout::Container` (still in the prelude) |
  | `dappr::layout::SIDEBAR_ID` | `dappr::app::layout::SIDEBAR_ID` |
  | `dappr::data` (`Dapp`'s data methods) | `dappr::app::data`; `dappr::data` is now `DTable`, CSV/JSON and fetch |
  | `dappr::inputs`, `dappr::prose` | `dappr::app::inputs`, `dappr::app::prose` (impl blocks only) |
  | module names re-exported by the prelude (`charts`, `components`, …) | `dappr::<module>` |

- **Breaking:** the lifetime rules above change when a subscription ends. A
  derived signal lives while something holds a handle to it or is subscribed
  to it, and then stops updating; before, it lived for ever. `dom::on`
  returns a `Subscription` instead of leaking its closure. ([#10])
- **Breaking:** `TextSource`, `NumberSource`, `TableSource` and `UrlSource`
  are replaced by `IntoSignal<T>`. Calls need no change; code that names one
  of the traits does: ([#23])

  | Before | After |
  |---|---|
  | `impl TextSource`, `impl UrlSource` | `impl IntoSignal<String>` |
  | `impl NumberSource` | `impl IntoSignal<f64>` |
  | `impl TableSource` | `impl IntoSignal<DTable>` |
  | `.into_text_signal()`, `.into_number_signal()` | `.into_signal()` |

  A metric given a Signal of numbers now writes them as any text does
  (`12900`); it used to add thousands separators (`12,900`). For those, pass
  `total.map(|t| format_value(*t))`.
- **Breaking (`dappr-styles` only):** the crate is folded into
  `dappr-macros`, its only user, so Dappr is two crates: `dappr`, and
  `dappr-macros`, which `dappr` re-exports. An app depends on `dappr` alone
  and needs no change. The CSS functions (`scope_css`,
  `extract_class_names`, `minify_css`, `pico_css`, `dappr_css`) are no
  longer public, because a macro crate can export only macros ([#18]).
  `scan_dir`, `bundle`, `DiscoveredStyle` and the `StyleError` variants
  `Io`, `RustParse` and `Conflicts` were removed before that ([#14]).
- **Breaking:** the text API is one method per kind of text, each taking
  fixed text or a Signal, with a macro of the same name. Text following a
  Signal shows its current value at once; before, it showed an initial text
  (or nothing) until the Signal first changed, and the initial-text argument
  is gone. ([#27])

  | Before | After |
  |---|---|
  | `title_static("…")`, `h1_static` | `title("…")` |
  | `subtitle_static` (a `<div>`) | `subtitle("…")` (a muted `<p>`) |
  | `h2_static`, `part_static` | `header("…")` |
  | `h3_static` … `h5_static`, `chapter_static`, `paragraph_static`, `subparagraph_static` | `subheader("…")` |
  | `p_static`, `div_static`, `text_static` | `text("…")` |
  | `date_static` | `caption("…")` |
  | `p("Total: {}", total, Some("…"))`, and the same for every kind | `text(live!("Total: {}", total))` |
  | `html_static`, `sanitized_html_static` | `html`, `sanitized_html` |
  | `html(template, signal, initial)` | `html(live!(template, signal))` |
  | `sanitized_html(template, signal, initial, level)` | `sanitized_html(live!(template, signal), level)` |
  | `text!("…", _title)`, `_subtitle`, `_h2`, `_h3`, `_p` and the other specifiers | `title!("…")`, `subtitle!`, `header!`, `subheader!`, `text!`, `caption!` |
  | `text!("…", _md)`, `text!("…", _latex)` | `markdown!("…")`, `latex!("…")` |
  | `text!("…", _html)` | `dapp.html("…")` |
  | `text!("Hi, {}!", name, "Hi!")` | `text!("Hi, {}!", name)` |
  | `component.bind_signal(signal, template, initial)` | `component.bind_text(live!(template, signal))` |
  | `Text::p(..)`, `TextStatic::h1(..)` and the other constructors, `RawHtmlStatic` | the `Dapp` methods; `Text`, `RawHtml` |
  | `dapp.input(placeholder)`, `SimpleInput` and its `.text()` | `dapp.text_input(label)` and its `.value()` |

  A string literal given alone to a text macro is now a template, as in
  `println!`: `text!("{{}}")` shows `{}`.
- **Breaking:** `container.clone()` gives a `Container`. It used to give the
  `Dapp` the container dereferences to, which can add the same things but
  lacks the `Component` methods. A variable, field or argument typed `Dapp`
  that was given one takes `(*container).clone()`, or becomes a `Container`.
  ([#29])
- **Breaking:** `Button::get_signal()`, a `Signal<bool>` that became `true`
  on the first press and stayed so, is replaced by `clicks()`. ([#31])

  | Before | After |
  |---|---|
  | `button.get_signal()` | `button.clicks().map(\|count\| *count > 0)` |

- `dapp.load_status` shows a failure as an error notice, the box and icon of
  `dapp.error`, instead of a line of red text; a screen reader now announces
  it at once. "Loading…" and the spinner are unchanged. The
  `dappr-load-failed` CSS class is gone: style `.dappr-load-status.dappr-notice`
  instead. ([#31])
- Columns are laid out with flexbox instead of a grid, so a hidden column
  leaves no gap. They look the same; each column's share of the width is
  now its `--dappr-weight` CSS property, replacing the row's
  `--dappr-columns`. ([#25])
- The source is reorganised by topic: `app/mod.rs` into `text`, `inputs`,
  `data`, `layout` and `prose` ([#11]), and `charts/mod.rs` into `render`,
  `bars`, `scale`, `dates`, `histogram` and `format` ([#13]). No public path
  changes.

- **Breaking:** a listener added with `add_event_listener` gets Dappr's
  `Event` instead of a `web_sys::Event`. It reads the key (`key`, `code`),
  the keys held (`ctrl`, `shift`, `alt`, `meta`), where the pointer was in
  the component (`x`, `y`), the mouse button (`button`, a `MouseButton`) and
  what the field the event came from holds (`value`), with no cast and no
  `web-sys` dependency. `prevent_default` and `stop_propagation` work as
  before, and `raw()` gives the browser's event. A callback that ignores the
  event (`|_| …`) needs no change. A new example, `events`, pins cafés and
  libraries on a map with the mouse and the keyboard. ([#35])

  | Before | After |
  |---|---|
  | `move \|event: web_sys::Event\| …` | `move \|event: Event\| …` (`Event` is in the prelude) |
  | `event.dyn_ref::<KeyboardEvent>()`, then `.key()` | `event.key()` |
  | `event.dyn_ref::<MouseEvent>()`, then `.client_x()` | `event.x()`, from the component's left edge |
  | `event.prevent_default()` | the same |
  | any other `web_sys::Event` method | `event.raw().…` |

- **Breaking:** `DTable::sum_by` is replaced by `group_by`, which sums up in
  other ways too. ([#49])

  | Before | After |
  |---|---|
  | `orders.sum_by("region", &["units"])` | `orders.group_by("region").sum("units")` |
  | `orders.sum_by("region", &["units", "revenue"])` | `orders.group_by("region").sum(&["units", "revenue"])` |

- **Breaking:** the review of the whole API before 0.1.0 renames a few
  things and closes off what was public by accident. ([#53])

  | Before | After |
  |---|---|
  | `component.get_element()` | `component.element()` |
  | `component.id("save")` | `component.set_id("save")` (it clashed with `Canvas::id()`, which gives the canvas's id) |
  | `column.title()`, `column.set_title(..)` (a `DColumn`) | `column.name()`, `column.set_name(..)` |
  | `get_text(request).await`, failing with a `String` | `request.send().await`, failing with `DataError::Fetch` |
  | the `sanitizehtml` feature | `sanitize` |
  | `Cell::Text(String)`: `Cell::Text(name)` | `Cell::Text(Rc<str>)`: `Cell::from(name)`; `as_str()` and `row.text(..)` as before. Copies of a table share their text, so copying or filtering one is about twice as fast |
  | a `match` on `Cell`, `DataError`, `Sanitize`, `Period` or `PageWidth` | the same, with a `_ =>` arm: they can gain variants in a 0.1.x release |
  | `Button::new(..)`, `Table::new(..)`, `Field::text(..)` and the other standalone constructors | `dapp.button(..)`, `dapp.table(..)`, `dapp.text_input(..)`: nothing could put a component built on its own on the page. The constructors are hidden from the documentation |
  | `dappr::charts::{ChartKind, ChartSpec, Layout, Plot, render, histogram_table, escape, MAX_SERIES}` | internal; `format_value`, `format_compact` and `parse_date` stay. `ChartKind` and `ChartSpec` leave the prelude |
  | `dappr::framework::dom` | hidden from the documentation: it is Dappr's own plumbing |
  | `signal.update_after_delay(value, ms)`, `ms` an `i32` | `signal.set_after_delay(value, ms)`, `ms` a `u32`: it sets a value, as `set` does, while `update` takes a closure |

- **Breaking:** `Theme` is `#[non_exhaustive]`, as `Cell`, `Period` and
  `PageWidth` are, so that another theme can come in a 0.1.x release. ([#63])

  | Before | After |
  |---|---|
  | a `match` on `Theme` | the same, with a `_ =>` arm |

- **Breaking:** `DTable::from_ndarray` takes the arrays of `ndarray` 0.17, the
  current version. An app that used 0.17 could not pass it an array: to Rust,
  each version's arrays are a different type. ([#65])

  | Before | After |
  |---|---|
  | `ndarray = "0.16"` in an app that uses `from_ndarray` | `ndarray = "0.17"` |

- Dappr, its macros, the examples and the book are written in Rust 2024.
  Editions are chosen per crate, so apps on any edition use Dappr as before,
  and the oldest Rust supported stays 1.85. The book's *Getting started*
  shows `edition = "2024"`, what `cargo new` writes today. ([#54])

### Fixed

- Buttons and inputs stopped responding right after creation, because
  `Subscription::detach()` dropped the closure behind their DOM listeners.
  ([#1])
- A callback that subscribed, unsubscribed, or set a signal again panicked,
  because `Signal::set` and `Dispatcher::dispatch` held a borrow while running
  callbacks. ([#1])
- `dapp!` and `text!` failed unless the caller imported the prelude at its
  crate root; they now use `$crate` paths. ([#1])
- A slider with a fractional start or range was moved to a whole number by
  the browser while its value said otherwise. ([#5])
- `dappr::data::fetch` could not be reached, because `dappr`'s own `data`
  module hid `dappr-core`'s. ([#11])
- `sanitize_html` was compiled even without the `sanitize` feature.
  ([#11])
- Chart axis labels at the edge of the drawing were cut off; they are pulled
  inside. ([#6])
- Buttons outside forms now have the same spacing below them as inputs.
  ([#4])
- A heading right after a field, a button or a chart sat as close to it as
  to its own section. It now gets the room above it that Pico gives a
  heading after a paragraph, so it starts a group. ([#28])
- The API documentation had 19 broken links. A module documented both on its
  `mod` line and in its own file had its links resolved from the parent
  module; each module is now documented in one place. The `dom` module's
  summary described the wrong module. ([#15])
- Examples no longer link a missing `static/styles.min.css`; `examples/html`
  gains its missing `index.html` and feature. ([#1])
- `fetch_table` read a web page as a one-column table. A wrong address often
  gets one, because static hosts and development servers answer with the
  site's own page; it now fails with "sent a web page, not data". Data that a
  server labels as HTML by mistake still loads. ([#19])
- Display equations in Markdown showed a vertical scrollbar and could lose
  the top of a superscript, and those from `dapp.latex` lost a few pixels at
  the bottom. Both now leave room for their glyphs. ([#19])
- With `sanitize` on, an app that showed HTML without sanitizing it
  (`dapp.html`, `dapp.html_static`) still carried the whole sanitizer, up to
  about 550 KiB gzipped. Only an app that sanitizes carries it now. ([#19])
- A chart's read-out keyed every value with a line, even for the dots of a
  scatter chart or for bars. Its keys now match the legend's: a dot, a
  block, or a line. ([#20])
- A scatter chart whose largest value was a round number ended its axis on
  that value, so the dot sat on the top edge, cut in half. The axis now
  leaves a little room past the extremes, without crossing zero. ([#20])
- A histogram's count axis could step by 2.5 (0, 2.5, 5…), with ticks
  between two counts. Its steps are now whole numbers. ([#20])
- A histogram with `.y_label("Orders")` still called its counts "rows" in
  the read-out and the "Show data" table. They now take the y label's
  name. ([#20])
- Years on a chart's x-axis were written `2,024`, with ticks at `2,024.5`
  when there were only a few. Whole numbers from 1000 to 2999 are now read as
  years: `2024`, with no tick between two of them. A line chart of a single
  number on x now labels it. ([#60])
- `format_compact` kept two decimals below 10,000, so a metric could read
  `15.2K`, then `5,168.6` once filtered. Figures from 1,000 are now whole
  (`5,169`), from 100 they keep one decimal, and below that two. ([#20])
- In Markdown, the full stop or comma after an inline equation could wrap
  onto a line of its own. It now stays with the equation. ([#20])

- Editing only the CSS file of a `style_file!` did not rebuild the app, so
  the page kept the old styles, with `trunk serve` too: Cargo did not know
  the macro read the file. It now does. ([#36])
- A class named like a Rust keyword, such as `.box` or `.type`, made `style!`
  and `style_file!` fail to compile. Its constant is now a raw name
  (`scope::r#box`); `self`, `Self`, `super` and `crate` get an underscore
  after them (`scope::self_`). ([#36])
- A class that `style!` or `style_file!` CSS named only inside `:is(..)`,
  `:where(..)`, `:not(..)`, `:has(..)` or `:nth-child(.. of ..)`, or only in
  an `@container`, `@layer`, `@scope` or `@starting-style` block, got no
  constant, though the CSS itself was scoped. It now gets one. ([#41])

### Removed

- The root `Build.rs`, never run by Cargo, and the unused bundler code in
  `dappr-macros`. ([#1])
- `dappr-styles`' `build.rs` route (`scan_dir`, `bundle`), which nothing used
  since CSS is added at runtime, and with it the crate's `syn` dependency.
  ([#14])
- The unused `gloo-events` dependency. ([#11])
- `dapp.input` and `SimpleInput`, the unlabelled text box from before typed
  inputs: `text_input` replaces them (see *Changed*). ([#27])
- `Button::get_signal`: `clicks()` replaces it (see *Changed*). ([#31])
- The `push`, `push-macros` and `push-all` recipes from the justfile: they
  pushed version bumps straight to `main`, skipping pull requests and CI, and
  published nothing. A release now bumps the versions in a pull request,
  merges it once CI passes, and publishes from `main`, `dappr-macros` first;
  `CONTRIBUTING.md` has the steps. ([#14], [#18], [#32])

[rustream]: https://codeberg.org/davidedelpapa/rustream
[Unreleased]: https://github.com/davidedelpapa/dappr/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/davidedelpapa/dappr/releases/tag/v0.1.0
[#1]: https://github.com/davidedelpapa/dappr/pull/1
[#2]: https://github.com/davidedelpapa/dappr/pull/2
[#3]: https://github.com/davidedelpapa/dappr/pull/3
[#4]: https://github.com/davidedelpapa/dappr/pull/4
[#5]: https://github.com/davidedelpapa/dappr/pull/5
[#6]: https://github.com/davidedelpapa/dappr/pull/6
[#7]: https://github.com/davidedelpapa/dappr/pull/7
[#10]: https://github.com/davidedelpapa/dappr/pull/10
[#11]: https://github.com/davidedelpapa/dappr/pull/11
[#12]: https://github.com/davidedelpapa/dappr/pull/12
[#13]: https://github.com/davidedelpapa/dappr/pull/13
[#14]: https://github.com/davidedelpapa/dappr/pull/14
[#15]: https://github.com/davidedelpapa/dappr/pull/15
[#16]: https://github.com/davidedelpapa/dappr/pull/16
[#17]: https://github.com/davidedelpapa/dappr/pull/17
[#18]: https://github.com/davidedelpapa/dappr/pull/18
[#19]: https://github.com/davidedelpapa/dappr/pull/19
[#20]: https://github.com/davidedelpapa/dappr/pull/20
[#21]: https://github.com/davidedelpapa/dappr/pull/21
[#22]: https://github.com/davidedelpapa/dappr/pull/22
[#23]: https://github.com/davidedelpapa/dappr/pull/23
[#25]: https://github.com/davidedelpapa/dappr/pull/25
[#26]: https://github.com/davidedelpapa/dappr/pull/26
[#27]: https://github.com/davidedelpapa/dappr/pull/27
[#28]: https://github.com/davidedelpapa/dappr/pull/28
[#29]: https://github.com/davidedelpapa/dappr/pull/29
[#30]: https://github.com/davidedelpapa/dappr/pull/30
[#31]: https://github.com/davidedelpapa/dappr/pull/31
[#32]: https://github.com/davidedelpapa/dappr/pull/32
[#33]: https://github.com/davidedelpapa/dappr/pull/33
[#34]: https://github.com/davidedelpapa/dappr/pull/34
[#35]: https://github.com/davidedelpapa/dappr/pull/35
[#36]: https://github.com/davidedelpapa/dappr/pull/36
[#37]: https://github.com/davidedelpapa/dappr/pull/37
[#38]: https://github.com/davidedelpapa/dappr/pull/38
[#39]: https://github.com/davidedelpapa/dappr/pull/39
[#40]: https://github.com/davidedelpapa/dappr/pull/40
[#41]: https://github.com/davidedelpapa/dappr/pull/41
[#42]: https://github.com/davidedelpapa/dappr/pull/42
[#43]: https://github.com/davidedelpapa/dappr/pull/43
[#44]: https://github.com/davidedelpapa/dappr/pull/44
[#45]: https://github.com/davidedelpapa/dappr/pull/45
[#46]: https://github.com/davidedelpapa/dappr/pull/46
[#47]: https://github.com/davidedelpapa/dappr/pull/47
[#48]: https://github.com/davidedelpapa/dappr/pull/48
[#49]: https://github.com/davidedelpapa/dappr/pull/49
[#50]: https://github.com/davidedelpapa/dappr/pull/50
[#51]: https://github.com/davidedelpapa/dappr/pull/51
[#52]: https://github.com/davidedelpapa/dappr/pull/52
[#53]: https://github.com/davidedelpapa/dappr/pull/53
[#54]: https://github.com/davidedelpapa/dappr/pull/54
[#55]: https://github.com/davidedelpapa/dappr/pull/55
[#57]: https://github.com/davidedelpapa/dappr/pull/57
[#58]: https://github.com/davidedelpapa/dappr/pull/58
[#59]: https://github.com/davidedelpapa/dappr/pull/59
[#60]: https://github.com/davidedelpapa/dappr/pull/60
[#61]: https://github.com/davidedelpapa/dappr/pull/61
[#62]: https://github.com/davidedelpapa/dappr/pull/62
[#63]: https://github.com/davidedelpapa/dappr/pull/63
[#64]: https://github.com/davidedelpapa/dappr/pull/64
[#65]: https://github.com/davidedelpapa/dappr/pull/65

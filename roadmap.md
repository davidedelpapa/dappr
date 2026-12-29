# Tentative Roadmap

Feb. 09, 2025 -- Davide Del Papa

Updated Nov. 2026. Items marked *(rustream)* existed in the first version of
this idea, [rustream](https://codeberg.org/davidedelpapa/rustream) (built on
Yew). Ideas parked for later, including the rustream items not yet brought
over, are in `backburner.md`.

## Features to implement

Basic Elements to set up a page:

Layouts:

- Containers -- OK (`container`, `with`)

- Sectioning -- OK (`section`, `sidebar`)

- Simple Grid -- OK (`columns`, `columns_weighted`)

- Centering and widths -- OK (`centered()` on any component or container,
  `max_width(rem)` for a narrower centered column, `Container::middle()` for
  a welcome screen, `page_width(PageWidth::Narrow | Full)` for the page)

Content

- Typography -- OK (`title`, `subtitle`, `header`, `subheader`, `text`, `caption`, each with a macro of the same name)

- Notices -- OK (`error`, `warning`, `info`, `success`; an `Err` from the `#[dappr::main]` function is shown as one)

- Links -- OK (`link`, on a line of its own; in a sentence with `markdown`, in
  a table with `.link()`, in the nav bar with `nav().link()`)

- Buttons (outside forms) -- OK (`button`, with `pressed`, `clicks` and `disabled`; spaced like inputs, with no `<form>` around them; `copy_button` puts a text on the clipboard)

- Tables -- OK (`dapp.table`, static or from a `Signal<DTable>`)
  - sorting by header, search, formats per column, links in cells and
    clickable rows -- OK (`.sort_by()`, `.search()`, `.format()`, `.link()`,
    `.row_clicked()`, `.selected()`)
  - pages for long tables -- OK (`.page_size()`, a number or a Signal)
  - headers of your own, and one format for every number column -- OK
    (`.label()`, `.format_numbers()`)

- Toc, built automatically from the page's titles and headers *(rustream: `<Page>` + `<Toc>`)*

Components:

- Accordion -- OK (`expander`)

- Card -- OK (`card`, `card_titled`)

- Dropdown

- Groups

- Modals

- Nav and menus *(rustream: sticky, collapsible `<NavBar>` with `<Logo>` and `<NavMenu>`)*
  - Nav bar -- OK (`nav`: on every page, staying in view, with an optional
    `title` and the light/dark button; hidden with `?embed=true`)
  - Menu in the nav bar -- OK (`link`, and `dropdown` one level deep; folds
    behind a ☰ button below 768px)

- Footer -- OK (`footer`: one per app, as wide as the page and beside the
  sidebar, at the bottom of the window on a short page)

- Light and dark -- OK (`set_theme`, `theme_switch`, `dark_mode`, and the nav
  bar's button)

- Tabs -- OK (`tabs`, one `Tab` container per label, with `select` and
  `shown`; `tabs_in_address` keeps the tab shown in the address, as Crate
  Pulse's crate page does). A segmented look is in `backburner.md`

- Bars (Progress bar)

- Tooltip

- Badges

Forms

- Inputs and textareas -- OK (`text_input`, `textarea`, `number`)

- Select -- OK (`select`)

- Suggestions and multi-select -- OK (`suggest` on a text input, and
  `multiselect` with chips; both quick over Crate Pulse's 180,000 crate
  names; `match_as` for spellings that mean the same). Fuzzy matching is in
  `backburner.md`

- Inputs in the address -- OK (`in_address`, `query_param`: a link opens the
  app on the choices it was shared with; Crate Pulse's link per crate)

- Checkboxes -- OK (`checkbox`)

- Radios -- OK (`radio`)

- Switch -- OK (`switch`)

- Ranges -- OK (`slider`)

- Use of componnts outside of forms

- File upload (load a CSV or JSON picked by the user) -- OK (`file_upload`)

Reactivity

- Derived values -- OK (`Signal::map`, `Signal::zip`, `computed!`)

- Text from a template that follows Signals -- OK (`live!`)

- Subscriptions tied to a component's lifetime -- OK: what a component
  needs lasts while it is on the page (`unmount`, `clear`), and derived
  signals are freed when unused

Data types

- RawHtml -- OK

- RawSvg -- OK (`dapp.svg`) *(rustream)*

- Canvas -- OK (`dapp.canvas`, `Canvas::draw_on`) *(rustream: `<Canvas>` + `<CanvasElement>`)*

- Markdown -- OK (`dapp.markdown`, `markdown!`; safe by default) *(rustream: via `pulldown-cmark`)*

- LaTeX -- OK (`dapp.latex`, `latex!`, math in Markdown), as MathML via `pulldown-latex` instead of KaTeX. Still to do: an optional bundled math font, for machines that have none *(rustream: via `katex`)*

- Csv (Tsv, etc) -- OK (`DTable::from_csv`, `from_tsv`, `CsvOptions`) *(rustream: delimiter / headers / flexible / trim options)*

- Json -- OK for tables (`DTable::from_json`); a pretty-printed JSON view is still to do *(rustream: `<ViewJson>`)*

- DTable (With support for ndarrays) -- OK (`ndarray` feature) *(rustream: `DTable` / `DColumn`)*

- Working with tables -- OK (`group_by` with `Agg` aggregates, `dates_to`
  for weeks and months, `fill_dates` for those with no rows, `join` / `left_join` / `outer_join`, `pivot` /
  `unpivot`, `with_window` for running totals and moving averages,
  `with_column`, `fill_missing`, `append`, `describe`...: the counts per
  crate, weekly downloads and growth Crate Pulse shows)

- Table view of a DTable -- OK *(rustream: `<ViewTable>`, `<ViewCsv>`)*

- Maps: georeferenced data on a map, through Leaflet (tiles, points,
  areas, and the analysis that goes with them). The `events` example's pins
  on a drawn town are the first step: on a real map they become points with
  a latitude and a longitude.

- Charts
  - built-in charts from a DTable -- OK (`line_chart`, `area_chart`,
    `bar_chart` with `.stacked()` and `.horizontal()`, `scatter_chart`,
    `histogram`), with a time axis for dates (`.date_format()` for forms
    that could be misread)
  - one series per value of a column -- OK (`.series_by()`: comparing what
    was picked while the app runs, as Crate Pulse compares crates)
  - log scales -- OK (`.log_y()` and `.log_x()`, for numbers that span
    powers of ten, such as downloads per crate)
  - number formats, and leaving out "Show data" -- OK (`.format()`,
    `.show_data(false)`)
  - a headline figure -- OK (`metric`, with `.delta()`)
  - integrate existing Rust chart crates -- OK, see `examples/chart_crates`
    *(rustream: `poloto` through RawSvg, `plotters` through Canvas)*
  - mermaid

- REST APIs (fetch) -- OK (`fetch_table`, `fetch_text`, refetch on a URL or `Request` signal; `Request` with any method, headers, and a JSON or text body)
  - a list of URLs that changes -- OK (`fetch_tables`, `fetch_texts`, which
    fetch only what is new to the list; `Loadable::all`)

- Waiting for several loads -- OK (`when_ready!`, one `Signal<Loadable<_>>`
  from several, as Crate Pulse joins the crate list to a crate's downloads)

- Large tables -- measured (10,000 to 200,000 rows: reading, grouping,
  drawing, sorting, searching, memory; the book's "How much data fits"), and
  the table's drawing and search made quicker

Packaging

- One Cargo feature per heavy component (csv, json, markdown, latex, ...) --
  started (`csv`, `json`, `markdown`, `latex`, `ndarray`, `sanitize`), so
  apps only pay in wasm size for what they use *(rustream; its README notes
  3-4 MB wasm files as the problem this addresses)*

- Benchmarks against the Python data-app frameworks -- OK (`bench/`: the
  same app in Dappr, stlite, Streamlit, Shiny and Dash; time to first use,
  reaction, memory; the book's "How Dappr compares")

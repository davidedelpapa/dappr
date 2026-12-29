# Quick reference

## The app

`#[dappr::main]` on `fn app(dapp: &Dapp)` makes it the app, run when the page
loads. It returns nothing, or a `Result<(), E>` with `E: Display`: an `Err`
is shown as an error notice. In code not handed the page,
`dapp!(dapp, { .. })` names the current container.

Every method below is available on the page (`dapp`) and on every container.

## Text

Each takes fixed text, or a Signal to follow.

| Method | Adds |
|---|---|
| `title`, `subtitle` | the page title, and a muted line under it |
| `header`, `subheader` | headings (`<h2>`, `<h3>`) |
| `text`, `caption` | a paragraph; small, muted text |
| `link(label, address)` | a link on a line of its own |
| `markdown`, `markdown_with_html` | Markdown |
| `latex` | an equation |
| `html`, `sanitized_html(html, level)` | raw HTML; HTML sanitized first |

Macros of the same name, `title!` to `caption!`, `markdown!` and `latex!`,
write to the current container. They read their text as `println!` does:
`text!("Hello, {}!", name)`. `live!("{} items", count)` writes a
`Signal<String>` from a template, kept up to date.

## Notices

`error`, `warning`, `info`, `success`: a coloured box with an icon, showing
fixed text or a Signal. Each returns a `Notice`; there are no notice macros.

## Inputs (each returns a `Field<T>`)

| Method | Value |
|---|---|
| `text_input(label)`, `textarea(label)` | `String` |
| `number(label, start)` | `f64` (whole numbers are fine to give: `number("Age", 30)`) |
| `slider(label, min, max, start)` | `f64` |
| `integer(label, start)` | `i64` |
| `integer_slider(label, min, max, start)` | `i64` |
| `checkbox(label, start)`, `switch(label, start)` | `bool` |
| `select(label, &options)`, `radio(label, &options)` | the option (`&str` for string options) |
| `multiselect(label, &options)` | a `MultiSelect<T>`, a field of `Vec<T>`: the options picked, as chips; `.placeholder(..)`, `.match_as(f)`, `.in_address(name)` as `?name=a,b` |
| `file_upload(label)` | `Option<UploadedFile>` |
| `button(label)` | a `Button`: `.pressed(..)`, `.clicks()` (a `Signal<u32>`), `.disabled(..)`; the label is text or a Signal |
| `copy_button(label, text)` | a `Button` that puts the text on the clipboard |

`Field` methods: `value()`, `get()`, `set(v)`, `update(|v| ..)`, `with_value(v)`,
`disabled(..)`, `set_disabled(..)` (a `bool` or a `Signal<bool>`), `in_address(name)`
(kept in the page's address as `?name=value`), `control()`; plus `placeholder`, `rows`,
`min`, `max`, `step`, `accept`, `table()` where they apply, and `suggest(&options)` on a
text input (suggestions as you type, from a list or a `Signal` of one), with `match_as(f)`
after it for spellings that mean the same. The address itself:
`dapp.query_param(name)`, a `Signal<String>` both ways.

## Layout (each returns a `Container`)

`container()`, `section()`, `columns::<N>()`, `columns_weighted([..])`,
`columns_n(n)` (a `Vec`), `card()`, `card_titled(title)`, `expander(label)`,
`expander_open(label)`, `sidebar()`, `footer()`; titles and labels are text or
a Signal. Tabs: `tabs([labels])` and
`tabs_in_address(name, [labels])`, one `Tab` per label: a container, with
`select()` and `shown()` (a `Signal<bool>`). The bar at the top: `nav()` (a `Nav`),
with `title(..)`, `link(label, href)`, `dropdown(label)` (a `NavDropdown`,
with `link`) and `theme_button()`. On a container: `with(|c| ..)`,
`clear()`, `unmount()`, `middle()` (as tall as the window, its content in
the middle). On any component, containers included: `visible(..)`, a `bool`
or a `Signal<bool>`; `centered()`; `max_width(rem)`; `set_id(..)`,
`add_class(..)`, `element()` (its HTML element). Every component, field and
Signal prints with `{:?}`. For the page:
`page_width(PageWidth::Narrow | Normal | Full)`. Every component is `Clone`: a
clone is another handle to the same component.

## Data

| Method | Shows |
|---|---|
| `table(source)` | a table, sorted by clicking a header; `.page_size(n)` (or a Signal), `.max_rows(n)`, `.sort_by(column, desc)`, `.search()`, `.label(column, text)`, `.format(column, Format::…)`, `.format_numbers(Format::…)`, `.link(column, \|row\| …)`, `.row_clicked(\|row\| …)`, `.selected()` |
| `line_chart`, `area_chart`, `bar_chart`, `scatter_chart` `(source, x, y)` | charts; `y` is a column, `"y"`, or several, `&["a", "b"]` |
| `histogram(source, column)` | a histogram; `.bins(n)` |
| `metric(label, value)` | a headline figure; `.delta(change, suffix)`, `.lower_is_better()` |
| `load_status(&signal)` | a spinner while loading; an error notice if it fails |
| `svg(text)`, `canvas(w, h)` | your own drawing |

Chart options: `title`, `x_label`, `y_label` (text or a Signal), `height`, `stacked`,
`horizontal`, `bins`, `date_format`, `time_in_utc`, `time_offset`,
`series_by` (one series per value of a column), `series_order` (the order they
come in), `log_y` and `log_x` (log scales), `format(Format::…)` (how the
values are written), `show_data(false)` (no "Show data" table).

`source` is a `DTable`, a `Signal<DTable>`, or a `Signal<Loadable<DTable>>`
(each also by reference).

## `DTable`

Build: `with_columns`, `push_row`, `push_column`, `from_csv`, `from_tsv`,
`from_json`, `from_json_at(text, "/path")`, `from_ndarray`, `CsvOptions`.
Read: `n_rows`, `n_cols`, `headers`, `get`, `row`, `rows`, `column`.
Reshape (each a new table): `filter`, `sort_by`, `select`, `head`, `tail`,
`slice`, `with_column`, `rename`, `drop`, `distinct`, `drop_missing`,
`fill_missing`, `fill_forward`, `append`, `titled`.
Sum up: `group_by(keys)` then `count`, `sum`, `mean`, `median`, `min`, `max`,
`agg([Agg::…])`, `head(n)`, `apply`, `with_window`; `agg` on the whole table;
`describe`.
Dates: `dates_to(column, Period::…)`, `read_dates(column, format)`; rows for
the periods that have none with `fill_dates(column, Period::…)` or
`fill_dates_between(column, Period::…, from, to)`, on a table or a grouping.
Join: `join`, `left_join`, `outer_join`. Long and wide: `pivot`,
`pivot_with`, `unpivot`. Running values: `with_window(name, Window::…)`.
Columns (`DColumn`, with `name()`): `sum`, `mean`, `median`, `quantile`, `std`, `min`, `max`, `count`,
`n_unique`, `unique`, `value_counts`, `numbers`.
Rows: `number`, `text`, `bool`, `get`, `cells`.

## Signals

`Signal::new`, `get`, `set`, `update(|v| ..)`, `map`, `zip`, `distinct`
(passes on only real changes), `debounced(ms)` (passes on a value after a
pause), `subscribe`
(→ `Subscription`: keep it or `.detach()`), `set_after_delay`,
`subscriber_count`,
`computed!(a, b => expr)` (or `computed!(a, n = field.value() => expr)`),
`live!("template", a, b)`.
Callbacks: `clone!(a, b => move || ..)` (or `clone!(a, n = button.clicks() => move || ..)`)
gives the closure clones of its own.
Loading: `fetch_table(url)`, `fetch_text(url)` → `Signal<Loadable<..>>`;
`fetch_tables(urls)`, `fetch_texts(urls)` → `Signal<Vec<Loadable<..>>>`, one
per URL, fetching only what is new to the list; `Loadable::all(&answers)` makes
them one. In place of a URL, a `Request`: `Request::post(url)` (or `get`,
`put`, `patch`, `delete`) with `.header(name, value)`, `.json(&value)` or
`.body(text)`; in your own `async` code, `request.send().await` gives the
answer's text or a `DataError::Fetch`. Several at once:
`when_ready!(a, b => expr)` → `Signal<Loadable<..>>`, ready when all are;
`loadable.zip(&other)`.

## Other

`dapp.style(css)`, `style!`, `style_file!`; `set_theme(theme)` (a `Theme`,
or a Signal of one), `theme_switch(label)` (a `Field<bool>`), `dark_mode()`
(a `Signal<bool>`); `format_value`, `format_compact`; `parse_date`,
`parse_date_with`.

# Tables of data

`DTable` is Dappr's table: named columns of cells, all the same length. It is
small and simple on purpose — enough to load, filter, sort, group and show
data, without a dataframe library.

## Cells

Each value is a `Cell`, one of:

| Cell | Holds |
|---|---|
| `Cell::Number(f64)` | any number |
| `Cell::Text(Rc<str>)` | text |
| `Cell::Bool(bool)` | `true` or `false` |
| `Cell::Null` | a missing value |

When data is loaded from text, each field becomes the right kind on its own:
`42` a number, `true` a boolean, an empty field a missing value, anything else
text.

Text is held in an `Rc<str>`, so copying a table (filtering, sorting, or
reading a Signal of one) shares the text rather than copying it. Make cells
with `Cell::from(..)` or `.into()` from text, numbers and booleans, and read
them with `as_str()`, `as_f64()` and `as_bool()`. More kinds of cell may come
in later releases, so a `match` on a cell needs a `_ =>` arm.

## Building a table in code

```rust
# use dappr::prelude::*;
# fn demo() {
let mut cities = DTable::with_columns(&["city", "country", "population"]);
cities.push_row(("Rome", "Italy", 2_750_000));
cities.push_row(("Milan", "Italy", 1_370_000));
cities.push_row(("Lyon", "France", None::<f64>));   // a missing value
# }
```

A row can be a tuple (up to eight values, of mixed types), an array or a
`Vec`. A row that is too short is padded with missing values; one that is too
long is cut.

Whole columns can be added too:

```rust
# use dappr::prelude::*;
# fn demo(mut cities: DTable) {
cities.push_column(DColumn::from_values("capital", [true, false, false]));
# }
```

## Loading CSV and JSON

```rust
# use dappr::prelude::*;
# fn demo() -> Result<(), DataError> {
// Comma-separated, first line is the headers
let people = DTable::from_csv("name,age\nAda,36\nAlan,41")?;

// Tab-separated
let tabs = DTable::from_tsv("name\tage\nAda\t36")?;

// JSON: a list of records, an object of columns, or a list of rows
let records = DTable::from_json(r#"[{"name": "Ada", "age": 36}, {"name": "Alan"}]"#)?;
let columns = DTable::from_json(r#"{"name": ["Ada", "Alan"], "age": [36, 41]}"#)?;
# let _ = (people, tabs, records, columns);
# Ok(())
# }
```

Loading returns a `Result`: a malformed file is an error that says what is
wrong, never a half-loaded table.

The answer of a web API often has the table inside something larger.
`from_json_at` takes the text and where to look:

```rust
# use dappr::prelude::*;
# fn demo() -> Result<(), DataError> {
let answer = r#"{"crate": {"name": "serde"}, "versions": [{"num": "1.0.1"}, {"num": "1.0.0"}]}"#;
let versions = DTable::from_json_at(answer, "/versions")?;
# let _ = versions;
# Ok(())
# }
```

`"/versions"` is what the key `versions` holds; `"/meta/rows"` goes one level
deeper, and a number is a place in a list, from 0 (`"/results/0/rows"`).

### Data that comes with the app

`include_str!` compiles a file into the app, which is the simplest way to ship
a dataset with it:

```rust,ignore
const ORDERS: &str = include_str!("../orders.csv");
let orders = DTable::from_csv(ORDERS)?;
```

In an app function that returns a `Result`, `?` shows a broken file's error on
the page: see [Notices and errors](notices.md#errors-from-the-app-function).

### CSV that is not quite standard

`CsvOptions` reads anything else:

```rust
# use dappr::prelude::*;
# fn demo() -> Result<(), DataError> {
let table = CsvOptions::new()
    .delimiter(b';')        // semicolon-separated
    .headers(false)         // no header line: columns are column_1, column_2, …
    .flexible(false)        // a row of the wrong length is an error
    .trim(true)             // remove spaces around fields (the default)
    .infer_types(false)     // keep every field as text
    .parse("1;2\n3;4")?;
# let _ = table;
# Ok(())
# }
```

## Looking inside

```rust
# use dappr::prelude::*;
# fn demo(people: DTable) {
people.n_rows();                 // how many rows
people.headers();                // the column names
people.get(0, "name");           // Option<&Cell>

for row in people.rows() {
    let name: Option<&str> = row.text("name");
    let age: Option<f64> = row.number("age");
    # let _ = (name, age);
}

let ages = people.column("age").unwrap();
ages.sum();            // 77
ages.mean();           // Some(38.5)
ages.min();            // Some(36.0), and max()
ages.median();         // Some(38.5), and quantile(0.9) for the 90th percentile
ages.std();            // the sample standard deviation
ages.count();          // how many values are present
ages.unique();         // the different values, in order of appearance
ages.value_counts();   // a table: each value and how often it occurs
# }
```

Statistics skip anything that is not a number. For a summary of every column
of numbers at once, show `people.describe()` in a table.

## Reshaping

Every reshaping method returns a **new** table and leaves the original alone:

```rust
# use dappr::prelude::*;
# fn demo(orders: DTable) {
// Only the rows you want
let north = orders.filter(|row| row.text("region") == Some("North"));
let big = orders.filter(|row| row.number("units") > Some(5.0));

// Sorted by a column: false = ascending, true = descending
let largest_first = orders.sort_by("units", true);

// Some columns, in this order
let narrow = orders.select(&["region", "units"]);

// The first rows
let top_ten = orders.sort_by("units", true).head(10);

// One row per region, with the units added up
let per_region = orders.group_by("region").sum("units");
# let _ = (north, big, largest_first, narrow, top_ten, per_region);
# }
```

`sort_by` puts missing values first, then orders numbers by value and text
alphabetically. It also takes several columns, `sort_by(&["region", "units"],
false)`, sorting by the next among rows that tie.

### A computed column

```rust
# use dappr::prelude::*;
# fn demo(orders: DTable) {
let orders = orders.with_column("revenue", |row| {
    Some(row.number("units")? * row.number("unit_price")?)
});
# let _ = orders;
# }
```

`with_column` works the column out from each row, and adds it at the end (or
replaces the column of that name). The `?` inside the closure makes a row with
a missing value give a missing revenue, rather than a wrong one.

Totals per group, weeks and months, joins, pivots, running totals and the
rest have a chapter of their own: [Grouping, joining and
reshaping](transform.md).

## Showing a table

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
dapp.table(&orders);
# }
```

- Numbers are right-aligned and shown without floating-point noise
  (`418.8`, not `418.79999999999995`).
- A table wider than the page scrolls sideways inside its box.
- The table's title, if it has one, is its caption:
  `dapp.table(orders.titled("Orders"))`.
- Only the first 1,000 rows are drawn, with a note saying so. Give a long table
  pages with `.page_size(n)`, or change the limit with `.max_rows(n)`.
- Cell text is always shown as text, never as HTML, so any data is safe to show.
- **Click a column's header to sort by it.** Numbers go largest first and text
  from A to Z; a second click turns the order around, and a third brings back
  the data's own order. Missing values stay last either way. The data itself
  is untouched.

### Searching, pages, headers, formats, links and clicks

Chain what a table needs:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, crates: DTable) {
let board = dapp
    .table(&crates)
    .sort_by("downloads", true)               // starts sorted, largest first
    .search()                                 // a search box above the table
    .page_size(25)                            // 25 rows at a time
    .label("downloads", "Downloads")          // the header shown
    .format("downloads", Format::Compact)     // 312M
    .format("share", Format::Percent(1))      // 12.5%
    .link("crate", |row| {
        Some(format!("https://crates.io/crates/{}", row.text("crate")?))
    });

// Click a row, or pick it with the keyboard.
let picked = Signal::new(String::new());
board.row_clicked(clone!(picked => move |row| {
    picked.set(row.text("crate").unwrap_or_default().to_string());
}));
# }
```

- **`.sort_by(column, descending)`** starts the table sorted, with the arrow
  on that header. Sorting covers every row, so with `.max_rows(n)` the rows
  shown are the top ones in that order.
- **`.search()`** keeps the rows that contain every word typed, in any column,
  ignoring case. It searches the text as shown (`312m` finds `312M`), and the
  note below the table says how many rows match.
- **`.page_size(n)`** shows `n` rows at a time, with *Previous* and *Next*
  below the table and a note such as "Rows 1–25 of 1,000". Searching and
  sorting cover every row, not only the page shown, and go back to the first
  page, as new data does. The 1,000 rows a table is otherwise limited to no
  longer apply; with a `.max_rows(100)` of your own, the pages cover the first
  100. If every row fits on one page, there are no buttons.

  `n` can be a Signal too, so that the viewer chooses. Each new size goes back
  to the first page:

  ```rust
  # use dappr::prelude::*;
  # fn demo(dapp: &Dapp, crates: DTable) {
  let rows = dapp.select("Rows per page", &[25, 50, 100]);
  dapp.table(&crates).page_size(rows.value());
  # }
  ```

- **`.label(column, text)`** shows `text` as the column's header. Only the
  header changes: `.format`, `.link` and `row.number(..)` still take the
  column's name. To rename the column itself, use `DTable::rename`.
- **`.format(column, …)`** writes a column's numbers: `Format::Compact`
  (`312M`), `Format::Decimals(2)` (`1,234.50`), `Format::Percent(1)`
  (`0.125` as `12.5%`), or your own with
  `Format::with(|n| format!("€{n:.2}"))`. Sorting still uses the numbers.
- **`.format_numbers(…)`** writes every number column that way, for a table
  whose columns are not known in advance, as after a `pivot`. A column with a
  `.format(column, …)` of its own keeps it: give one to a column of years or
  ids, `.format("year", Format::with(|year| year.to_string()))`.
- **`.link(column, |row| …)`** makes that column's cells links, to the
  address the closure returns for each row (`None` for no link). Only
  `http:`, `https:` and `mailto:` addresses, and addresses on the same site,
  become links; anything else, such as `javascript:`, stays text. Data can
  hold anything, so this keeps a table safe to show.
- **`.row_clicked(|row| …)`** is called with the row clicked, as
  `Button::pressed` is with a press. **`.selected()`** is the row picked, as a
  `Signal<Option<usize>>`: its index in the data, which
  `table.data().get().row(index)` turns back into a row. It goes back to
  `None` when the data changes, and the app can set it to pick a row. Using
  either makes the rows clickable: the picked row is marked, and the rows can
  be reached with Tab and the arrow keys and picked with `Enter`. A click on a
  link in a cell follows the link.

Column names are matched exactly, capitals included. If the data has no such
column, the table is drawn without that label, format, link or order, and in debug
builds (`trunk serve`) the browser's console says so:

```text
dappr: .format("download", ..) does nothing: the table has no column "download".
Its columns are "crate", "downloads", "share".
```

Each name is checked once, when the table first has rows. If a column is only
there some of the time, as after a `pivot` on what the viewer picked, you can
ignore the message.

### A table that follows the inputs

Give `table` a `Signal<DTable>` and it redraws whenever the signal changes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let orders = DTable::from_csv("region,units\nNorth,3\nSouth,5\nNorth,8").unwrap();

let region = dapp.select("Region", &["North", "South"]).value();
let largest_first = dapp.switch("Largest first", true).value();

let shown = computed!(region, largest_first => {
    orders
        .filter(|row| row.text("region") == Some(region))
        .sort_by("units", largest_first)
});
dapp.table(&shown);
dapp.text(live!("{} orders", shown.map(|t| t.n_rows())));
# }
```

This is the heart of most data apps. [A complete app](complete-app.md) builds a
whole one this way.

![A table filtered from the sidebar, sorted by units with a click on the header, and the order picked in the table shown in the sidebar](images/data.png)

## How much data fits

Everything runs in the visitor's browser, so the data's size is felt there.
These are the times measured in headless Chromium on a cloud machine, for a
release build and a table of five columns (`trunk build --release`; a debug
build is several times slower):

| Rows | Read from CSV | `group_by(..).sum(..)` | Memory |
|---:|---:|---:|---:|
| 10,000 | 12 ms | 2 ms | 1 MB |
| 50,000 | 26 ms | 4 ms | 8 MB |
| 200,000 | 100 ms | 13 ms | 33 MB |

`dapp.table` draws at most 1,000 rows (`.max_rows(n)` changes that), so
drawing it takes about the same time whatever the data's size: 40 to 60 ms.
Sorting by a header and each search keystroke cost about as much, up to 60 ms
at 200,000 rows. The first keystroke after new data takes longer (about
125 ms at 200,000 rows), as it reads every row's text once.

What follows from it:

- **Tens of thousands of rows are fine** as they are: everything answers in
  well under a tenth of a second.
- **For hundreds of thousands, sum up first.** A chart of 200,000 points says
  no more than one of the daily or weekly totals, and draws far quicker. Do it
  in the app with [`group_by` and `dates_to`](transform.md), or ahead of time,
  in the job that makes the file, so the visitor downloads less.
- **Pages, or a smaller `.max_rows(n)`,** make every redraw quicker, for a
  table that changes as the visitor types or drags a slider.
- **Memory** is about 33 MB per million cells of short values like these,
  text included; every new table a method returns takes its own share while
  it is kept. WebAssembly can use 4 GB at most, and a phone gives much less.

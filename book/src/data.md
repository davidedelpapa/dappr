# Tables of data

`DTable` is Dappr's table: named columns of cells, all the same length. It is
small and simple on purpose — enough to load, filter, sort, group and show
data, without a dataframe library.

## Cells

Each value is a `Cell`, one of:

| Cell | Holds |
|---|---|
| `Cell::Number(f64)` | any number |
| `Cell::Text(String)` | text |
| `Cell::Bool(bool)` | `true` or `false` |
| `Cell::Null` | a missing value |

When data is loaded from text, each field becomes the right kind on its own:
`42` a number, `true` a boolean, an empty field a missing value, anything else
text.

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
ages.sum();          // 77
ages.mean();         // Some(38.5)
ages.min();          // Some(36.0), and max()
ages.unique();       // the different values, in order of appearance
# }
```

Statistics skip anything that is not a number.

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
let per_region = orders.sum_by("region", &["units"]);
# let _ = (north, big, largest_first, narrow, top_ten, per_region);
# }
```

`sort_by` puts missing values first, then orders numbers by value and text
alphabetically.

### A computed column

```rust
# use dappr::prelude::*;
# fn demo(mut orders: DTable) {
let revenue: Vec<Option<f64>> = orders
    .rows()
    .map(|row| Some(row.number("units")? * row.number("unit_price")?))
    .collect();
orders.push_column(DColumn::from_values("revenue", revenue));
# }
```

The `?` inside the closure makes a row with a missing value give a missing
revenue, rather than a wrong one.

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
- Only the first 1,000 rows are drawn, with a note saying so; change that with
  `.max_rows(n)`.
- Cell text is always shown as text, never as HTML, so any data is safe to show.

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

![A table filtered from the sidebar](images/data.png)

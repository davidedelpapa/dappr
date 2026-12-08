# Notices and errors

A notice is a coloured box with an icon that tells the user something:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.error("Could not read orders.csv: row 3 has no date.");
dapp.warning("Returned orders are counted in the totals.");
dapp.info("Figures are in euros, before tax.");
dapp.success("Your filters were saved.");
# }
```

![The four notices: a red error, an amber warning, a blue info notice and a green success notice, each with its own icon](images/notices.png)

| Method | Colour | Use it for |
|---|---|---|
| `error` | red | something failed: the data did not load, an input cannot be used |
| `warning` | amber | the result may not be what the user expects |
| `info` | blue | a note on how to read the page |
| `success` | green | an action worked |

Colour is never the only sign: each kind has its own icon, and a screen
reader says the kind before the text. It announces an error at once, and the
others when the user is not busy. Line breaks in the text are kept.

## Notices that follow the inputs

A notice takes fixed text or a Signal, as [text](text.md) does. With
[`visible`](layout.md#showing-and-hiding), it shows only while a condition
holds:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
let min_units = dapp.slider("At least this many units", 1.0, 12.0, 1.0).value();
let shown = min_units.map(move |min| orders.filter(|row| row.number("units") >= Some(*min)));

dapp.warning(live!("No order has {} units or more: lower the minimum.", min_units))
    .visible(shown.map(|table| table.n_rows() == 0));
dapp.table(&shown);
# }
```

The same goes for a success that should appear after a button press:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let saved = Signal::new(false);
let saved_for_button = saved.clone();
dapp.button("Save the filters").pressed(move || saved_for_button.set(true));
dapp.success("Your filters were saved.").visible(&saved);
# }
```

## Errors from the app function

The app function can return a `Result`. Then `?` works in it: when something
fails, the app stops there, and the page shows the error in an error notice,
below what the app had built so far.

```rust
# use dappr::prelude::*;
#[dappr::main]
fn app(dapp: &Dapp) -> Result<(), DataError> {
    title!("Orders explorer");
    let orders = DTable::from_csv(include_str!("../orders.csv"))?;
    dapp.table(orders);
    Ok(())
}
# fn main() {}
```

If `orders.csv` has a broken row, the page shows the title and, below it, the
error that says which row and why, instead of a blank page.

The error can be any type that implements `Display`: Dappr's `DataError`, a
`String`, a `Box<dyn std::error::Error>`, an `anyhow::Error`. It is written
with `{:#}`, so an `anyhow::Error` shows its whole chain of causes ("Could
not load the orders: row 3: …"), not only the outermost one.

### When the app can carry on

`?` stops the app. When the page is still useful without the data, handle the
error yourself, show a notice, and go on:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let orders = match DTable::from_csv(include_str!("../orders.csv")) {
    Ok(orders) => orders,
    Err(error) => {
        dapp.warning(format!("No orders to show: {error}"));
        DTable::with_columns(&["date", "units"])
    }
};
dapp.table(orders);
# }
```

## Errors that happen later

The app function runs once, when the page loads. What fails after that has
no `?` to reach the page:

- **Data loaded while the app runs** (`fetch_table`, `fetch_text`, a file
  the user picks) has `dapp.load_status`: when loading fails, it becomes an
  error notice with the reason. See [Loading data while the app
  runs](loading.md).
- **In a callback**, show a notice in a container made for it, as for
  anything a callback adds ([Pages that change while the app
  runs](dynamic.md)):

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let file = dapp.file_upload("Orders (CSV)");
let check = dapp.button("Check the file");
let messages = dapp.container();

check.pressed(move || {
    messages.clear();
    match file.get() {
        None => {
            messages.warning("Choose a file first.");
        }
        Some(upload) => match upload.table() {
            Ok(orders) => {
                messages.success(format!("{} orders, all readable.", orders.n_rows()));
            }
            Err(error) => {
                messages.error(format!("{}: {error}", upload.name()));
            }
        },
    }
});
# }
```

## Why there are no notice macros

Text has macros, `text!` and the others; notices do not. `error!`, `warn!` and
`info!` are the macros of the `log` and `tracing` crates, which many apps use
too. Call the method on the page, or on the container the notice belongs in.

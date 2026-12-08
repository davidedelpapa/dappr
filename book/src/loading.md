# Loading data while the app runs

Data compiled into the app is ready at once. Data from a URL, or from a file
the user picks, arrives later — and might not arrive at all. Dappr gives both
the same shape: a **`Signal<Loadable<DTable>>`**.

## `Loadable`

```rust,ignore
enum Loadable<T> {
    Idle,             // nothing asked for yet
    Loading,          // on its way
    Ready(T),         // here it is
    Failed(String),   // it did not work, and why
}
```

You rarely look inside it yourself: `dapp.table` and the charts accept a
`Signal<Loadable<DTable>>` directly (showing nothing until the data is
`Ready`), and `dapp.load_status` tells the user what is going on.

## From a URL: `fetch_table`

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let prices = fetch_table("prices.csv");
dapp.load_status(&prices);    // a spinner while loading, the reason if it fails
dapp.table(&prices);
# }
```

While the data loads, the status line shows a spinner and "Loading…". If it
fails, the line becomes an error notice, like [`dapp.error`](notices.md)'s,
with the reason: "Could not load the data: …". Once the data is there, the
line is hidden.

The format comes from the server's `Content-Type`, or else the end of the URL:
JSON for `.json`, tab-separated for `.tsv`, CSV otherwise.

### Serving a file next to your app

With Trunk, copy a data file into the build from `index.html`:

```html
<link data-trunk rel="copy-file" href="prices.csv" />
```

The app can then fetch it as `"prices.csv"`.

### Fetching again when an input changes

Give `fetch_table` a `Signal<String>` and it fetches again whenever the URL
changes — how an app queries an API with values from its inputs:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let year = dapp.select("Year", &[2024, 2025, 2026]).value();
let url = year.map(|year| format!("/api/sales?year={year}"));

let sales = fetch_table(url);
dapp.load_status(&sales);
dapp.table(&sales);
# }
```

If the user changes the year twice quickly, only the answer to the last
request is shown. An empty URL means `Idle`: nothing is fetched.

### Fetching on a button

To fetch only when asked, keep the URL in a Signal of your own and set it from
the button:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let url_box = dapp.text_input("URL").with_value("prices.csv".to_string());
let url = Signal::new(String::new());          // empty: nothing yet

let url_for_button = url.clone();
dapp.button("Load").pressed(move || url_for_button.set(url_box.get()));

let data = fetch_table(&url);
dapp.load_status(&data);
dapp.table(&data);
# }
```

### Text instead of a table

`fetch_text(url)` gives a `Signal<Loadable<String>>`, for anything that is not
a table.

### Other sites

The browser decides what a page may fetch. Files served with your app always
work. Another site's API works only if that site allows it (with CORS
headers); if it does not, you get `Failed` with the browser's reason. Fetching
is `GET` only for now.

## From the user: `file_upload`

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let upload = dapp.file_upload("Your data (CSV, TSV or JSON)").accept(".csv,.tsv,.json");
let data = upload.table();
dapp.load_status(&data);
dapp.table(&data);
# }
```

`accept` only suggests file types in the picker; the user can still pick
anything, and a file that cannot be read becomes `Failed` with the reason. The
file never leaves the browser.

For files that are not tables, read the `UploadedFile` itself:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let upload = dapp.file_upload("Any file");
let summary = upload.value().map(|file| match file {
    None => "No file yet".to_string(),
    Some(file) => format!("{}: {} bytes", file.name(), file.size()),
});
dapp.text(summary);
# }
```

## Working with a `Loadable` yourself

`map` a `Signal<Loadable<..>>` like any other Signal; `Loadable` has helpers
for the usual cases:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let data = fetch_table("prices.csv");

let summary = data.map(|state| match state {
    Loadable::Idle => "Nothing loaded yet.".to_string(),
    Loadable::Loading => "Loading…".to_string(),
    Loadable::Ready(table) => format!("{} rows", table.n_rows()),
    Loadable::Failed(why) => format!("Could not load: {why}"),
});
dapp.text(summary);

// The table if it is there, an empty one otherwise
let table: Signal<DTable> = data.map(|state| state.ready_or_default());
let sorted = table.map(|t| t.sort_by("price", true));
dapp.table(&sorted);
# }
```

`state.ready()`, `state.is_loading()` and `state.error()` answer the other
common questions.

## Either source

An app can offer both, and use whichever the user picked:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let source = dapp.radio("Data from", &["The sample", "My own file"]).value();
let sample = fetch_table("sample.json");
let uploaded = dapp.file_upload("Your file").table();

let data = computed!(source, sample, uploaded => {
    if source == "The sample" { sample } else { uploaded }
});
dapp.load_status(&data);
dapp.table(&data);
# }
```

![Loading from a URL or a file](images/loading.png)

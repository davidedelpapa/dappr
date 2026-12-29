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

Setting the URL it already has fetches again, too. If the URL is worked out
from something that changes more often than it does,
[`distinct`](signals.md#only-real-changes-distinct) skips the repeats:
`fetch_table(url.distinct())`.

### Fetching on a button

To fetch only when asked, keep the URL in a Signal of your own and set it from
the button:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let url_box = dapp.text_input("URL").with_value("prices.csv");
let url = Signal::new(String::new());          // empty: nothing yet

dapp.button("Load").pressed(clone!(url => move || url.set(url_box.get())));

let data = fetch_table(&url);
dapp.load_status(&data);
dapp.table(&data);
# }
```

### A list of URLs: `fetch_tables`

To compare a few crates, or years, or cities, an app needs one file for each,
and the list changes as the user picks. `fetch_tables` takes a list of URLs, or
a Signal of one, and gives one `Loadable` per URL, in the same order:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let picked = dapp
    .multiselect("Compare", &["serde", "tokio", "rand"])
    .value();
let urls = picked.map(|names| {
    names.iter().map(|name| format!("downloads/{name}.csv")).collect::<Vec<_>>()
});

let answers = fetch_tables(&urls);             // a Signal<Vec<Loadable<DTable>>>

// One long table, from the answers that are there.
let downloads = picked.zip(&answers).map(|(names, answers)| {
    let mut all = DTable::new();
    for (name, answer) in names.iter().zip(answers) {
        if let Some(table) = answer.ready() {
            all = all.append(&table.with_column("crate", |_| *name));
        }
    }
    all
});
dapp.line_chart(&downloads, "date", "downloads")
    .series_by("crate")
    .series_order(&picked);
# }
```

- When the list changes, **only what is new to it is fetched**. What stays
  keeps its answer, wherever it is in the list now. What is taken out is
  forgotten, and fetched again if it comes back.
- Each answer shows as soon as it arrives, so here the chart gets a line at a
  time. One that fails is `Failed` on its own, and the others are not affected.
  It is not tried again while it stays in the list.
- They arrive in any order. [`series_order`](charts.md#one-series-per-value-comparing-what-was-picked)
  tells the chart which are coming, so that each crate has the same colour on
  every visit.
- An empty URL is `Idle`, and a URL listed twice is fetched once.

`Loadable::all` turns the answers into one `Loadable` of them all: ready once
every one is, and failed as soon as one is. Use it to wait for them all, or for
one spinner and one error:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, answers: Signal<Vec<Loadable<DTable>>>) {
dapp.load_status(&answers.map(|answers| Loadable::all(answers)));
# }
```

### Text instead of a table

`fetch_text(url)` gives a `Signal<Loadable<String>>`, for anything that is not
a table, and `fetch_texts(urls)` does so for a list.

It is also the way to a table inside a larger JSON answer:
[`from_json_at`](data.md#loading-csv-and-json) says where in it to look, and
an answer without one becomes `Failed`, which the load status shows:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let versions = fetch_text("https://crates.io/api/v1/crates/serde")
    .map(|answer| answer.and_then(|text| DTable::from_json_at(text, "/versions")));
dapp.load_status(&versions);
dapp.table(&versions);
# }
```

### Sending a request: POST, headers, a body

An API may want more than an address: another method, a token in a header,
or the question as JSON in the body. Build a `Request` and pass it where a
URL would go:

```rust
# use dappr::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
struct Query {
    region: String,
    year: u32,
}

# fn demo(dapp: &Dapp) {
let region = dapp.sidebar().select("Region", &["North", "South"]).value();

// A new request each time the region changes, so the table follows it.
let request = region.map(|region| {
    Request::post("/api/sales")
        .header("Authorization", "Bearer demo-token")
        .json(&Query { region: region.to_string(), year: 2026 })
});
let sales = fetch_table(&request);
dapp.load_status(&sales);
dapp.table(&sales);
# }
```

- **Methods:** `Request::get`, `post`, `put`, `patch` and `delete`. A plain
  URL is a `GET`.
- **Headers:** `.header(name, value)`, as many as needed.
- **Body:** `.json(&value)` takes anything serde can serialize, your own
  struct or `serde_json::json!({ .. })`, and sets `Content-Type:
  application/json`; `.body(text)` sends text as it is.

`fetch_text` takes a `Request` too, and `fetch_tables` and `fetch_texts` a list
of them. In your own `async` code, `request.send().await` sends one and gives
the text of the answer, or a `DataError::Fetch` saying what went wrong:

```rust
# use dappr::prelude::*;
# async fn demo() -> Result<(), DataError> {
let reply = Request::post("/api/notes").body("Buy milk").send().await?;
# Ok(())
# }
```

A `Request`'s `Debug` output names its headers but not their values, so
printing one doesn't print a token. The token is still in the app, though,
and anyone who opens it can read it: keep real secrets on a server of your
own, and have the app call that.

### Other sites

The browser decides what a page may fetch. Files served with your app always
work. Another site's API works only if that site allows it (with CORS
headers); if it does not, you get `Failed` with the browser's reason. A
request with headers the browser does not send by itself, such as
`Authorization`, or with a JSON body, makes the browser ask the site first,
so the site must allow those too.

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

## Waiting for several loads: `when_ready!`

When a page needs two files, say a list of crates and one crate's daily
downloads, `when_ready!` works out a value from both once both have arrived.
It is [`computed!`](signals.md) for loads: in the body, each name is that
load's value.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let name = dapp.text_input("Crate").with_value("serde").value();
let crates = fetch_table("data/crates.csv");
let downloads = fetch_table(name.map(|name| format!("data/downloads/{name}.csv")));

let joined = when_ready!(crates, downloads => {
    downloads.left_join(&crates, "crate")
});
dapp.load_status(&joined);   // one spinner, one error
dapp.table(&joined);
# }
```

The result is itself a `Signal<Loadable<…>>`:

- **Ready**, with the body's value, once every source is ready. The body runs
  only then.
- **Failed** as soon as any source fails, with the first one's reason, so the
  error shows without waiting for the others.
- **Loading** while any source is loading, and **idle** while any has not been
  asked for.

When a source fetches again (here, when the crate's name changes), the result
loads again with it, and the body runs once more when everything is back. As
in `computed!`, a source that is not in a variable takes a name in the list:
`when_ready!(prices, rates = fetch_table(&rates_url) => …)`.

For two `Loadable` values rather than Signals, `a.zip(&b)` gives a
`Loadable` of the pair, by the same rules.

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

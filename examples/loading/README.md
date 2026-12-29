# Loading data

Data that arrives while the app runs: fetched from a URL, or read from a file the user picks.

**[Try it live](https://dappr.dev/examples/loading/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Loading data: a sidebar to choose a URL or a file, showing the URL box and a Fetch button, and the fetched table of bike-share numbers" src="screenshot-light.png">
</picture>

## What it shows

- `fetch_table(url)` downloads CSV, TSV or JSON; it fetches again whenever the URL Signal changes.
- `dapp.file_upload(..).table()` reads a file the user picks. The file never leaves the browser.
- Both give a `Signal<Loadable<DTable>>`: `dapp.load_status` shows the spinner, or an error notice if loading fails, and `dapp.table` shows the table once it is there.
- The sidebar shows only the controls for the source selected: each group is a container with `.visible(..)` following the choice.
- The bundled `sample.json` holds made-up bike-share numbers; try a URL of your own, or a CSV from your disk.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
// Each source's controls show only while it is selected.
let shown_for = |choice: &'static str| source.map(move |s| *s == choice);

let url_group = sidebar.container().visible(shown_for(FROM_URL));
let url_box = url_group
    .text_input("URL (CSV, TSV or JSON)")
    .with_value("sample.json");
let url = Signal::new(url_box.get());
let fetched = fetch_table(&url);

let file_group = sidebar.container().visible(shown_for(FROM_FILE));
let uploaded = file_group.file_upload("File (CSV, TSV or JSON)").table();

// Whichever source is selected.
let data = computed!(source, fetched, uploaded => {
    if source == FROM_URL { fetched } else { uploaded }
});

dapp.load_status(&data);
dapp.table(&data);
```

## Run it

From the repository root:

```bash
just example-loading
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Data: an orders explorer](../data/) · [Charts](../charts/) · [All examples](../)

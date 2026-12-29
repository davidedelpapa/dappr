# Rebuilding Crate Pulse

[Crate Pulse](https://davidedelpapa.github.io/CratePulse/) is a full app made
with Dappr. It shows how much the crates of [crates.io](https://crates.io) are
downloaded: one crate, several side by side, and the 1,000 most downloaded.

[![Crate Pulse, showing the downloads of serde per week](images/crate-pulse.png)](https://davidedelpapa.github.io/CratePulse/?crate=serde&tab=downloads)

This chapter builds a small version of it, for one crate at a time: a box for
its name, three figures and a chart. That is one file of about 170 lines, and
no data to prepare, since crates.io answers the page directly. [The last
section](#the-rest-of-crate-pulse) says where the full app has the rest.

If you haven't built an app with Dappr yet, start with [A complete app, step by
step](complete-app.md): its data is in a file, so there is less to it.

## Step 1: a new project

Make one as in [Installation and your first app](getting-started.md#a-new-app).
crates.io answers in JSON, and this app reads some of it by hand, so it needs
one more crate:

```bash
cargo add serde_json
```

At the top of `src/lib.rs`:

```rust
use dappr::prelude::*;
use dappr::web_sys::js_sys::Date;
use serde_json::Value;
# fn uses(_: Date, _: Value, _: Dapp) {}
```

From here on, code that uses `dapp` or `card` goes inside the app function, in
the order of the steps. The functions and the struct go below it. [The whole
file](#all-together) is at the end.

## Step 2: the name, and when to ask

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
// The name, and the address to ask once the typing stops
let picked = dapp
    .text_input("Crate")
    .with_value("serde")
    .in_address("crate")
    .value();
let url = picked.debounced(500).map(|name| crate_url(name)).distinct();
# let _ = url;
# }

/// Where crates.io describes a crate, or nothing if `name` cannot be one.
fn crate_url(name: &str) -> String {
    let name = name.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if name.is_empty() || !name.chars().all(allowed) {
        return String::new();
    }
    format!("https://crates.io/api/v1/crates/{name}?include=downloads")
}
```

- **`in_address`** keeps the name in the page's address, so a link to
  `?crate=tokio` opens on tokio.
- **`debounced(500)`** waits until nobody has typed for half a second. Without
  it, "tokio" would be five requests, four of them for crates nobody wants.
- **An empty URL is not fetched.** That is how a Dappr app says "nothing to ask
  yet": there is no `if` around the fetch, only a URL that may be empty. The
  check on the letters also keeps anything else that is typed out of the
  address.
- **`distinct`** passes a value on only when it differs from the last one. A
  space added after the name gives the same URL, and is not a new request.

## Step 3: the crate

crates.io describes a crate like this, with much more around it:

```json
{
    "crate": {
        "name": "serde",
        "description": "A generic serialization/deserialization framework",
        "default_version": "1.0.230",
        "downloads": 2043834385,
        "recent_downloads": 581383330
    }
}
```

A struct holds what the page needs, and a function reads it:

```rust
# use dappr::prelude::*;
# use serde_json::Value;
/// What the page says about a crate.
#[derive(Clone)]
struct CrateInfo {
    name: String,
    description: String,
    version: String,
    downloads: f64,
    recent: f64,
}

impl CrateInfo {
    /// Reads the answer to `crate_url`.
    fn from_json(text: &str) -> Result<Self, String> {
        let json: Value =
            serde_json::from_str(text).map_err(|error| error.to_string())?;
        let info = &json["crate"];
        let words = |key: &str| info[key].as_str().unwrap_or_default().to_string();
        let number = |key: &str| info[key].as_f64().unwrap_or_default();
        Ok(CrateInfo {
            name: words("name"),
            description: words("description"),
            version: words("default_version"),
            downloads: number("downloads"),
            recent: number("recent_downloads"),
        })
    }
}
```

The keys are in quotes, so the compiler cannot check them. Here a key that is
not in the answer gives an empty text or a 0. If a figure on the page is 0,
look at its key first.

Now fetch it, and make a card that shows it:

```rust
# use dappr::prelude::*;
# use serde_json::Value;
# /// What the page says about a crate.
# #[derive(Clone)]
# struct CrateInfo {
#     name: String,
#     description: String,
#     version: String,
#     downloads: f64,
#     recent: f64,
# }
# impl CrateInfo {
#     /// Reads the answer to `crate_url`.
#     fn from_json(text: &str) -> Result<Self, String> {
#         let json: Value =
#             serde_json::from_str(text).map_err(|error| error.to_string())?;
#         let info = &json["crate"];
#         let words = |key: &str| info[key].as_str().unwrap_or_default().to_string();
#         let number = |key: &str| info[key].as_f64().unwrap_or_default();
#         Ok(CrateInfo {
#             name: words("name"),
#             description: words("description"),
#             version: words("default_version"),
#             downloads: number("downloads"),
#             recent: number("recent_downloads"),
#         })
#     }
# }
# fn demo(dapp: &Dapp, url: Signal<String>) {
// The crate
let info = fetch_text(url)
    .map(|answer| answer.and_then(|text| CrateInfo::from_json(text)));
dapp.load_status(&info);
let card = dapp.card().visible(info.map(|info| info.ready().is_some()));
card.header(field(&info, |info| {
    format!("{} ({})", info.name, info.version)
}));
card.text(field(&info, |info| info.description.clone()));
# }

/// One field of the crate, kept up to date: empty, or 0, while there is none.
fn field<T: Default + Clone + 'static>(
    info: &Signal<Loadable<CrateInfo>>,
    read: impl Fn(&CrateInfo) -> T + 'static,
) -> Signal<T> {
    info.map(move |info| info.ready().map(&read).unwrap_or_default())
}
```

`info` is a `Signal<Loadable<CrateInfo>>`: it is loading, then ready or failed,
and starts over when the URL changes. `load_status` shows a spinner or the
error, so a name that crates.io doesn't know says so on the page.

**Use `map`, not `.get()`, for what the page shows.** `map` gives a Signal that
follows `info`. `.get()` gives the value of this moment, and while the app
function runs, the answer has not arrived. `.get()` is for callbacks, such as
[`pressed`](buttons.md#running-code-pressed), which run later. `field` is only
there to write that `map` once for all the fields.

## Step 4: its downloads, day by day

A second address has the last 90 days:

```json
{
    "version_downloads": [
        { "version": 2817185, "downloads": 2528869, "date": "2026-10-01" }
    ],
    "meta": {
        "extra_downloads": [
            { "date": "2026-10-01", "downloads": 662429 }
        ]
    }
}
```

There are two lists, because crates.io counts only the most downloaded versions
one by one, and puts all the others together in `extra_downloads`. The total
needs both, one under the other:

```rust
# use dappr::prelude::*;
/// Where crates.io lists a crate's downloads per day.
fn downloads_url(name: &str) -> String {
    format!("https://crates.io/api/v1/crates/{name}/downloads")
}

/// Reads the answer to `downloads_url`: rows with a date and its downloads.
fn parse_downloads(text: &str) -> Result<DTable, DataError> {
    let versions = DTable::from_json_at(text, "/version_downloads")?;
    let others = DTable::from_json_at(text, "/meta/extra_downloads")?;
    Ok(DTable::with_columns(&["date", "downloads"])
        .append(&versions)
        .append(&others))
}
```

[`from_json_at`](data.md#loading-csv-and-json) reads a table from one place in a
larger JSON. Starting from a table with the two columns keeps them there for a
crate so new that both lists are empty.

This second fetch depends on the first. Its URL is one more field of the crate:
empty while there is none, so nothing is fetched until the crate has arrived.

```rust
# use dappr::prelude::*;
# #[derive(Clone)]
# struct CrateInfo { name: String }
# /// One field of the crate, kept up to date: empty, or 0, while there is none.
# fn field<T: Default + Clone + 'static>(
#     info: &Signal<Loadable<CrateInfo>>,
#     read: impl Fn(&CrateInfo) -> T + 'static,
# ) -> Signal<T> {
#     info.map(move |info| info.ready().map(&read).unwrap_or_default())
# }
# /// Where crates.io lists a crate's downloads per day.
# fn downloads_url(name: &str) -> String {
#     format!("https://crates.io/api/v1/crates/{name}/downloads")
# }
# /// Reads the answer to `downloads_url`: rows with a date and its downloads.
# fn parse_downloads(text: &str) -> Result<DTable, DataError> {
#     let versions = DTable::from_json_at(text, "/version_downloads")?;
#     let others = DTable::from_json_at(text, "/meta/extra_downloads")?;
#     Ok(DTable::with_columns(&["date", "downloads"])
#         .append(&versions)
#         .append(&others))
# }
# fn demo(info: Signal<Loadable<CrateInfo>>) {
let url = field(&info, |info| downloads_url(&info.name));
let days =
    fetch_text(url).map(|answer| answer.and_then(|text| parse_downloads(text)));
# let _ = days;
# }
```

## Step 5: from days to weeks

Crates are downloaded less at weekends, so a chart of days is all zigzags.
Weeks read better, and take three steps: move each day to the Monday of its
week, put the rows with the same Monday together, and add them up.

```rust
# use dappr::prelude::*;
fn weekly(days: &DTable) -> DTable {
    days.dates_to("date", Period::Week)
        .group_by("date")
        .sum("downloads")
}
```

Chart that, and every crate seems to crash. When this chapter was written, on a
Tuesday, serde went from 57.2 million downloads to 11.6 million: the last week
was two days old. The first week is cut short too, because 90 days ago is
rarely a Monday. And there is a third problem, which only small crates have:
crates.io leaves out the days without downloads, so a week without any is not a
0 but a gap.

This version keeps the last 11 full weeks, and gives each one a row:

```rust
# use dappr::prelude::*;
# use dappr::web_sys::js_sys::Date;
/// The last 11 full weeks: the Monday each starts on, its downloads, and its
/// growth over the week before.
fn weekly(days: &DTable) -> DTable {
    // From 83 days ago to 7 days ago there are always 11 Mondays, and the
    // week that each one starts is over.
    let (first, last) = (days_ago(83), days_ago(7));
    days.dates_to("date", Period::Week)
        .group_by("date")
        .sum("downloads")
        .fill_dates_between("date", Period::Week, first.as_str(), last.as_str())
        .fill_missing("downloads", 0)
        .filter(|row| {
            row.text("date")
                .is_some_and(|date| date >= first.as_str() && date <= last.as_str())
        })
        .with_window("growth", Window::pct_change("downloads"))
}

/// The date this many days ago, such as 2026-12-21.
fn days_ago(days: u32) -> String {
    const DAY: f64 = 24.0 * 60.0 * 60.0 * 1000.0; // in milliseconds
    let then = Date::new(&(Date::now() - f64::from(days) * DAY).into());
    String::from(then.to_iso_string())[..10].to_string()
}
```

- [`fill_dates_between`](transform.md#periods-with-no-rows) adds the weeks that
  are missing between the two dates, and `fill_missing` makes them 0.
- `filter` drops the unfinished weeks. Dates written year first compare
  correctly as text.
- [`with_window`](transform.md#running-totals-changes-and-moving-averages) adds
  each week's growth over the one before, as a fraction: 0.02 is 2%.

In the app function, `weekly` goes after `parse_downloads`:

```rust
# use dappr::prelude::*;
# fn weekly(days: &DTable) -> DTable { days.clone() }
# fn demo(days: Signal<Loadable<DTable>>) {
let weeks = days.map(|days| days.map(weekly));
let ready = weeks.map(|weeks| weeks.ready().is_some());
# let _ = (weeks, ready);
# }
```

The two `map`s are not a mistake: the outer one is the Signal's, which runs for
each new answer, and the inner one is the `Loadable`'s, which runs only if the
answer is ready.

## Step 6: three figures

```rust
# use dappr::prelude::*;
# #[derive(Clone)]
# struct CrateInfo { downloads: f64, recent: f64 }
# /// One field of the crate, kept up to date: empty, or 0, while there is none.
# fn field<T: Default + Clone + 'static>(
#     info: &Signal<Loadable<CrateInfo>>,
#     read: impl Fn(&CrateInfo) -> T + 'static,
# ) -> Signal<T> {
#     info.map(move |info| info.ready().map(&read).unwrap_or_default())
# }
# fn demo(card: Container, info: Signal<Loadable<CrateInfo>>, weeks: Signal<Loadable<DTable>>, ready: Signal<bool>) {
// Three figures
let [total, recent, last_week] = card.columns();
total.metric(
    "Downloads",
    field(&info, |info| format_compact(info.downloads)),
);
recent.metric(
    "Last 90 days",
    field(&info, |info| format_compact(info.recent)),
);
last_week
    .metric(
        "Last full week",
        weeks.map(|weeks| format_compact(latest(weeks, "downloads"))),
    )
    .delta(
        weeks.map(|weeks| latest(weeks, "growth") * 100.0),
        "% vs the week before",
    )
    .visible(&ready);
# }

/// A number from the last week, or 0 until the weeks arrive.
fn latest(weeks: &Loadable<DTable>, column: &str) -> f64 {
    weeks
        .ready()
        .and_then(|weeks| weeks.rows().last())
        .and_then(|row| row.number(column))
        .unwrap_or(0.0)
}
```

[`delta`](metric.md#the-change-delta) shows the change with an arrow and a
colour. The third figure stays hidden until the weeks are there: a 0 would look
like a real one.

## Step 7: the chart, and where the data is from

```rust
# use dappr::prelude::*;
# #[derive(Clone)]
# struct CrateInfo { name: String }
# /// One field of the crate, kept up to date: empty, or 0, while there is none.
# fn field<T: Default + Clone + 'static>(
#     info: &Signal<Loadable<CrateInfo>>,
#     read: impl Fn(&CrateInfo) -> T + 'static,
# ) -> Signal<T> {
#     info.map(move |info| info.ready().map(&read).unwrap_or_default())
# }
# fn demo(dapp: &Dapp, card: Container, info: Signal<Loadable<CrateInfo>>, weeks: Signal<Loadable<DTable>>, ready: Signal<bool>) {
// The chart
card.load_status(&weeks);
card.area_chart(&weeks, "date", "downloads")
    .title("Downloads per week")
    .height(260)
    .visible(&ready);
card.link(
    "Open on crates.io",
    field(&info, |info| {
        format!("https://crates.io/crates/{}", info.name)
    }),
);

dapp.footer().markdown(
    "Built with [Dappr](https://github.com/davidedelpapa/dappr). \
     Data from [crates.io](https://crates.io). Not an official crates.io project.",
);
# }
```

Each week is drawn at its Monday, on a time axis: Dappr reads the dates by
itself. The [footer](layout.md#the-footer) credits the data, and says that the
app is not made by crates.io, which its name could suggest.

![The app of this chapter, on serde](images/crate-pulse-small.png)

## All together

```rust
use dappr::prelude::*;
use dappr::web_sys::js_sys::Date;
use serde_json::Value;

#[dappr::main]
fn app(dapp: &Dapp) {
    dapp.title("Crate Pulse");
    dapp.subtitle("One Rust crate, live from crates.io.");

    // The name, and the address to ask once the typing stops
    let picked = dapp
        .text_input("Crate")
        .with_value("serde")
        .in_address("crate")
        .value();
    let url = picked.debounced(500).map(|name| crate_url(name)).distinct();

    // The crate
    let info = fetch_text(url)
        .map(|answer| answer.and_then(|text| CrateInfo::from_json(text)));
    dapp.load_status(&info);
    let card = dapp.card().visible(info.map(|info| info.ready().is_some()));
    card.header(field(&info, |info| {
        format!("{} ({})", info.name, info.version)
    }));
    card.text(field(&info, |info| info.description.clone()));

    // Its downloads: an answer, then days, then weeks
    let url = field(&info, |info| downloads_url(&info.name));
    let days =
        fetch_text(url).map(|answer| answer.and_then(|text| parse_downloads(text)));
    let weeks = days.map(|days| days.map(weekly));
    let ready = weeks.map(|weeks| weeks.ready().is_some());

    // Three figures
    let [total, recent, last_week] = card.columns();
    total.metric(
        "Downloads",
        field(&info, |info| format_compact(info.downloads)),
    );
    recent.metric(
        "Last 90 days",
        field(&info, |info| format_compact(info.recent)),
    );
    last_week
        .metric(
            "Last full week",
            weeks.map(|weeks| format_compact(latest(weeks, "downloads"))),
        )
        .delta(
            weeks.map(|weeks| latest(weeks, "growth") * 100.0),
            "% vs the week before",
        )
        .visible(&ready);

    // The chart
    card.load_status(&weeks);
    card.area_chart(&weeks, "date", "downloads")
        .title("Downloads per week")
        .height(260)
        .visible(&ready);
    card.link(
        "Open on crates.io",
        field(&info, |info| {
            format!("https://crates.io/crates/{}", info.name)
        }),
    );

    dapp.footer().markdown(
        "Built with [Dappr](https://github.com/davidedelpapa/dappr). \
         Data from [crates.io](https://crates.io). Not an official crates.io project.",
    );
}

/// What the page says about a crate.
#[derive(Clone)]
struct CrateInfo {
    name: String,
    description: String,
    version: String,
    downloads: f64,
    recent: f64,
}

impl CrateInfo {
    /// Reads the answer to `crate_url`.
    fn from_json(text: &str) -> Result<Self, String> {
        let json: Value =
            serde_json::from_str(text).map_err(|error| error.to_string())?;
        let info = &json["crate"];
        let words = |key: &str| info[key].as_str().unwrap_or_default().to_string();
        let number = |key: &str| info[key].as_f64().unwrap_or_default();
        Ok(CrateInfo {
            name: words("name"),
            description: words("description"),
            version: words("default_version"),
            downloads: number("downloads"),
            recent: number("recent_downloads"),
        })
    }
}

/// One field of the crate, kept up to date: empty, or 0, while there is none.
fn field<T: Default + Clone + 'static>(
    info: &Signal<Loadable<CrateInfo>>,
    read: impl Fn(&CrateInfo) -> T + 'static,
) -> Signal<T> {
    info.map(move |info| info.ready().map(&read).unwrap_or_default())
}

/// Where crates.io describes a crate, or nothing if `name` cannot be one.
fn crate_url(name: &str) -> String {
    let name = name.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if name.is_empty() || !name.chars().all(allowed) {
        return String::new();
    }
    format!("https://crates.io/api/v1/crates/{name}?include=downloads")
}

/// Where crates.io lists a crate's downloads per day.
fn downloads_url(name: &str) -> String {
    format!("https://crates.io/api/v1/crates/{name}/downloads")
}

/// Reads the answer to `downloads_url`: rows with a date and its downloads.
fn parse_downloads(text: &str) -> Result<DTable, DataError> {
    let versions = DTable::from_json_at(text, "/version_downloads")?;
    let others = DTable::from_json_at(text, "/meta/extra_downloads")?;
    Ok(DTable::with_columns(&["date", "downloads"])
        .append(&versions)
        .append(&others))
}

/// The last 11 full weeks: the Monday each starts on, its downloads, and its
/// growth over the week before.
fn weekly(days: &DTable) -> DTable {
    // From 83 days ago to 7 days ago there are always 11 Mondays, and the
    // week that each one starts is over.
    let (first, last) = (days_ago(83), days_ago(7));
    days.dates_to("date", Period::Week)
        .group_by("date")
        .sum("downloads")
        .fill_dates_between("date", Period::Week, first.as_str(), last.as_str())
        .fill_missing("downloads", 0)
        .filter(|row| {
            row.text("date")
                .is_some_and(|date| date >= first.as_str() && date <= last.as_str())
        })
        .with_window("growth", Window::pct_change("downloads"))
}

/// The date this many days ago, such as 2026-12-21.
fn days_ago(days: u32) -> String {
    const DAY: f64 = 24.0 * 60.0 * 60.0 * 1000.0; // in milliseconds
    let then = Date::new(&(Date::now() - f64::from(days) * DAY).into());
    String::from(then.to_iso_string())[..10].to_string()
}

/// A number from the last week, or 0 until the weeks arrive.
fn latest(weeks: &Loadable<DTable>, column: &str) -> f64 {
    weeks
        .ready()
        .and_then(|weeks| weeks.rows().last())
        .and_then(|row| row.number(column))
        .unwrap_or(0.0)
}
# fn main() {}
```

## The rest of Crate Pulse

The full app is made the same way, in [a few files](https://github.com/davidedelpapa/CratePulse/tree/main/src). Some of
its functions have the names used here.

| File | What it does | In this book |
|---|---|---|
| [`lib.rs`](https://github.com/davidedelpapa/CratePulse/blob/main/src/lib.rs) | the page, from top to bottom; loads the 1,000 most downloaded crates | [`fetch_table`](loading.md#from-a-url-fetch_table) |
| [`sidebar.rs`](https://github.com/davidedelpapa/CratePulse/blob/main/src/sidebar.rs) | suggests names as you type; picks one crate, or several | [`suggest`](inputs.md#suggestions-as-you-type-suggest), [`multiselect`](inputs.md#several-choices-multiselect) |
| [`card.rs`](https://github.com/davidedelpapa/CratePulse/blob/main/src/card.rs) | one crate, in three tabs; asks for its versions only when their tab is open | [Tabs](layout.md#tabs), [`copy_button`](buttons.md#a-button-that-copies) |
| [`compare.rs`](https://github.com/davidedelpapa/CratePulse/blob/main/src/compare.rs) | several crates on one chart, each fetched on its own | [`fetch_texts`](loading.md#a-list-of-urls-fetch_tables), [`series_by`](charts.md#one-series-per-value-comparing-what-was-picked) |
| [`leaderboard.rs`](https://github.com/davidedelpapa/CratePulse/blob/main/src/leaderboard.rs) | the totals of crates.io, and the table: search, pages, a click opens the crate | [Showing a table](data.md#showing-a-table) |
| [`crates_io.rs`](https://github.com/davidedelpapa/CratePulse/blob/main/src/crates_io.rs) | every address and answer of crates.io, as in steps 2 to 4 | [`from_json_at`](data.md#loading-csv-and-json) |
| [`weekly.rs`](https://github.com/davidedelpapa/CratePulse/blob/main/src/weekly.rs) | step 5 | [Weeks, months and years](transform.md#weeks-months-and-years) |

The site itself is only files, on GitHub Pages. [A
workflow](https://github.com/davidedelpapa/CratePulse/blob/main/.github/workflows/deploy.yml) builds it at every
change, and once a day to refresh the list of the 1,000 crates.

Things to try next, on the way there:

- the version number as a link to its page on [docs.rs](https://docs.rs);
- a table of the weeks in an [expander](layout.md#expanders), with their growth;
- a second crate on the same chart.

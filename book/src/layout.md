# Layout

Layout methods return a **`Container`**: a region of the page that has every
method the page has. You fill a container exactly like the page, and
containers nest.

![The layout example: a sidebar, two cards, two tabs with Notes picked, columns nested in columns, and an expander](images/layout.png)

## Columns

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
// As many columns as names you bind
let [left, middle, right] = dapp.columns();
left.subheader("One");
middle.subheader("Two");
right.subheader("Three");

// Relative widths: the first is three times the second
let [wide, narrow] = dapp.columns_weighted([3, 1]);
wide.text("Main content");
narrow.text("Side notes");
# }
```

On narrow screens (phones), columns stack vertically.

When the number of columns comes from the data, `columns_n` takes it as a
number and returns a `Vec`:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let regions = ["North", "South", "East", "West"];
for (column, region) in dapp.columns_n(regions.len()).iter().zip(regions) {
    column.subheader(region);
}

// Rows of three: the last row keeps the same widths, even if not full
let products = ["Tea", "Coffee", "Cocoa", "Juice", "Water"];
for row in products.chunks(3) {
    for (column, product) in dapp.columns_n(3).iter().zip(row) {
        column.card().text(*product);
    }
}
# }
```

## Cards, sections and plain containers

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let card = dapp.card();                      // a bordered box
card.text("Inside a card");

let titled = dapp.card_titled("Revenue");    // a card with a header bar
titled.subheader("1.2M");

let region = dapp.select("Region", &["North", "South"]);
dapp.card_titled(live!("Sales in the {}", region.value()));  // a title can follow a Signal

let section = dapp.section();                // a <section>, with space after it
section.text("A group of things");

let plain = dapp.container();                // an invisible <div>
plain.text("Grouped, to style or remove together");
# }
```

A plain `container()` is also how you reserve a place and fill it later:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let results = dapp.container();
dapp.text("This paragraph comes after the container…");
results.text("…but this one is shown above it.");
# }
```

## Expanders

A collapsible section: only the label shows until it is clicked.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let help = dapp.expander("How is this computed?");
help.text("Shown only when expanded.");

let details = dapp.expander_open("Details");   // starts open
details.text("Visible from the start.");
# }
```

The label can follow a Signal, like the title of a card.

## Tabs

A row of labels, and under it one panel per label, of which one is shown at a
time. Like `columns`, the number of tabs is the number of names you bind, and
each tab is a container:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, sales: Signal<DTable>) {
let [chart, data] = dapp.tabs(["Chart", "Data"]);
chart.line_chart(&sales, "month", "revenue");
data.table(&sales);
# }
```

- **The first tab is shown to begin with.** Clicking a label shows its panel.
  On the keyboard, the left and right arrows move between the labels, and
  Home and End go to the first and the last.
- **A chart in a tab** takes the width of its panel when its tab is shown.
- **From code:** `select()` shows a tab, and `shown()` is a `Signal<bool>`
  that is `true` while it is shown, to follow it or to start costly work only
  once the tab is opened.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let [overview, versions] = dapp.tabs(["Overview", "Versions"]);
overview.text("Shown first.");
versions.select(); // open on the second tab instead
dapp.caption(versions.shown().map(|on| {
    if *on { "Newest first." } else { "" }.to_string()
}));
# }
```

`tabs_in_address(name, labels)` also keeps the tab shown in the page's
address, like [`in_address`](inputs.md#in-the-address-links-that-open-the-app-as-it-was)
does for inputs. A link with `?tab=versions` opens the app on that tab:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let [overview, notes] = dapp.tabs_in_address("tab", ["Overview", "Release notes"]);
# let _ = (overview, notes);
# }
```

- **In the address, a tab is its label** in lower case, with a dash for each
  run of spaces and punctuation: "Release notes" is `release-notes`. The
  first tab is no parameter at all, and a value that names no tab is dropped.
- **Each tab the viewer picks is a step in the browser's history,** so Back
  returns to the tab before. A `select()` from code changes the address in
  place, without a step.

## The sidebar

One per app, on the left of the page; on narrow screens it sits above it. It is
the usual home for the inputs that drive the page.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let sidebar = dapp.sidebar();
sidebar.subheader("Filters");
let city = sidebar.text_input("City");
let year = sidebar.select("Year", &[2024, 2025, 2026]);

dapp.text(live!("Weather in {}", city.value()));
# let _ = year;
# }
```

Calling `sidebar()` again, from anywhere, returns the same sidebar.

## The footer

One per app, below everything else, in small muted text: who made it, where
the data comes from, a link to the source.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.footer().markdown(
    "Built with [Dappr](https://github.com/davidedelpapa/dappr). Data from \
     [crates.io](https://crates.io).",
);
# }
```

It is a container, so it takes anything the page does. It is as wide as the
page, whatever [its width](#centering-and-widths), and stays beside the
sidebar if there is one. When the page is shorter than the window, the footer
sits at the bottom of the window. `footer()` returns the same one each time.

## The nav bar

Every app has a slim bar across the top, which stays in view while the page
scrolls. On the right is a button that turns the page light or dark, and the
viewer's choice is kept for their next visit (see
[Light and dark](styling.md#light-and-dark)). The left is empty until you
give the bar a title:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.nav().title("Orders explorer");

// A title can follow a Signal, like any text
let region = dapp.sidebar().select("Region", &["North", "South"]);
dapp.nav().title(live!("Sales: {}", region.value()));
# }
```

`nav()` returns a `Nav`, the same bar whoever asks. Like any component it
can be hidden, and so can its button:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.nav().theme_button().visible(false); // an app with one theme
dapp.nav().visible(false);                // no bar at all
# }
```

A page that shows the app inside a frame of its own can open it with
`?embed=true` in the address (`https://example.com/app/?embed=true`): the
app then starts with the bar hidden, and the footer too if it has one.

### A menu

Links go on the right of the bar, next to the button. A dropdown is a label
that opens a short list of links:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.nav()
    .link("Docs", "https://docs.rs/dappr")
    .link("Help", "#help"); // jumps to the part of the page with id="help"

dapp.nav()
    .dropdown("Data")
    .link("Orders (CSV)", "orders.csv")
    .link("Products (JSON)", "products.json");

dapp.expander("Help").set_id("help");
# }
```

A link takes any address: another page, a file, or `#an-id` on this page,
which scrolls there, clear of the bar. Give a component its id with
`set_id(..)`. Picking a link closes the dropdown it was in.

On screens narrower than 768px the menu folds behind a ☰ button, which
opens it as a list below the bar. The button shows only when the menu has
something in it.

## Centering and widths

`centered()` puts any component in the middle of its row: its text, and the
component itself when it is narrower than the row, as a button or an image
is. On a container it centers everything in it, including what is added
later:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.title("Crate Pulse").centered();

let hero = dapp.container().centered();
hero.text("The Rust ecosystem, live.");
hero.button("Look up a crate");
# }
```

The container itself keeps its place and width, so a centered column stays as
wide as the others. Table cells and the text typed in a field keep their own
alignment.

`max_width(rem)` makes a component at most that wide, in the middle of its
row: a narrower column for a form or a login box. What is in it stays
aligned as it was; add `centered()` for that too.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let login = dapp.card_titled("Sign in").max_width(24);
login.text_input("Name");
login.button("Sign in");
# }
```

The width is in rem, the height of the page's text: 16 pixels on a phone, up
to 21 on a wide screen, since Pico scales the text with the window. A line of
32rem holds about 65 characters. On a narrower screen the component takes the
whole row, as before.

`middle()` makes a container at least as tall as the window below the nav
bar, with its content in the middle of that height: a welcome screen, or a
message while there is nothing to show yet.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let welcome = dapp.container().centered().middle();
welcome.title("Welcome");
welcome.button("Begin");
# }
```

For the whole page, `page_width` picks one of three widths:

| `PageWidth` | The page is | Streamlit |
|---|---|---|
| `Narrow` | one reading column of at most 46rem, in the middle | `layout="centered"` |
| `Normal` | Pico's container, up to 1450 pixels (the default) | |
| `Full` | the whole window, less a small margin | `layout="wide"` |

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.page_width(PageWidth::Full);
# }
```

It is the page's width whichever container it is called on. On screens
narrower than the width chosen, the page fills the screen as usual.

## Nesting

Containers have every method the page has, including the layout ones:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let [left, right] = dapp.columns();
let card = left.card_titled("Totals");
let [a, b] = card.columns();
a.subheader("120");
b.subheader("4.2K");
right.expander("More").text("Nested three levels deep.");
# }
```

## Filling a container with a `with` block

`text!` writes to the page. Inside `container.with(|c| { ... })`, it writes
to the container instead — the counterpart of Streamlit's `with col:`.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let [left, right] = dapp.columns();

left.with(|col| {
    subheader!("In the left column");
    text!("So is this.");
    col.button("And this button");
});
right.with(|_| subheader!("In the right column"));

text!("Back on the page, under both columns.");
# }
```

The closure also receives the container, for calling methods on it. `with`
returns whatever the closure returns, which is handy for building a widget
inside a container and keeping it:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let name = dapp.card().with(|card| card.text_input("Name"));
# let _ = name;
# }
```

Inside a `with` block, the text macros write to the container being filled,
and `dapp!(dapp, { .. })` names it, for a helper function that is not handed
it.

## Showing and hiding

`visible` shows or hides any component, a container included. Give it a `bool`,
or a `Signal<bool>` to follow:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let sidebar = dapp.sidebar();
let custom = sidebar.switch("Custom range", false);

// Shown only while the switch is on.
let range = sidebar.container().visible(custom.value());
let from = range.number("From", 0.0);
let to = range.number("To", 100.0);
# let _ = (from, to);
# }
```

A hidden component keeps its state (what was typed, what was drawn) and keeps
following its Signals, so showing it again is instant. While hidden it takes no
room: a hidden sidebar gives its width to the page, and a hidden column gives
its share to the other columns. Calling `visible` again replaces the previous
condition.

To show one of several groups, derive one condition per group from the same
choice:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let source = dapp.radio("Where from", &["A URL", "A file"]).value();
let shown_for = |choice: &'static str| source.map(move |s| *s == choice);

let url_group = dapp.container().visible(shown_for("A URL"));
url_group.text_input("URL");
let file_group = dapp.container().visible(shown_for("A file"));
file_group.file_upload("File");
# }
```

## Emptying and removing

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let results = dapp.container();

dapp.button("Refresh").pressed(move || {
    results.clear();                    // empty it…
    results.text("Fresh results.");     // …and fill it again
});
# }
```

`clear()` empties a container; `unmount()` removes a container (or any
component) from the page. Both also end what the removed components were
listening to. See [Pages that change while the app runs](dynamic.md).

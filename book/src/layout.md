# Layout

Layout methods return a **`Container`**: a region of the page that has every
method the page has. You fill a container exactly like the page, and
containers nest.

![Sidebar, columns, cards and an expander](images/layout.png)

## Columns

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
// As many columns as names you bind
let [left, middle, right] = dapp.columns();
left.h4_static("One");
middle.h4_static("Two");
right.h4_static("Three");

// Relative widths: the first is three times the second
let [wide, narrow] = dapp.columns_weighted([3, 1]);
wide.p_static("Main content");
narrow.p_static("Side notes");
# }
```

On narrow screens (phones), columns stack vertically.

## Cards, sections and plain containers

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let card = dapp.card();                      // a bordered box
card.p_static("Inside a card");

let titled = dapp.card_titled("Revenue");    // a card with a header bar
titled.h3_static("1.2M");

let section = dapp.section();                // a <section>, with space after it
section.p_static("A group of things");

let plain = dapp.container();                // an invisible <div>
plain.p_static("Grouped, to style or remove together");
# }
```

A plain `container()` is also how you reserve a place and fill it later:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let results = dapp.container();
dapp.p_static("This paragraph comes after the container…");
results.p_static("…but this one is shown above it.");
# }
```

## Expanders

A collapsible section: only the label shows until it is clicked.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let help = dapp.expander("How is this computed?");
help.p_static("Shown only when expanded.");

let details = dapp.expander_open("Details");   // starts open
details.p_static("Visible from the start.");
# }
```

## The sidebar

One per app, on the left of the page; on narrow screens it sits above it. It is
the usual home for the inputs that drive the page.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let sidebar = dapp.sidebar();
sidebar.h4_static("Filters");
let city = sidebar.text_input("City");
let year = sidebar.select("Year", &[2024, 2025, 2026]);

dapp.p("Weather in {}", city.value(), Some("Pick a city in the sidebar"));
# let _ = year;
# }
```

Calling `sidebar()` again, from anywhere, returns the same sidebar.

## Nesting

Containers have every method the page has, including the layout ones:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let [left, right] = dapp.columns();
let card = left.card_titled("Totals");
let [a, b] = card.columns();
a.h3_static("120");
b.h3_static("4.2K");
right.expander("More").p_static("Nested three levels deep.");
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
    text!("In the left column", _h4);
    text!("So is this.");
    col.button("And this button");
});
right.with(|_| text!("In the right column", _h4));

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

Inside a `with` block, `dapp!` also gives the container being filled.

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
# use std::rc::Rc;
# fn demo(dapp: &Dapp) {
let results = Rc::new(dapp.container());
let results_for_button = Rc::clone(&results);

dapp.button("Refresh").pressed(move || {
    results_for_button.clear();                          // empty it…
    results_for_button.p_static("Fresh results.");       // …and fill it again
});
# }
```

`clear()` empties a container; `unmount()` removes a container (or any
component) from the page. Both also end what the removed components were
listening to. See [Pages that change while the app runs](dynamic.md).

# Inputs

Every input adds a labelled control to the page and returns a **`Field<T>`**.
Its `.value()` is a `Signal<T>` of the right type: no parsing strings.

| Method | Control | Value type |
|---|---|---|
| `text_input` | single-line text | `String` |
| `textarea` | multi-line text | `String` |
| `number` | number box | `f64` |
| `slider` | slider | `f64` |
| `integer` | number box for whole numbers | `i64` |
| `integer_slider` | slider over whole numbers | `i64` |
| `checkbox` | checkbox | `bool` |
| `switch` | on/off toggle | `bool` |
| `select` | dropdown | the option you picked |
| `radio` | radio buttons | the option you picked |
| `multiselect` | chips and a search box | a `Vec` of the options you picked |
| `file_upload` | file picker | `Option<UploadedFile>` |

![Every kind of input in one form](images/inputs.png)

## Text

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let name = dapp.text_input("Name").placeholder("Ada Lovelace");
let bio = dapp.textarea("About you").rows(4).placeholder("A few words");

dapp.text(live!("Hello, {}!", name.value()));
# let _ = bio;
# }
```

`placeholder` is the grey hint shown while the box is empty; `rows` sets a
textarea's height.

### Suggestions as you type: `suggest`

`suggest` gives a text input a list of options to suggest from. As the
viewer types, the best matches show under the box, to pick with a click, or
with the arrow keys and Enter:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let name = dapp
    .text_input("Crate")
    .suggest(&["serde", "serde_json", "tokio", "rand"]);
# let _ = name;
# }
```

- **Names that start with what is typed come first,** shortest first, so
  `serde` comes before `serde_json`; then names that contain it elsewhere, in
  their own order. Case doesn't matter.
- **It stays quick with a long list:** ten suggestions at a time, and a note
  that says how many more match. A list of 180,000 names answers each key in
  a few milliseconds.
- **The value is still the text in the box.** A suggestion fills it in, and
  anything else typed is fine too: a value that isn't an option is still the
  value. For a value that can only be one of the options, use a `select`.

The options can be any `Display` type, given as a `Vec`, a slice, an array, or
a `Signal` of a `Vec` for options that arrive later. The list follows the
Signal, so it can show names loaded from a file:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let crates = fetch_table("crates.csv");
// The names once the file is in; none until then.
let names = crates.map(|crates| match crates.ready() {
    Some(table) => table
        .rows()
        .filter_map(|row| row.text("name").map(String::from))
        .collect(),
    None => Vec::new(),
});
let name = dapp.text_input("Crate").suggest(&names).in_address("crate");
# let _ = name;
# }
```

### Spellings that mean the same: `match_as`

Some names are written in more than one way: crates.io takes `wasm_bindgen`
and `wasm-bindgen` for the same crate. `match_as` takes a function that
prepares a text before it is matched. It is applied to every option and to
what is typed, so the two are compared in one spelling:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, names: Vec<String>) {
let name = dapp
    .text_input("Crate")
    .suggest(&names)
    .match_as(|text| text.replace('_', "-"));   // wasm_b finds wasm-bindgen
# let _ = name;
# }
```

The function gets the text in lower case. Only the matching changes: the list
shows the options as they are written, with the part that matched in bold, and
the value is still the text typed or picked. The same function can take out
accents, or leave out spaces and punctuation: `text.replace([' ', '-'], "")`.

## Numbers: `number` and `slider`

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
// number(label, starting value), then optional limits
let price = dapp.number("Price", 9.5).min(0.0).max(1000.0).step(0.5);

// slider(label, min, max, starting value)
let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0);
let opacity = dapp.slider("Opacity", 0.0, 1.0, 0.8).step(0.05);
# let _ = (price, quantity, opacity);
# }
```

- Both give an `f64`. For counts and other whole numbers, use `integer` and
  `integer_slider`, below.
- A number box accepts decimals unless you set a `step`.
- While the box is empty or half-typed (`-`, `1e`), the value stays what it last
  was, rather than becoming `NaN` or zero.
- A slider shows its current value at the right of its label. Between whole
  numbers it moves in steps of 1, otherwise freely, unless you set `step`.

## Whole numbers: `integer` and `integer_slider`

The same two controls for whole numbers. They give an `i64`, step by 1, and
never show decimals:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
// integer(label, starting value), then optional limits
let copies = dapp.integer("Copies", 1).min(1).max(99);

// integer_slider(label, min, max, starting value)
let rooms = dapp.integer_slider("Rooms", 1, 10, 2);
let every_other = dapp.integer_slider("Floor", 0, 20, 4).step(2);

dapp.text(live!("{} copies, {} rooms", copies.value(), rooms.value()));
# let _ = every_other;
# }
```

- `min`, `max` and `step` take whole numbers too.
- To mix with `f64` values, convert with `as`: `*rooms as f64`, as in
  `rooms.value().map(|rooms| 80.0 * *rooms as f64)`.
- While the box is empty, half-typed (`-`) or holds a decimal (`2.5`), the
  value stays the last whole number it had.

## Yes or no: `checkbox` and `switch`

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let agree = dapp.checkbox("I agree to the terms", false);
let dark = dapp.switch("Dark mode", true);

let ready = agree.value().map(|ok| if *ok { "Ready" } else { "Please agree first" });
dapp.text(ready);
# let _ = dark;
# }
```

## Choices: `select` and `radio`

Both take a slice of options and start on the first. The value is **the option
itself**, not its text, so options can be strings, numbers or your own types:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let unit = dapp.select("Unit", &["km", "miles"]);          // Field<&str>
let year = dapp.select("Year", &[2024, 2025, 2026]);       // Field<i32>
let size = dapp.radio("Size", &["S", "M", "L"]);
# let _ = (unit, year, size);
# }
```

`radio` suits a handful of options; `select` scales to many. For a value
that is one of a very long list, a text input with
[`suggest`](#suggestions-as-you-type-suggest) finds it faster.

With string options the value is a `&str`, so a closure given to `map` receives
a reference to it, a `&&str`. Compare through one `*`:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let unit = dapp.select("Unit", &["km", "miles"]).value();      // Signal<&str>
let per_km = unit.map(|unit| if *unit == "km" { 1.0 } else { 1.609 });
# let _ = per_km;
# }
```

Inside `computed!` the name is the value itself, a plain `&str`: `unit == "km"`.

### Your own types as options

Anything that is `Display + Clone + PartialEq` works. `Display` is what the user
reads; the value you get back is the real thing:

```rust
# use dappr::prelude::*;
use std::fmt;

#[derive(Clone, Copy, PartialEq)]
enum Plan { Free, Pro, Team }

impl Plan {
    fn monthly_price(self) -> f64 {
        match self { Plan::Free => 0.0, Plan::Pro => 12.0, Plan::Team => 40.0 }
    }
}

impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self { Plan::Free => "Free", Plan::Pro => "Pro", Plan::Team => "Team" })
    }
}

# fn demo(dapp: &Dapp) {
let plan = dapp.radio("Plan", &[Plan::Free, Plan::Pro, Plan::Team]);
let price = plan.value().map(|plan| format!("{:.2} a month", plan.monthly_price()));
dapp.text(price);
# }
```

### Options from the data

A common pattern: offer the values found in a column of a table.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let orders = DTable::from_csv("region,units\nNorth,3\nSouth,5\nNorth,2").unwrap();

let mut regions = vec!["All regions".to_string()];
if let Some(column) = orders.column("region") {
    regions.extend(column.unique().iter().map(|cell| cell.to_string()));
}
let region = dapp.select("Region", &regions);       // Field<String>
# let _ = region;
# }
```

## Several choices: `multiselect`

`multiselect` picks any number of options. The ones picked show as chips;
a box under them suggests more as you type, the same way
[`suggest`](#suggestions-as-you-type-suggest) does, so it works for five
options or a hundred thousand:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let picked = dapp
    .multiselect("Compare", &["serde", "tokio", "rand", "syn"])
    .placeholder("Add a crate…");
text!("Comparing {}", picked.value().map(|names| names.join(" and ")));
# }
```

The value is a `Vec` of the options picked, in the order they were picked,
and nothing is picked at the start (`with_value(vec![…])` picks some).

- **A click on a chip takes it out,** as do Enter and Space on it; Backspace
  in the empty box takes out the last one.
- **The list leaves out what's already picked,** and stays open after a pick
  for the next one. Escape closes it.
- **Only options can be picked:** typing something that isn't one picks
  nothing.
- **Spellings that mean the same** are matched with
  [`match_as`](#spellings-that-mean-the-same-match_as), as for `suggest`.

It is a `MultiSelect<T>`, which works as a `Field<Vec<T>>`: `value()`, `get()`,
`set(..)`, `update(..)`, `disabled(..)` (which disables the box and every
chip), and [`in_address`](#in-the-address-links-that-open-the-app-as-it-was).
The options can be a `Signal` of a `Vec`, as for `suggest`.

## Files: `file_upload`

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let upload = dapp.file_upload("Your data").accept(".csv,.tsv,.json");
let data = upload.table();     // Signal<Loadable<DTable>>
dapp.load_status(&data);       // says why, if the file can't be read
dapp.table(&data);
# }
```

The file is read inside the browser and never sent anywhere. The value is
`None` until a file is picked, then an `UploadedFile` with `name()`, `size()`,
`text()`, `bytes()` and `table()`. More in [Loading data while the app
runs](loading.md).

## What every field can do

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let name = dapp
    .text_input("Name")
    .with_value("Ada");   // a starting value

let current: String = name.get();     // the value right now
name.set("Grace".to_string());        // change it: the box follows
name.set_disabled(true);              // grey it out (or `.disabled(true)` when building)

let value: Signal<String> = name.value();   // to pass on to other things
# let _ = (current, value);
# }
```

`disabled` and `set_disabled` also take a `Signal<bool>` to follow, as in
`.disabled(custom.value().map(|on| !on))`, and any field can be hidden with
`visible` (see [Layout](layout.md#showing-and-hiding)).

Setting a field's value from code updates the control on the page; that is how
a "Reset" button works:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0);
let express = dapp.switch("Express delivery", false);

dapp.button("Reset").pressed(move || {
    quantity.set(3.0);
    express.set(false);
});
# }
```

Note that the closure *takes* the fields. If you need a field in two places,
give the closure a clone with [`clone!`](signals.md#handing-a-signal-to-a-callback-clone):
a clone is another handle to the same field, as a Signal's clone is. `update`
changes the value from the current one.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0);

dapp.button("Reset").pressed(clone!(quantity => move || quantity.set(3.0)));
dapp.button("Double").pressed(clone!(quantity => move || {
    quantity.update(|q| *q = (*q * 2.0).min(20.0))
}));

dapp.text(live!("Quantity: {}", quantity.value()));   // still yours
# }
```

`field.control()` gives the underlying `<input>` (or `<select>`, …) element,
and `element()` the whole field including its label, for styling.

## In the address: links that open the app as it was

`in_address(name)` keeps a field's value in the page's address, as
`?name=value`. Someone who copies the link and sends it opens the app on the
same choices:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
// Opened as /app/?crate=tokio&year=2025, both start there; picking
// another year makes the address /app/?crate=tokio&year=2026.
let name = dapp.text_input("Crate").in_address("crate");
let year = dapp.select("Year", &[2024, 2025, 2026]).in_address("year");
# let _ = (name, year);
# }
```

- **At the start, the address wins:** the field opens on the address's value.
- **Values it can't use are ignored:** text that doesn't read as the field's
  type, or isn't one of a select's or radio's options, is left out, and the
  field keeps its own value.
- **At its starting value, the parameter is left out,** so an app nobody has
  touched keeps a plain address.
- **The address changes in place:** no reload, and no step in the browser's
  history for each change. Back and Forward still move the field when they
  change the address.

It works for any field whose value reads back from its text: text, numbers,
switches, and selects and radios of numbers, strings or your own type (with
`FromStr`).

A `multiselect` keeps its values as a list, `?crates=serde,tokio`. Values that
aren't among its options are left out, unless the options haven't arrived
yet; and a value with a comma of its own can't go in the address, so it stays
picked on the page but out of the link.

Tabs can keep the tab shown in the address too, with
[`tabs_in_address`](layout.md#tabs).

For the parameter itself, `dapp.query_param(name)` gives a `Signal<String>`
that goes both ways: `""` while the address has none, and setting it to `""`
takes it out.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let tab = dapp.query_param("tab");
text!("Showing the {} tab", tab.map(|tab| if tab.is_empty() { "first".to_string() } else { tab.clone() }));
tab.set("downloads".to_string()); // the address is now ?tab=downloads
# }
```

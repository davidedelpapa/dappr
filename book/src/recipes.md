# Recipes

Short answers to "how do I…?".

## Keep a slider and a number box in step

Two fields, one value: each follows the other. `set` does nothing visible when
the value is already right, so this does not loop.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let slider = dapp.slider("Amount", 0.0, 100.0, 25.0);
let exact = dapp.number("Exact amount", 25.0).min(0.0).max(100.0);

let (from_slider, to_number) = (slider.value(), exact.value());
from_slider.subscribe(move |v| if to_number.get() != *v { to_number.set(*v) }).detach();
let (from_number, to_slider) = (exact.value(), slider.value());
from_number.subscribe(move |v| if to_slider.get() != *v { to_slider.set(*v) }).detach();
# }
```

## An "All" option in a filter

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
let mut choices = vec!["All".to_string()];
choices.extend(orders.column("region").map(|c| c.unique()).unwrap_or_default()
    .iter().map(|cell| cell.to_string()));
let region = dapp.select("Region", &choices).value();

let shown = region.map(move |r| {
    orders.filter(|row| r == "All" || row.text("region") == Some(r.as_str()))
});
# let _ = shown;
# }
```

## Show something only when a box is ticked

Give a container the checkbox's Signal with `visible(..)`: it shows while the
box is ticked.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
let show_raw = dapp.checkbox("Show the raw data", false).value();
let raw = dapp.container().visible(show_raw);
raw.table(&orders);
# }
```

The table is built once and only hidden. To build it only when the box is
ticked, clear and refill the container instead, as in [Rebuilding a
section](dynamic.md#rebuilding-a-section-clear-then-fill).

## Keep state of your own in a Signal

A Signal can hold any `Clone` type, so a small struct makes a tidy app state:

```rust
# use dappr::prelude::*;
#[derive(Clone, Default)]
struct Cart { items: Vec<(String, f64)> }

impl Cart {
    fn total(&self) -> f64 { self.items.iter().map(|(_, price)| price).sum() }
}

# fn demo(dapp: &Dapp) {
let cart = Signal::new(Cart::default());

let cart_for_button = cart.clone();
dapp.button("Add a kettle (45.00)").pressed(move || {
    let mut next = cart_for_button.get();
    next.items.push(("Kettle".into(), 45.0));
    cart_for_button.set(next);
});

dapp.text(live!("Cart total: {:.2}", cart.map(|c| c.total())));
# }
```

Read with `get`, change the copy, `set` it back.

## Format numbers for people

```rust
# use dappr::prelude::*;
# fn demo() {
assert_eq!(format_value(1234567.5), "1,234,567.5");   // separators, no float noise
assert_eq!(format_compact(48_250.0), "48.3K");        // short
let percent = format!("{:.1}%", 0.1234 * 100.0);      // plain Rust for the rest
# let _ = percent;
# }
```

## Turn a slider's `f64` into a whole number

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, orders: DTable) {
let rows = dapp.slider("Rows to show", 5.0, 50.0, 10.0).value();
let top = rows.map(move |n| orders.head(*n as usize));
dapp.table(&top);
# }
```

## Something happens after a delay

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let status = Signal::new(String::new());
dapp.text(&status);

let status_for_button = status.clone();
dapp.button("Save").pressed(move || {
    status_for_button.set("Saved.".to_string());
    status_for_button.update_after_delay(String::new(), 2000);   // clear after 2 s
});
# }
```

# Buttons and events

## Buttons

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let clicks = Signal::new(0);

let button = dapp.button("Click me");
let clicks_for_button = clicks.clone();
button.pressed(move || clicks_for_button.set(clicks_for_button.get() + 1));

dapp.text(live!("Clicked {} times", clicks));
# }
```

`pressed` can be called more than once; every callback runs on each click. A
callback may do anything: change Signals, add or remove components, even call
`pressed` again.

A button's label is its text, so it can follow a Signal too: `bind_text`
gives any component text, fixed or following a Signal.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let clicks = Signal::new(0);

let button = dapp.button("");
button.bind_text(live!("Clicked {} times", clicks));    // shown at once
let clicks_for_button = clicks.clone();
button.pressed(move || clicks_for_button.set(clicks_for_button.get() + 1));
# }
```

A button also has a `Signal<bool>` that becomes `true` the first time it is
pressed:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let start = dapp.button("Start");
let started = start.get_signal().map(|s| if *s { "Running" } else { "Waiting" });
dapp.text(live!("Status: {}", started));
# }
```

It never goes back to `false`. To count presses, or to toggle, keep your own
Signal as in the first example.

`disabled` greys a button out; a disabled button cannot be pressed. Give it a
`bool`, or a `Signal<bool>` to follow:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let agree = dapp.checkbox("I agree to the terms", false);
let send = dapp.button("Send").disabled(agree.value().map(|ok| !ok));
# let _ = send;
# }
```

`set_disabled` does the same on a button you already have, from a callback for
instance. The last call wins.

## Adding to the page from a button

A callback runs *after* the `dapp!` block has finished, so it cannot borrow
that block's `dapp`. Keep a container instead, and fill it from the callback:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let log = dapp.container();
let entries = Signal::new(0);

dapp.button("Add an entry").pressed(move || {
    entries.set(entries.get() + 1);
    log.text(format!("Entry number {}", entries.get()));
});
# }
```

The callback takes the container with it. To keep using it outside as well,
give the callback a clone, `log.clone()`: another handle to the same
container, as a Signal's clone is. [Pages that change while the app
runs](dynamic.md) goes further.

## Events on anything

Every component can listen to any DOM event with `add_event_listener`, which
returns a `Subscription`: the listener lasts while you keep it.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let hovered = Signal::new(false);
let card = dapp.card_titled("Hover me");

let enter = hovered.clone();
card.add_event_listener("mouseenter", move |_event| enter.set(true)).detach();
let leave = hovered.clone();
card.add_event_listener("mouseleave", move |_event| leave.set(false)).detach();

let state = hovered.map(|h| if *h { "inside" } else { "outside" });
card.text(live!("The pointer is {}.", state));
# }
```

`.detach()` keeps the listener for the life of the app. Drop the
`Subscription` instead to remove the listener.

The event is a `web_sys::Event`; to read, say, the key of a keyboard event,
add `web-sys` to your dependencies with the `KeyboardEvent` feature and cast
it with `dyn_into`.

## The `Component` trait

Buttons, text, fields, tables, charts and containers are all components. They
share these methods:

| Method | Does |
|---|---|
| `get_element()` | the HTML element itself |
| `id("…")` | sets the `id` |
| `add_class("…")`, `remove_class("…")` | CSS classes |
| `set_attribute(name, value)`, `get_attribute(name)` | any attribute |
| `add_event_listener(event, callback)` | listen to a DOM event |
| `visible(..)` | show or hide it, from a `bool` or a `Signal<bool>` (see [Layout](layout.md#showing-and-hiding)) |
| `unmount()` | remove it from the page, and end what was tied to it |
| `bind_text(..)` | set its text, from text or a `Signal<String>` to follow |

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let delete = dapp.button("Delete everything");
delete.add_class("secondary");            // Pico's grey button
delete.set_attribute("title", "Cannot be undone");   // any attribute
# }
```

Pico has a few button styles built in: the `secondary`, `contrast` and
`outline` classes.

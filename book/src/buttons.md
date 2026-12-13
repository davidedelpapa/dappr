# Buttons and events

## Buttons

A button does two things: it runs your code when it is pressed, and it counts
the presses.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let button = dapp.button("Click me");
dapp.text(live!("Clicked {} times", button.clicks()));

button.pressed(|| {
    // runs on every click
});
# }
```

### Counting: `clicks`

`clicks()` is a `Signal<u32>`: 0 to start with, one more on each press. Follow
it like any other Signal, or `map` it to what you need:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let start = dapp.button("Start");

// Whether it has been pressed at all.
let started = start.clicks().map(|count| *count > 0);
dapp.text(started.map(|s| if *s { "Running" } else { "Waiting" }));

// On or off, changing on each press.
let light = dapp.button("Light");
let on = light.clicks().map(|count| count % 2 == 1);
dapp.text(on.map(|on| if *on { "The light is on" } else { "The light is off" }));
# }
```

A disabled button cannot be pressed, so it does not count. The Signal is the
button's own, so setting it starts the count again, from a callback for
instance:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let add = dapp.button("Add one");
dapp.text(live!("Total: {}", add.clicks()));

let total = add.clicks();
dapp.button("Reset").pressed(move || total.set(0));
# }
```

A button's label is its text, so it can follow a Signal too: `bind_text`
gives any component text, fixed or following a Signal.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let button = dapp.button("");
button.bind_text(live!("Clicked {} times", button.clicks()));    // shown at once
# }
```

### Running code: `pressed`

`pressed` can be called more than once; every callback runs on each click, in
the order they were added. A callback may do anything: change Signals, add or
remove components, even call `pressed` again.

The count goes up *before* the callbacks run, so a callback that reads it gets
the new one:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let send = dapp.button("Send");
let sent = send.clicks();
send.pressed(move || {
    if sent.get() == 3 {
        // the third press
    }
});
# }
```

### Turning it off: `disabled`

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

A callback runs *after* the app function has returned, so it cannot borrow
its `dapp`. Keep a container instead, and fill it from the callback:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let log = dapp.container();
let add = dapp.button("Add an entry");

let entries = add.clicks();
add.pressed(move || {
    log.text(format!("Entry number {}", entries.get()));
});
# }
```

The callback takes the container with it. To keep using it outside as well,
give the callback a clone, with
[`clone!`](signals.md#handing-a-signal-to-a-callback-clone): another handle to
the same container, as a Signal's clone is. [Pages that change while the app
runs](dynamic.md) goes further.

## Events on anything

Every component can listen to any DOM event with `add_event_listener`, which
returns a `Subscription`: the listener lasts while you keep it.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let hovered = Signal::new(false);
let card = dapp.card_titled("Hover me");

card.add_event_listener("mouseenter", clone!(hovered => move |_event| hovered.set(true)))
    .detach();
card.add_event_listener("mouseleave", clone!(hovered => move |_event| hovered.set(false)))
    .detach();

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

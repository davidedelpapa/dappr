# Signals: values that change

A **`Signal<T>`** is a value that can change, and that tells whoever listens
when it does. Inputs give you Signals; components follow them; you derive new
Signals from old ones. It is the one idea everything else in Dappr rests on.

## Making, reading and changing a Signal

```rust
# use dappr::prelude::*;
# fn demo() {
let score = Signal::new(10);

assert_eq!(score.get(), 10);   // read: a copy of the current value
score.set(12);                 // change: everyone listening is told
# }
```

`get` returns a clone, so a Signal holds values that are `Clone`: numbers,
strings, `DTable`s, your own structs.

Cloning a Signal does **not** copy the value. It gives a second handle to the
*same* value, which is how you hand it to a callback:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let score = Signal::new(0);
let score_for_button = score.clone();     // same signal, second handle

dapp.button("+1").pressed(move || {
    score_for_button.set(score_for_button.get() + 1);
});
dapp.p("Score: {}", score, Some("Score: 0"));
# }
```

This "clone it before the closure" dance comes up all the time. Name the clone
after where it goes (`score_for_button`) and it stays readable.

## Deriving one Signal from another: `map`

`map` makes a new Signal that is always a function of another:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let celsius = dapp.slider("Celsius", -20.0, 40.0, 20.0).value();
let fahrenheit = celsius.map(|c| c * 9.0 / 5.0 + 32.0);
let label = fahrenheit.map(|f| format!("{f:.1} °F"));

dapp.p("That is {}", label, Some("That is 68.0 °F"));
# }
```

The closure receives a reference to the new value; whatever it returns is the
derived value. Chains of `map` are fine.

## Two at once: `zip`

`zip` pairs two Signals into a Signal of a tuple, updated when either changes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let price = dapp.number("Price", 9.5).value();
let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0).value();

let total = price.zip(&quantity).map(|(p, q)| p * q);
dapp.p("Total: {}", total, Some("Total: 28.5"));
# }
```

## Any number at once: `computed!`

With three or more inputs, nested `zip`s get hard to read. `computed!` lists
the Signals, then an expression in which each name stands for its *current
value*:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let price = dapp.number("Price", 9.5).value();
let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0).value();
let gift = dapp.checkbox("Gift wrap (+2)", false).value();

let total = computed!(price, quantity, gift => {
    price * quantity + if gift { 2.0 } else { 0.0 }
});
dapp.p("Total: {}", total, Some("Total: 28.5"));
# }
```

The expression re-runs whenever any listed Signal changes. Anything else it
uses — a table to filter, a constant — is moved into it:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let orders = DTable::from_csv("region,units\nNorth,3\nSouth,5\nNorth,2").unwrap();
let region = dapp.select("Region", &["North", "South"]).value();
let minimum = dapp.slider("At least", 0.0, 10.0, 0.0).value();

let shown = computed!(region, minimum => {
    orders.filter(|row| {
        row.text("region") == Some(region) && row.number("units") >= Some(minimum)
    })
});
dapp.table(&shown);
# }
```

## Listening yourself: `subscribe`

Components listen to Signals for you. When you want to run code of your own on
every change, `subscribe`:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let volume = dapp.slider("Volume", 0.0, 11.0, 5.0).value();
let warning = Signal::new(String::new());

let warning_for_volume = warning.clone();
volume
    .subscribe(move |v| {
        let text = if *v > 10.0 { "This one goes to eleven." } else { "" };
        warning_for_volume.set(text.to_string());
    })
    .detach();
dapp.p("{}", warning, None);
# }
```

`subscribe` returns a `Subscription`. **Dropping it unsubscribes.** Either keep
it in a variable for as long as you need it, or call `.detach()` to keep it for
the life of the app, as above. Forgetting both is a mistake the compiler warns
you about.

Most of the time you will not need `subscribe` at all: a derived Signal
(`map`, `computed!`) passed to a component does the same job, and cleans up
after itself.

## Later: `update_after_delay`

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let message = Signal::new("Saving…".to_string());
dapp.p("{}", message.clone(), Some("Saving…"));
message.update_after_delay("Saved.".to_string(), 1500); // in milliseconds
# }
```

## How long a Signal lives

You rarely have to think about this, but it is good to know:

- A Signal lives while something uses it: a handle you hold, a component
  showing it, or a `Subscription` on it.
- A derived Signal (`map`, `zip`, `computed!`) keeps its sources alive, never
  the other way round. When nothing uses it any more, it stops listening and is
  freed.
- A component's link to a Signal lasts while the component is on the page.

So you can create derived Signals freely, even inside callbacks that run many
times: nothing piles up. [Pages that change while the app
runs](dynamic.md) shows this in action.

## Dispatcher: events without a value

A `Signal` carries a value. When you only need to say "it happened", there is
`Dispatcher`: callbacks subscribe to it, and `dispatch()` calls them all. It is
what `Button` uses inside; you will rarely need it directly.

```rust
# use dappr::prelude::*;
# fn demo() {
let saved = Dispatcher::new();
let _log = saved.subscribe(|| web_sys_log("saved"));
saved.dispatch();
# }
# fn web_sys_log(_: &str) {}
```

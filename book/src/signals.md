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
score.update(|s| *s += 1);     // change it from the current value
assert_eq!(score.get(), 13);
# }
```

`get` returns a clone, so a Signal holds values that are `Clone`: numbers,
strings, `DTable`s, your own structs. `update` hands its closure the value to
change in place (`*s += 1`, `list.push(..)`), then tells everyone, as `set`
does.

## Handing a Signal to a callback: `clone!`

Cloning a Signal does **not** copy the value. It gives a second handle to the
*same* value. A callback needs one of its own, because it runs long after the
code around it has finished. `clone!` gives it one:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let score = Signal::new(0);

dapp.button("+1").pressed(clone!(score => move || {
    score.update(|s| *s += 1);    // the clone: the same Signal
}));
dapp.text(live!("Score: {}", score));    // the original, still yours
# }
```

List what the closure needs, then `=>` and the closure, which must be `move`.
The same goes for components and containers: a clone is another handle to the
same thing. Something not in a variable of its own takes a name:
`clone!(log, presses = add.clicks() => move || ..)`.

`clone!` saves you writing the clone by hand, under a second name:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
# let score = Signal::new(0);
let score_for_button = score.clone();     // same Signal, second handle
dapp.button("+1").pressed(move || score_for_button.update(|s| *s += 1));
# }
```

(To count a button's presses, you need no Signal of your own: the button has
one, [`clicks()`](buttons.md#counting-clicks).)

## Deriving one Signal from another: `map`

`map` makes a new Signal that is always a function of another:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let celsius = dapp.slider("Celsius", -20.0, 40.0, 20.0).value();
let fahrenheit = celsius.map(|c| c * 9.0 / 5.0 + 32.0);
let label = fahrenheit.map(|f| format!("{f:.1} °F"));

dapp.text(live!("That is {}", label));
# }
```

The closure receives a reference to the new value; whatever it returns is the
derived value. Chains of `map` are fine.

## Only real changes: `distinct`

`set` tells everyone listening even when the new value equals the old one, and
`map` passes that on. For text on the page it makes no difference. Before
something slow, such as a fetch, `distinct` lets only real changes through:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let search = dapp.text_input("Crate").value();
// Typing a space after the name changes the text, not the URL.
let url = search.map(|name| format!("api/crates/{}.json", name.trim()));
let releases = fetch_table(url.distinct());   // fetched once per URL
# }
```

It works for any value that can be compared with `==`.

## After a pause: `debounced`

A text input changes with every letter. To look something up once the typing
stops, `debounced(ms)` passes a value on when no other has come for that many
milliseconds:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let name = dapp.text_input("Crate").with_value("serde").value();
let settled = name.debounced(400);
// One request per name, not one per letter
let info = fetch_text(settled.map(|name| format!("https://crates.io/api/v1/crates/{name}")));
# let _ = info;
# }
```

The new Signal starts with the value there is, at once. After a change it
keeps the older value until the wait is over, so while the two differ,
something is still to come:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, name: Signal<String>, settled: Signal<String>) {
let typing = computed!(name, settled => name != settled);
dapp.caption("Waiting for you to finish typing…").visible(typing);
# }
```

## Two at once: `zip`

`zip` pairs two Signals into a Signal of a tuple, updated when either changes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let price = dapp.number("Price", 9.5).value();
let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0).value();

let total = price.zip(&quantity).map(|(p, q)| p * q);
dapp.text(live!("Total: {}", total));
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
dapp.text(live!("Total: {}", total));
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

### Naming a Signal in the list

A Signal that is not in a variable of its own, such as an input's `.value()`
or a `map`, can be named in the list: `name = expression`. The expression runs
once, to get the Signal; in the body, `name` is its current value. Plain names
and named expressions mix:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let price = dapp.number("Price", 9.5).value();
let quantity = dapp.integer("Quantity", 3);       // the field itself
let discount = dapp.slider("Discount (%)", 0.0, 50.0, 0.0);

let total = computed!(
    price,
    units = quantity.value(),
    off = discount.value().map(|percent| percent / 100.0)
    => price * units as f64 * (1.0 - off)
);
dapp.text(live!("Total: {:.2}", total));

// The field is still here, for a button to reset it.
dapp.button("Just one").pressed(move || quantity.set(1));
# }
```

## Text from a template: `live!`

`live!` writes a `Signal<String>` from a template, as `format!` writes a
`String`. Each `{}` is filled in with the current value of the next Signal,
and the text is written again whenever one of them changes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let price = dapp.number("Price", 9.5).value();
let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0).value();
let region = "North";

dapp.text(live!("{region}: {} at {:.2} each", quantity, price));
# }
```

Everything `format!` understands works: `{:.2}`, `{:>8}`, `{0}`, and
`{region}` to fill in a plain variable. The Signals are borrowed, as `format!`
borrows its arguments, so you can keep using them afterwards. `live!` follows
up to four; for more, or for a value computed from them, use `computed!`.

Why not `format!`? `format!("Total: {}", total.get())` reads the value once,
so the text never changes. `live!` keeps following.

The text macros call `live!` for you: `text!("Total: {}", total)` is
`dapp.text(live!("Total: {}", total))`. See [Text](text.md#the-macros).

## Listening yourself: `subscribe`

Components listen to Signals for you. When you want to run code of your own on
every change, `subscribe`:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let volume = dapp.slider("Volume", 0.0, 11.0, 5.0).value();
let warning = Signal::new(String::new());

volume
    .subscribe(clone!(warning => move |v| {
        let text = if *v > 10.0 { "This one goes to eleven." } else { "" };
        warning.set(text.to_string());
    }))
    .detach();
dapp.text(warning);
# }
```

`subscribe` returns a `Subscription`. **Dropping it unsubscribes.** Either keep
it in a variable for as long as you need it, or call `.detach()` to keep it for
the life of the app, as above. Forgetting both is a mistake the compiler warns
you about.

Most of the time you will not need `subscribe` at all: a derived Signal
(`map`, `computed!`) passed to a component does the same job, and cleans up
after itself.

## Later: `set_after_delay`

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let message = Signal::new("Saving…".to_string());
dapp.text(&message);
message.set_after_delay("Saved.".to_string(), 1500); // in milliseconds
# }
```

## How long a Signal lives

You rarely have to think about this, but it is good to know:

- A Signal lives while something uses it: a handle you hold, a component
  showing it, or a `Subscription` on it.
- A derived Signal (`map`, `distinct`, `debounced`, `zip`, `computed!`) keeps
  its sources alive, never the other way round. When nothing uses it any more,
  it stops listening and is freed.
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

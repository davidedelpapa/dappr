# Inputs: a pizza order

Typed inputs driving computed values: every control hands you a Signal of the right type, and the order total follows them.

**[Try it live](https://dappr.dev/examples/inputs/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Pizza order: name, size, topping, extras picked as chips, how many and extra cheese on the left; a card with the order and its total on the right" src="screenshot-light.png">
</picture>

## What it shows

- Every kind of input: text, textarea, number, a whole-number slider, checkbox, switch, select, radio and multi-select.
- `suggest` lists names as you type in the name box (any other name works too), and `multiselect` picks extra toppings, shown as chips that a click takes out.
- Inputs are typed: a slider gives an `f64`, `integer_slider` an `i64`, a checkbox a `bool`, and a radio over your own enum gives that enum.
- `Signal::zip` and `map` compute the prices from two Signals at a time, and `computed!` from three, naming each `.value()`; the summary card updates as you change anything.
- Inputs can be driven from code too: "Start over" sets every one back, and the controls follow.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
// Suggestions from the regulars; any other name is fine too.
let name = form
    .text_input("Name")
    .placeholder("Who is it for?")
    .suggest(&["Ada", "Alan", "Grace", "Linus", "Margaret"]);
let size = form.radio("Size", &[Size::Small, Size::Medium, Size::Large]);
let topping = form.select("Topping", &["Margherita", "Funghi", "Diavola"]);
let extras = form
    .multiselect(
        "Extras (+1.00 each)",
        &["Olives", "Basil", "Rocket", "Chilli", "Anchovies"],
    )
    .placeholder("Add a topping…");
let quantity = form.integer_slider("How many", 1, 10, 2);
let extra_cheese = form.checkbox("Extra cheese (+1.50 each)", false);
let tip = form.number("Tip", 0.0).min(0.0).step(0.5);
let delivery = form.switch("Deliver it (+3.00)", true);

// Each pizza: the size's price, plus cheese if ticked, plus each
// extra topping picked.
let unit_price = size
    .value()
    .zip(&extra_cheese.value())
    .map(|(size, cheese)| size.price() + if *cheese { 1.5 } else { 0.0 })
    .zip(&extras.value())
    .map(|(price, extras)| price + extras.len() as f64);
let subtotal = unit_price
    .zip(&quantity.value())
    .map(|(unit, quantity)| unit * *quantity as f64);

// More than two at once: computed! lists the Signals, a variable by
// name or an expression with a name, and each name in the body is the
// current value. The fields stay ours, for the "Start over" button.
let total = computed!(
    subtotal,
    tip = tip.value(),
    delivery = delivery.value()
    => subtotal + tip + if delivery { 3.0 } else { 0.0 }
);
```

## Run it

From the repository root:

```bash
just example-inputs
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Layout](../layout/) · [Data: an orders explorer](../data/) · [All examples](../)

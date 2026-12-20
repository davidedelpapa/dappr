//! # Typed inputs example: a pizza order
//!
//! Every input returns a `Field<T>` whose `.value()` is a `Signal` of the
//! right type -- `f64`, `bool`, `String`, or the option you picked -- so the
//! app computes with values, not with strings.
//!
//! `Signal::map` derives one value from another, and `Signal::zip` pairs two
//! signals up so `map` can use both. `computed!` takes any number at once:
//! each listed by name, or named as `name = expression`.
use dappr::prelude::*;
use std::fmt;

/// Options of a select or radio can be your own type: it needs `Display`
/// (what the user sees), `Clone` and `PartialEq`.
#[derive(Clone, Copy, PartialEq)]
enum Size {
    Small,
    Medium,
    Large,
}

impl Size {
    fn price(self) -> f64 {
        match self {
            Size::Small => 6.0,
            Size::Medium => 8.5,
            Size::Large => 11.0,
        }
    }
}

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Size::Small => "Small",
            Size::Medium => "Medium",
            Size::Large => "Large",
        })
    }
}

#[dappr::main]
fn app(dapp: &Dapp) {
    title!("Pizza order");
    subtitle!("Typed inputs driving computed values");

    let [form, summary] = dapp.columns_weighted([3, 2]);

    // ---- The inputs -------------------------------------------------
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
    let notes = form.textarea("Notes").rows(2);

    // ---- Computed values --------------------------------------------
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
    // current value. The fields stay ours, for "Start over" below.
    let total = computed!(
        subtotal,
        tip = tip.value(),
        delivery = delivery.value()
        => subtotal + tip + if delivery { 3.0 } else { 0.0 }
    );

    // ---- The summary ------------------------------------------------
    let card = summary.card_titled("Your order");
    card.with(|card| {
        let who = name.value().map(|name| {
            if name.trim().is_empty() {
                "someone hungry".to_string()
            } else {
                name.trim().to_string()
            }
        });
        card.text(live!("For {}", who));

        let what = computed!(
            quantity = quantity.value(),
            size = size.value(),
            topping = topping.value(),
            extras = extras.value()
            => if extras.is_empty() {
                format!("{quantity} x {size} {topping}")
            } else {
                format!("{quantity} x {size} {topping} with {}", extras.join(", ").to_lowercase())
            }
        );
        card.text(what);

        card.text(live!("Pizzas: {:.2}", subtotal));
        card.subheader(live!("Total: {:.2}", total));

        card.text(notes.value());
    });

    // Inputs can be driven from code too: the controls follow.
    let reset = summary.button("Start over");
    reset.pressed(move || {
        name.set(String::new());
        size.set(Size::Small);
        topping.set("Margherita");
        extras.set(Vec::new());
        quantity.set(2);
        extra_cheese.set(false);
        tip.set(0.0);
        delivery.set(true);
        notes.set(String::new());
    });
}

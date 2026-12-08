//! # Button example: a button, its count, and a callback
//!
//! `button.clicks()` counts the presses as a `Signal<u32>`, for text to
//! follow. `button.pressed(..)` runs code on every press, after the count
//! has gone up, and can add to the page.
use dappr::prelude::*;

#[dappr::main]
fn app(dapp: &Dapp) {
    title!("Dappr buttons");
    let button = dapp.button("Press me!");

    // How many times it has been pressed: a Signal to follow.
    text!(button.clicks().map(|count| match count {
        0 => "Not pressed yet".to_string(),
        1 => "Pressed once".to_string(),
        n => format!("Pressed {n} times"),
    }));

    // A callback runs on every press, after the count has gone up, and can
    // add to the page: a new line each time.
    let clicks = button.clicks();
    button.pressed(move || {
        let n = clicks.get();
        text!("Press number {n}");
    });
}

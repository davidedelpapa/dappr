use dappr::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn run() {
    dapp!(dapp, {
        title!("Dappr buttons");
        let button = dapp.button("Press me!");
        button.pressed(move || {
            text!("Button pressed"); // a new line on every press
        });
        text!(button.get_signal().map(|pressed| {
            if *pressed {
                "Button has been pressed"
            } else {
                "Button not pressed yet"
            }
        }));
    });
}

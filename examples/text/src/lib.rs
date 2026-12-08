//! # Text example: every kind of text, fixed or following an input
//!
//! Each kind of text has a method, on the page and on every container:
//! `title`, `subtitle`, `header`, `subheader`, `text` and `caption`. Each
//! takes fixed text or a Signal to follow.
//!
//! Each also has a macro of the same name, which writes to the current
//! container and reads its text as `println!` does: each `{}` is filled in
//! with the next Signal, and kept up to date.
use dappr::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn run() {
    dapp!(dapp, {
        title!("Dappr text examples");
        subtitle!("Every kind of text, fixed or following what you type");

        // ---- Fixed text --------------------------------------------------
        header!("Fixed text");
        text!("A paragraph. Each kind of text has a macro, like this one, and a method.");
        subheader!("A smaller heading");
        caption!("A caption: small, muted text, to say what a chart or a table shows.");

        // ---- Text that follows an input ----------------------------------
        header!("Text that follows an input");
        let name = dapp.text_input("Your name").with_value("Ada".to_string());
        let letters = name.value().map(|name| name.chars().count());

        // Each {} is filled in with the next Signal: at once, and again on
        // every change.
        text!("Hello, {}! That is {} letters.", name.value(), letters);

        // Format specs work too, and {badge} fills in a plain variable.
        let badge = 12;
        let share = letters.map(move |count| *count as f64 * 100.0 / badge as f64);
        text!("They fill {:.0}% of a {badge}-letter badge.", share);

        // The methods take a Signal of text; live! writes one from a template.
        let capitals = name.value().map(|name| name.to_uppercase());
        dapp.caption(live!("In capitals: {}", capitals));

        // ---- Markdown and raw HTML ---------------------------------------
        header!("Markdown and HTML");
        markdown!("**Markdown** works too, with *emphasis* and `code`.");
        markdown!("Your name has **{}** letters.", letters);
        // Raw HTML is inserted as it is: never give it text from a user.
        dapp.html("<p>Raw HTML, <mark>inserted as it is</mark>.</p>");
    });
}

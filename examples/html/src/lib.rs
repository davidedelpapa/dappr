//! # Raw HTML example
//!
//! `dapp.html(..)` inserts HTML as it is: only for HTML you wrote.
//! `dapp.sanitized_html(..)` cleans HTML from elsewhere first, keeping as
//! much markup as the level allows. Both take fixed HTML or a Signal to
//! follow.
use dappr::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn run() {
    dapp!(dapp, {
        title!("Raw HTML example");
        dapp.html("<h2>This is an example of injected raw HTML</h2>");
        dapp.html("<p>This is another example of injected raw HTML.</p>");
        #[cfg(feature = "sanitizehtml")]
        sanitized(dapp);
    });
}

/// HTML from elsewhere, sanitized before it is shown. Needs the
/// `sanitizehtml` feature, on by default in this example.
#[cfg(feature = "sanitizehtml")]
fn sanitized(dapp: &Dapp) {
    dapp.sanitized_html(
        "<h1>This is an example of sanitized HTML instead.</h1>",
        Sanitize::Basic,
    );
    dapp.sanitized_html(
        "This is another example of sanitized HTML which removes <a href='#'>links</a> and <span>blocks</span> but leaves <em>inline markup</em>.",
        Sanitize::Restricted,
    );

    // HTML typed by the user: every tag is removed, as you type.
    let input = dapp
        .text_input("Insert some HTML code")
        .with_value("<b>Bold</b> and <i>italic</i>".to_string());
    dapp.sanitized_html(
        live!("Your HTML, with every tag removed: {}", input.value()),
        Sanitize::RemoveAll,
    );
}

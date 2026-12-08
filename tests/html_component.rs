#![allow(dead_code)]
use dappr::prelude::*;
use wasm_bindgen_test::*;
use web_sys::{window, Document};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn test_html_insertion() {
    let dapp = Dapp::new();
    dapp.html("<h1>Test RawHtml</h1>");

    let document: Document = window().unwrap().document().unwrap();
    let body = document.body().unwrap();
    let content = body.inner_html();

    assert!(content.contains("<h1>Test RawHtml</h1>"));
}

/// The HTML a component shows.
fn shown(component: &impl Component) -> String {
    component.get_element().inner_html()
}

/// HTML following a Signal shows its current value at once, inserted as
/// it is, and each new one.
#[wasm_bindgen_test]
fn test_html_shows_its_signal_at_once_and_as_it_is() {
    let dapp = Dapp::new();
    let typed = Signal::new(String::from("<em>waiting</em>"));
    let html = dapp.html(live!("<b>{}</b>", typed));
    assert_eq!(shown(&html), "<b><em>waiting</em></b>");

    typed.set(String::from("<i>typed</i>"));
    assert_eq!(shown(&html), "<b><i>typed</i></b>");
}

#[cfg(feature = "sanitizehtml")]
#[wasm_bindgen_test]
fn test_sanitized_html_takes_out_what_its_level_does_not_allow() {
    let dapp = Dapp::new();
    let fixed = dapp.sanitized_html(
        "<p>A <a href='https://example.com'>link</a> and <em>emphasis</em></p>",
        Sanitize::Restricted,
    );
    assert!(!shown(&fixed).contains("<a"), "{}", shown(&fixed));
    assert!(
        shown(&fixed).contains("link and <em>emphasis</em>"),
        "{}",
        shown(&fixed)
    );

    // Each new value is sanitized too, not only the first.
    let typed = Signal::new(String::from("<b>start</b>"));
    let live = dapp.sanitized_html(&typed, Sanitize::RemoveAll);
    assert_eq!(shown(&live).trim(), "start");

    typed.set(String::from("<b>bold</b> text<script>alert(2)</script>"));
    assert_eq!(shown(&live).trim(), "bold text");
}

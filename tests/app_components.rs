//! What the page's methods add: the element of each kind of text, and the
//! order things are added in.
use dappr::prelude::*;
use wasm_bindgen_test::*;
use web_sys::{window, Document};

wasm_bindgen_test_configure!(run_in_browser);

fn body_html() -> String {
    let document: Document = window().unwrap().document().unwrap();
    document.body().unwrap().inner_html()
}

// ---- Text elements ---------------------------------------------------------
// One method per kind of text. Fixed or following a Signal, each makes the
// same element, so the two cannot drift apart.

#[wasm_bindgen_test]
fn test_text_methods_make_the_same_element_fixed_or_following() {
    let dapp = Dapp::new();
    let count = Signal::new(1);
    let kinds = [
        (
            dapp.title("count: 1"),
            dapp.title(live!("count: {}", count)),
            "<h1>count: 1</h1>",
        ),
        (
            dapp.subtitle("count: 1"),
            dapp.subtitle(live!("count: {}", count)),
            r#"<p class="dappr-subtitle">count: 1</p>"#,
        ),
        (
            dapp.header("count: 1"),
            dapp.header(live!("count: {}", count)),
            "<h2>count: 1</h2>",
        ),
        (
            dapp.subheader("count: 1"),
            dapp.subheader(live!("count: {}", count)),
            "<h3>count: 1</h3>",
        ),
        (
            dapp.text("count: 1"),
            dapp.text(live!("count: {}", count)),
            "<p>count: 1</p>",
        ),
        (
            dapp.caption("count: 1"),
            dapp.caption(live!("count: {}", count)),
            r#"<p class="dappr-caption">count: 1</p>"#,
        ),
    ];
    for (fixed, following, html) in &kinds {
        assert_eq!(fixed.get_element().outer_html(), *html);
        assert_eq!(following.get_element().outer_html(), *html);
    }

    count.set(2);
    for (fixed, following, html) in &kinds {
        assert_eq!(fixed.get_element().outer_html(), *html);
        assert_eq!(
            following.get_element().outer_html(),
            html.replace("count: 1", "count: 2")
        );
    }
}

// ---- append() plumbing: order + button/input still work alongside text --

#[wasm_bindgen_test]
fn test_elements_append_in_call_order() {
    let dapp = Dapp::new();
    dapp.title("First");
    dapp.text("Second");

    let html = body_html();
    let first_pos = html.find("First").expect("First should be present");
    let second_pos = html.find("Second").expect("Second should be present");
    assert!(
        first_pos < second_pos,
        "elements should appear in the order Dapp methods were called"
    );
}

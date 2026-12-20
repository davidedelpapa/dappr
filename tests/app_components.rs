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
        assert_eq!(fixed.element().outer_html(), *html);
        assert_eq!(following.element().outer_html(), *html);
    }

    count.set(2);
    for (fixed, following, html) in &kinds {
        assert_eq!(fixed.element().outer_html(), *html);
        assert_eq!(
            following.element().outer_html(),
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

// ---- Debug and ids ----------------------------------------------------------

/// Every component prints its type and its element with `{:?}`, so a struct
/// holding components or fields can derive `Debug`.
#[wasm_bindgen_test]
fn test_components_and_fields_print_with_debug() {
    let dapp = Dapp::new();
    let go = dapp.button("Go");
    go.set_id("debug-go");
    let shown = format!("{go:?}");
    assert!(
        shown.starts_with("Button { element: <button id=\"debug-go\""),
        "{shown}"
    );

    let age = dapp.number("Age", 30);
    let shown = format!("{age:?}");
    assert!(
        shown.starts_with("Field { value: Signal(30.0), element: <"),
        "{shown}"
    );

    // Its fields are read only through `Debug`, which dead-code checks ignore.
    #[allow(dead_code)]
    #[derive(Debug)]
    struct Form {
        name: Field<String>,
        picked: Signal<Option<usize>>,
    }
    let form = Form {
        name: dapp.text_input("Name").with_value("Ada"),
        picked: Signal::new(None),
    };
    let shown = format!("{form:?}");
    assert!(
        shown.contains("Signal(\"Ada\")") && shown.contains("Signal(None)"),
        "{shown}"
    );
}

/// `set_id` works on every component, a canvas included, whose `id()`
/// reads its canvas's id.
#[wasm_bindgen_test]
fn test_set_id_works_on_a_canvas_too() {
    let dapp = Dapp::new();
    let canvas = dapp.canvas(10, 10);
    canvas.set_id("debug-canvas");
    assert_eq!(canvas.element().id(), "debug-canvas");
    assert!(!canvas.id().is_empty());
}

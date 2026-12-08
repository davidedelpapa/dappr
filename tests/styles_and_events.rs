#![allow(dead_code)]
use dappr::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{window, Document, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

style!("testbadge", ".pill { border-radius: 999px; }");

fn document() -> Document {
    window().unwrap().document().unwrap()
}

fn style_elements_containing(needle: &str) -> usize {
    let head = document().head().unwrap();
    let mut count = 0;
    let mut child = head.first_element_child();
    while let Some(el) = child {
        if el.tag_name() == "STYLE" && el.text_content().unwrap_or_default().contains(needle) {
            count += 1;
        }
        child = el.next_element_sibling();
    }
    count
}

/// `Dapp::new()` adds the vendored baseline stylesheet (Pico) exactly once,
/// as the first thing in `<head>`, no matter how many Dapps are created.
#[wasm_bindgen_test]
fn test_base_style_is_injected_once_and_first() {
    let _a = Dapp::new();
    let _b = Dapp::new();

    let first = document().head().unwrap().first_element_child().unwrap();
    assert_eq!(first.id(), "dappr-base-style");
    assert!(first.text_content().unwrap().contains("--pico-"));
    assert_eq!(style_elements_containing("--pico-font-family"), 1);
}

/// The class constant `style!` generates and the selector in the CSS it
/// generates are the same scoped name, so the rule really applies.
#[wasm_bindgen_test]
fn test_style_macro_constant_matches_injected_css() {
    assert_eq!(testbadge::pill, "testbadge-pill");
    assert!(testbadge::CSS.contains(".testbadge-pill{"));

    let dapp = Dapp::new();
    dapp.style(testbadge::CSS);
    dapp.style(testbadge::CSS); // no-op the second time
    assert_eq!(style_elements_containing(".testbadge-pill{"), 1);

    let button = dapp.button("Scoped");
    button.add_class(testbadge::pill);
    let radius = window()
        .unwrap()
        .get_computed_style(button.get_element())
        .unwrap()
        .unwrap()
        .get_property_value("border-radius")
        .unwrap();
    assert_eq!(radius, "999px");
}

/// A heading right after a field gets Pico's room above a heading, so it
/// starts a group. One that opens a container, or comes right after
/// another heading, gets none.
#[wasm_bindgen_test]
fn test_a_heading_after_a_field_gets_room_above_it() {
    let dapp = Dapp::new();
    let group = dapp.container();
    let opening = group.header("Filters");
    let right_after = group.subheader("Region");
    group.checkbox("Hide returned orders", false);
    let after_field = group.subheader("Order");

    let px = |el: &web_sys::Element, property: &str| -> f64 {
        let value = window()
            .unwrap()
            .get_computed_style(el)
            .unwrap()
            .unwrap()
            .get_property_value(property)
            .unwrap();
        value.trim_end_matches("px").parse().unwrap()
    };
    // Pico's root font size grows with the window, so compare in rem.
    let rem = px(&document().document_element().unwrap(), "font-size");
    let top = |heading: &HtmlElement| px(heading, "margin-top");

    assert_eq!(top(opening.get_element()), 0.0);
    assert_eq!(top(right_after.get_element()), 0.0);
    // An <h3>'s --pico-typography-spacing-top.
    assert!((top(after_field.get_element()) - 2.25 * rem).abs() < 0.5);
}

/// A button keeps working after its internal listener is `.detach()`ed:
/// every click runs the `pressed` callback and counts.
#[wasm_bindgen_test]
fn test_button_click_runs_callback_every_time() {
    let dapp = Dapp::new();
    let button = dapp.button("Click me");
    let runs = Signal::new(0usize);
    let runs_in_callback = runs.clone();
    button.pressed(move || runs_in_callback.set(runs_in_callback.get() + 1));

    button.get_element().click();
    button.get_element().click();

    assert_eq!(runs.get(), 2);
    assert_eq!(button.clicks().get(), 2);
}

#[wasm_bindgen_test]
fn test_button_clicks_count_from_zero_and_text_follows() {
    let dapp = Dapp::new();
    let button = dapp.button("Add one");
    let line = dapp.text(live!("Pressed {} times", button.clicks()));
    let shown = || line.get_element().text_content().unwrap();

    assert_eq!(button.clicks().get(), 0);
    assert_eq!(shown(), "Pressed 0 times");
    for _ in 0..3 {
        button.get_element().click();
    }
    assert_eq!(button.clicks().get(), 3);
    assert_eq!(shown(), "Pressed 3 times");
}

#[wasm_bindgen_test]
fn test_button_callbacks_see_the_new_count_in_order() {
    let dapp = Dapp::new();
    let button = dapp.button("Send");
    let seen = Rc::new(RefCell::new(Vec::new()));
    for name in ["first", "second"] {
        let (clicks, seen) = (button.clicks(), seen.clone());
        button.pressed(move || seen.borrow_mut().push((name, clicks.get())));
    }

    button.get_element().click();
    button.get_element().click();
    assert_eq!(
        *seen.borrow(),
        vec![("first", 1), ("second", 1), ("first", 2), ("second", 2)]
    );
}

#[wasm_bindgen_test]
fn test_a_disabled_button_does_not_count() {
    let dapp = Dapp::new();
    let off = Signal::new(true);
    let button = dapp.button("Send").disabled(&off);
    let runs = Signal::new(0);
    let runs_in_callback = runs.clone();
    button.pressed(move || runs_in_callback.set(runs_in_callback.get() + 1));

    button.get_element().click();
    assert_eq!(button.clicks().get(), 0);
    assert_eq!(runs.get(), 0);

    off.set(false);
    button.get_element().click();
    assert_eq!(button.clicks().get(), 1);
    assert_eq!(runs.get(), 1);
}

#[wasm_bindgen_test]
fn test_button_clicks_can_start_again_and_clones_share_them() {
    let dapp = Dapp::new();
    let button = dapp.button("Add one");
    let other = button.clone();
    let started = button.clicks().map(|count| *count > 0);

    other.get_element().click();
    other.get_element().click();
    assert_eq!(button.clicks().get(), 2);
    assert!(started.get());

    // Setting the Signal starts the count again, for every handle.
    other.clicks().set(0);
    assert_eq!(button.clicks().get(), 0);
    assert!(!started.get());
    button.get_element().click();
    assert_eq!(other.clicks().get(), 1);
}

/// Dropping the `Subscription` from `add_event_listener` removes the
/// listener; `.detach()` keeps it.
#[wasm_bindgen_test]
fn test_event_listener_subscription_drop_and_detach() {
    let dapp = Dapp::new();
    let dropped = dapp.button("dropped");
    let kept = dapp.button("kept");
    let (dropped_hits, kept_hits) = (Signal::new(0), Signal::new(0));

    let hits = dropped_hits.clone();
    let sub = dropped.add_event_listener("click", move |_| hits.set(hits.get() + 1));
    let hits = kept_hits.clone();
    kept.add_event_listener("click", move |_| hits.set(hits.get() + 1))
        .detach();

    dropped.get_element().click();
    drop(sub);
    dropped.get_element().click();
    kept.get_element().click();
    kept.get_element().click();

    assert_eq!(dropped_hits.get(), 1);
    assert_eq!(kept_hits.get(), 2);
}

/// A `pressed` callback may add components (which borrows the global Dapp
/// again) and subscribe further callbacks to the same button.
#[wasm_bindgen_test]
fn test_pressed_callback_can_use_dapp_and_resubscribe() {
    dapp!(dapp, {
        let button = dapp.button("Outer");
        let inner_hits = Signal::new(0);

        let (button_in, hits) = (button.clone(), inner_hits.clone());
        button.pressed(move || {
            text!("added from a callback");
            let hits = hits.clone();
            button_in.pressed(move || hits.set(hits.get() + 1));
        });

        let el: HtmlElement = button.get_element().clone().unchecked_into();
        el.click(); // subscribes inner #1
        el.click(); // runs inner #1, subscribes inner #2
        assert_eq!(inner_hits.get(), 1);
    });
    let body = document().body().unwrap().inner_html();
    assert!(body.contains("added from a callback"));
}

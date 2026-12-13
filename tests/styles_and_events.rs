#![allow(dead_code)]
use dappr::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{
    window, Document, EventInit, HtmlElement, HtmlInputElement, KeyboardEvent, KeyboardEventInit,
    MouseEvent, MouseEventInit,
};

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

/// Everything a listener's `Event` says, in one tuple, to compare at once.
type Reading = (
    Option<String>,
    Option<String>,
    [bool; 4],
    Option<(f64, f64)>,
    Option<MouseButton>,
    Option<String>,
);

fn read(event: &dappr::prelude::Event) -> Reading {
    (
        event.key(),
        event.code(),
        [event.ctrl(), event.shift(), event.alt(), event.meta()],
        event.x().zip(event.y()),
        event.button(),
        event.value(),
    )
}

/// Each `Event` a listener on `component` hears, as `read` gives it.
fn readings(component: &impl Component, event_type: &str) -> Rc<RefCell<Vec<Reading>>> {
    let seen = Rc::new(RefCell::new(Vec::new()));
    component
        .add_event_listener(
            event_type,
            clone!(seen => move |event| {
                seen.borrow_mut().push(read(&event));
            }),
        )
        .detach();
    seen
}

/// A keyboard event gives its key, its place on the keyboard and the keys
/// held; nothing about a pointer, a button or a field.
#[wasm_bindgen_test]
fn test_event_reads_a_key() {
    let dapp = Dapp::new();
    let card = dapp.card();
    let seen = readings(&card, "keydown");

    let init = KeyboardEventInit::new();
    init.set_key("A");
    init.set_code("KeyA");
    init.set_shift_key(true);
    init.set_meta_key(true);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    card.get_element().dispatch_event(&event).unwrap();

    let expected: Reading = (
        Some("A".into()),
        Some("KeyA".into()),
        [false, true, false, true],
        None,
        None,
        None,
    );
    assert_eq!(*seen.borrow(), [expected]);
}

/// A mouse event gives where the pointer was, measured from the component
/// listening, the button and the keys held; no key.
#[wasm_bindgen_test]
fn test_event_reads_the_pointer_and_the_button() {
    let dapp = Dapp::new();
    let card = dapp.card_titled("Click me");
    let seen = readings(&card, "mousedown");

    let bounds = card.get_element().get_bounding_client_rect();
    let init = MouseEventInit::new();
    init.set_client_x((bounds.left() + 30.0).round() as i32);
    init.set_client_y((bounds.top() + 12.0).round() as i32);
    init.set_button(2);
    init.set_ctrl_key(true);
    init.set_alt_key(true);
    let event = MouseEvent::new_with_mouse_event_init_dict("mousedown", &init).unwrap();
    card.get_element().dispatch_event(&event).unwrap();

    let seen = seen.borrow();
    assert_eq!(seen.len(), 1);
    let (key, code, held, spot, button, value) = seen[0].clone();
    assert_eq!((key, code, value), (None, None, None));
    assert_eq!(held, [true, false, true, false]);
    assert_eq!(button, Some(MouseButton::Secondary));
    let (x, y) = spot.expect("a mouse event has a position");
    assert!(
        (x - 30.0).abs() <= 1.0 && (y - 12.0).abs() <= 1.0,
        "at {x}, {y}"
    );
}

/// An `input` event gives what the field holds, also to a listener on a
/// container around it. An event that did not come from a field gives
/// none.
#[wasm_bindgen_test]
fn test_event_reads_the_value_of_the_field_it_came_from() {
    let dapp = Dapp::new();
    let card = dapp.card();
    let name = card.text_input("Name");
    let seen = readings(&card, "input");

    let input: HtmlInputElement = name.control().clone().unchecked_into();
    input.set_value("Ada");
    let bubbling = EventInit::new();
    bubbling.set_bubbles(true);
    let event = web_sys::Event::new_with_event_init_dict("input", &bubbling).unwrap();
    input.dispatch_event(&event).unwrap();
    // The card itself is not a field.
    let event = web_sys::Event::new("input").unwrap();
    card.get_element().dispatch_event(&event).unwrap();

    let values: Vec<_> = seen
        .borrow()
        .iter()
        .map(|reading| reading.5.clone())
        .collect();
    assert_eq!(values, [Some("Ada".to_string()), None]);
}

/// `prevent_default` cancels what the browser would do; `stop_propagation`
/// keeps the event from the elements around; `raw` is the browser's event.
#[wasm_bindgen_test]
fn test_event_can_be_stopped_and_cancelled() {
    let dapp = Dapp::new();
    let card = dapp.card();
    let button = card.button("Inside");
    let heard_by_card = Signal::new(0);
    card.add_event_listener(
        "click",
        clone!(heard_by_card => move |_| {
            heard_by_card.update(|n| *n += 1);
        }),
    )
    .detach();
    button
        .add_event_listener("click", |event| {
            assert_eq!(event.raw().type_(), "click");
            event.prevent_default();
            event.stop_propagation();
        })
        .detach();

    let init = MouseEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = MouseEvent::new_with_mouse_event_init_dict("click", &init).unwrap();
    let not_cancelled = button.get_element().dispatch_event(&event).unwrap();

    assert!(!not_cancelled, "prevent_default cancels the event");
    assert!(event.default_prevented());
    assert_eq!(heard_by_card.get(), 0, "the card does not hear it");
    // The button still counts its own clicks.
    assert_eq!(button.clicks().get(), 1);
}

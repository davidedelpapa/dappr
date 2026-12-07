//! `visible` on every component, `disabled` on fields and buttons.
#![allow(dead_code)]
use dappr::framework::dom::bound_count;
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

fn window_width() -> f64 {
    web_sys::window()
        .unwrap()
        .inner_width()
        .unwrap()
        .as_f64()
        .unwrap()
}

fn is_hidden(component: &impl Component) -> bool {
    component.get_element().has_attribute("hidden")
}

/// Takes no room on the page.
fn takes_no_room(el: &Element) -> bool {
    let bounds = el.get_bounding_client_rect();
    bounds.width() == 0.0 && bounds.height() == 0.0
}

fn sales() -> DTable {
    // Built row by row, so the tests also run without the `csv` feature.
    let mut table = DTable::with_columns(&["month", "units"]);
    table.push_row(("Jan", 120));
    table.push_row(("Feb", 150));
    table.push_row(("Mar", 90));
    table
}

#[wasm_bindgen_test]
fn test_visible_starts_from_the_current_value_and_follows_it() {
    let dapp = Dapp::new();
    let show = Signal::new(false);
    let box_ = dapp.container().visible(&show);
    box_.p_static("Inside");
    assert!(is_hidden(&box_), "starts hidden, with no flash");
    assert!(takes_no_room(box_.get_element()));

    show.set(true);
    assert!(!is_hidden(&box_));
    assert!(!takes_no_room(box_.get_element()));

    show.set(false);
    assert!(is_hidden(&box_));
}

#[wasm_bindgen_test]
fn test_visible_takes_a_plain_bool() {
    let dapp = Dapp::new();
    let gone = dapp.container().visible(false);
    let shown = dapp.container().visible(true);
    assert!(is_hidden(&gone));
    assert!(!is_hidden(&shown));
}

/// A field, a button, a text and a table all take it, and a hidden field
/// keeps what was typed into it.
#[wasm_bindgen_test]
fn test_visible_works_on_any_component_and_keeps_state() {
    let dapp = Dapp::new();
    let show = Signal::new(true);
    let name = dapp.text_input("Name").visible(&show);
    let button = dapp.button("Go").visible(&show);
    let greeting = dapp.p("Hello, {}!", name.value(), None).visible(&show);
    let table = dapp.table(sales()).visible(&show);

    let control: HtmlInputElement = name.control().clone().unchecked_into();
    control.set_value("Ada");
    control
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();

    show.set(false);
    for el in [
        name.get_element(),
        button.get_element(),
        greeting.get_element(),
        table.get_element(),
    ] {
        assert!(el.has_attribute("hidden"));
        assert!(takes_no_room(el));
    }
    // Hidden components keep following their Signals.
    name.set("Grace".to_string());
    assert_eq!(
        greeting.get_element().text_content().unwrap(),
        "Hello, Grace!"
    );

    show.set(true);
    assert_eq!(control.value(), "Grace");
    assert!(!takes_no_room(greeting.get_element()));
}

#[wasm_bindgen_test]
fn test_calling_visible_again_replaces_the_condition() {
    let dapp = Dapp::new();
    let first = Signal::new(true);
    let second = Signal::new(false);
    let box_ = dapp.container().visible(&first).visible(&second);
    assert!(is_hidden(&box_));
    assert_eq!(first.subscriber_count(), 0, "the first link has ended");
    assert_eq!(second.subscriber_count(), 1);

    first.set(false);
    first.set(true); // no longer followed
    assert!(is_hidden(&box_));
    second.set(true);
    assert!(!is_hidden(&box_));

    // A plain value replaces a Signal too.
    let box_ = box_.visible(false);
    assert_eq!(second.subscriber_count(), 0);
    assert!(is_hidden(&box_));
}

#[wasm_bindgen_test]
fn test_visible_ends_on_unmount_and_clear() {
    let dapp = Dapp::new();
    let show = Signal::new(true);
    let before = bound_count();

    let box_ = dapp.container().visible(&show);
    assert_eq!(bound_count(), before + 1);
    assert_eq!(show.subscriber_count(), 1);
    box_.unmount();
    assert_eq!(bound_count(), before);
    assert_eq!(show.subscriber_count(), 0);

    let holder = dapp.container();
    let _inner = holder.button("Inside").visible(&show);
    let _field = holder.number("Amount", 1.0).disabled(show.map(|on| !on));
    // One for `visible`; the derived Signal for `disabled` holds the other.
    assert_eq!(show.subscriber_count(), 2);
    holder.clear();
    assert_eq!(show.subscriber_count(), 0);
}

#[wasm_bindgen_test]
fn test_disabled_takes_a_bool_or_a_signal() {
    let dapp = Dapp::new();
    let fixed = dapp.number("Fixed", 1.0).disabled(true);
    assert!(fixed.control().has_attribute("disabled"));
    fixed.set_disabled(false);
    assert!(!fixed.control().has_attribute("disabled"));

    let agree = Signal::new(false);
    let send = dapp.button("Send").disabled(agree.map(|ok| !ok));
    let field = dapp.text_input("Note").disabled(agree.map(|ok| !ok));
    assert!(send.get_element().has_attribute("disabled"));
    assert!(field.control().has_attribute("disabled"));
    agree.set(true);
    assert!(!send.get_element().has_attribute("disabled"));
    assert!(!field.control().has_attribute("disabled"));

    // The last call wins: a plain value stops following the Signal.
    send.set_disabled(true);
    agree.set(false);
    agree.set(true);
    assert!(send.get_element().has_attribute("disabled"));
}

/// On a radio group the whole group is disabled.
#[wasm_bindgen_test]
fn test_disabled_radio_group_disables_every_option() {
    let dapp = Dapp::new();
    let size = dapp.radio("Size", &["Small", "Large"]).disabled(true);
    let radios = size
        .get_element()
        .query_selector_all("input[type=radio]")
        .unwrap();
    assert_eq!(radios.length(), 2);
    for i in 0..radios.length() {
        let radio: HtmlInputElement = radios.item(i).unwrap().unchecked_into();
        assert!(radio.matches(":disabled").unwrap());
    }
}

#[wasm_bindgen_test]
fn test_a_disabled_button_cannot_be_pressed() {
    let dapp = Dapp::new();
    let presses = Signal::new(0);
    let button = dapp.button("Count").disabled(true);
    let counter = presses.clone();
    button.pressed(move || counter.set(counter.get() + 1));
    let el: HtmlElement = button.get_element().clone();
    el.click();
    assert_eq!(presses.get(), 0);
    button.set_disabled(false);
    el.click();
    assert_eq!(presses.get(), 1);
}

/// The test page is wider than the 768px breakpoint, so the columns sit
/// side by side.
#[wasm_bindgen_test]
fn test_a_hidden_column_gives_its_space_to_the_others() {
    let dapp = Dapp::new();
    let [left, middle, right] = dapp.columns_weighted([2, 1, 1]);
    for column in [&left, &middle, &right] {
        column.p_static("x");
    }
    let row = left.get_element().parent_element().unwrap();
    let full = row.get_bounding_client_rect().width();
    let width = |c: &Container| c.get_element().get_bounding_client_rect().width();

    // 2:1:1 to begin with.
    assert!((width(&left) / width(&middle) - 2.0).abs() < 0.05);
    let middle = middle.visible(false);
    // The two left share the row, still 2:1, with no gap where the middle was.
    assert!((width(&left) / width(&right) - 2.0).abs() < 0.05);
    let gap = full - width(&left) - width(&right);
    assert!(
        gap < full * 0.1,
        "only one gap should remain, found {gap} of {full}"
    );
    let _middle = middle.visible(true);
    assert!((width(&left) / width(&right) - 2.0).abs() < 0.05);
}

#[wasm_bindgen_test]
fn test_a_hidden_sidebar_gives_its_width_to_the_page() {
    let dapp = Dapp::new();
    let sidebar = dapp.sidebar();
    sidebar.p_static("Filters");
    let app = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("dapp")
        .unwrap();
    let page = app.parent_element().unwrap();
    let with_sidebar = app.get_bounding_client_rect().width();

    let sidebar = sidebar.visible(false);
    let without = app.get_bounding_client_rect().width();
    assert!(takes_no_room(sidebar.get_element()));
    if window_width() >= 992.0 {
        // Side by side: the page now takes the whole width.
        assert!(
            without > with_sidebar,
            "{without} should be wider than {with_sidebar}"
        );
        let template = web_sys::window()
            .unwrap()
            .get_computed_style(&page)
            .unwrap()
            .unwrap()
            .get_property_value("grid-template-columns")
            .unwrap();
        assert_eq!(template.split_whitespace().count(), 1, "{template}");
    }
    // Shown again for the other tests.
    let _sidebar = sidebar.visible(true);
    assert_eq!(app.get_bounding_client_rect().width(), with_sidebar);
}

/// A chart drawn while hidden has no width; shown, it redraws at the
/// width of its place.
#[wasm_bindgen_test]
async fn test_a_chart_shown_again_is_drawn_at_its_width() {
    let dapp = Dapp::new();
    let show = Signal::new(false);
    let holder = dapp.container().visible(&show);
    let chart = holder.line_chart(sales(), "month", &["units"]);
    sleep(60).await;

    show.set(true);
    sleep(60).await;
    let svg = chart.get_element().query_selector("svg").unwrap().unwrap();
    let drawn: f64 = svg.get_attribute("width").unwrap().parse().unwrap();
    assert!(drawn > 100.0, "drawn at {drawn}");
    assert_eq!(drawn, f64::from(chart.get_element().client_width()));
}

//! What is tied to a component ends when the component leaves the page.
#![allow(dead_code)]
use dappr::framework::dom::bound_count;
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Event, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

/// Lets the browser deliver its "the page changed" notifications.
async fn settle() {
    wait(20).await;
}

async fn wait(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

fn people() -> DTable {
    // Built row by row, so the tests also run without the `csv` feature.
    let mut table = DTable::with_columns(&["name", "age"]);
    table.push_row(("Ada", 36));
    table.push_row(("Alan", 41));
    table
}

#[wasm_bindgen_test]
fn test_unmount_ends_the_link_to_a_signal() {
    let dapp = Dapp::new();
    let name = Signal::new("Ada".to_string());
    let text = dapp.text(live!("Hello, {}!", name));
    assert_eq!(name.subscriber_count(), 1);
    name.set("Alan".to_string());
    assert_eq!(text.element().text_content().unwrap(), "Hello, Alan!");

    text.unmount();
    assert_eq!(name.subscriber_count(), 0);
    // The removed element is left alone from now on.
    name.set("Grace".to_string());
    assert_eq!(text.element().text_content().unwrap(), "Hello, Alan!");
}

/// A component built but never put on the page keeps its bindings, since
/// it may still be added; `unmount` ends them.
#[wasm_bindgen_test]
async fn test_unmount_frees_a_component_that_was_never_shown() {
    let before = bound_count();
    let name = Signal::new("Ada".to_string());
    // Built, but not added to the page.
    let never_shown = RawHtml::new(live!("<b>{}</b>", name));
    assert_eq!(bound_count(), before + 1);
    assert_eq!(name.subscriber_count(), 1);

    // The page changing around it does not end its bindings...
    let dapp = Dapp::new();
    dapp.text("Something else on the page");
    settle().await;
    assert_eq!(name.subscriber_count(), 1);

    // ...unmount does.
    never_shown.unmount();
    assert_eq!(bound_count(), before);
    assert_eq!(name.subscriber_count(), 0);
}

/// In debug builds, a component kept off the page is reported, once; one
/// on the page is not.
#[cfg(debug_assertions)]
#[wasm_bindgen_test]
fn test_debug_builds_report_components_never_shown() {
    use dappr::framework::dom::warn_unseen;
    // Whatever earlier tests left behind is reported now, not below.
    warn_unseen(0.0);

    let dapp = Dapp::new();
    let name = Signal::new("Ada".to_string());
    let shown = dapp.text(live!("Hello, {}!", name));
    let never_shown = RawHtml::new(live!("<b>{}</b>", name));
    // Too recent to report: it may still be added.
    assert_eq!(warn_unseen(60_000.0), (0, true));
    // Old enough: reported, and only once.
    assert_eq!(warn_unseen(0.0), (1, false));
    assert_eq!(warn_unseen(0.0), (0, false));

    never_shown.unmount();
    shown.unmount();
}

/// A signal derived only for a component goes with it.
#[wasm_bindgen_test]
fn test_unmount_frees_signals_derived_for_the_component() {
    let dapp = Dapp::new();
    let price = Signal::new(2.0);
    let quantity = Signal::new(3.0);
    // No handle to the derived signals is kept anywhere but the component.
    let total = dapp.text(live!("Total: {}", price.zip(&quantity).map(|(p, q)| p * q)));
    assert_eq!(
        (price.subscriber_count(), quantity.subscriber_count()),
        (1, 1)
    );
    quantity.set(5.0);
    assert_eq!(total.element().text_content().unwrap(), "Total: 10");

    total.unmount();
    assert_eq!(
        (price.subscriber_count(), quantity.subscriber_count()),
        (0, 0)
    );
}

/// Every kind of component that follows a signal lets go of it.
#[wasm_bindgen_test]
fn test_clear_releases_everything_in_a_container() {
    let dapp = Dapp::new();
    let data = Signal::new(people());
    let text = Signal::new("# Title".to_string());
    let number = Signal::new(1.0);
    let state: Signal<Loadable<DTable>> = Signal::new(Loadable::Loading);
    let before = bound_count();

    let container = dapp.container();
    // With a search box and rows to pick, which add listeners of their own.
    let searchable = container.table(&data).search();
    let _ = searchable.selected();
    container.line_chart(&data, "name", "age");
    container.histogram(&data, "age");
    #[cfg(feature = "markdown")]
    container.markdown(&text);
    #[cfg(feature = "latex")]
    container.latex(text.map(|_| "x^2".to_string()));
    container.svg(text.map(|_| "<svg></svg>".to_string()));
    container
        .metric("Count", number.clone())
        .delta(&number, "%");
    container.load_status(&state);
    container.text(number.clone());
    container
        .canvas(10, 10)
        .draw_on(&number, |canvas, _| canvas.clear());
    // Nested, to check that clearing reaches all the way down.
    let [left, _right] = container.columns();
    left.card().table(&data);
    // Tabs, with their own listeners and one of them followed.
    let [_first, second] = container.tabs(["First", "Second"]);
    second.table(&data);
    let _ = second.shown();

    assert!(
        data.subscriber_count() >= 5,
        "table, two charts, nested table, table in a tab"
    );
    // The svg always follows `text`; markdown and latex when their features are on.
    let text_users =
        1 + usize::from(cfg!(feature = "markdown")) + usize::from(cfg!(feature = "latex"));
    assert!(text.subscriber_count() >= text_users);
    assert!(number.subscriber_count() >= 4);
    assert_eq!(state.subscriber_count(), 1);
    assert!(bound_count() > before);

    container.clear();
    assert_eq!(container.element().child_element_count(), 0);
    assert_eq!(data.subscriber_count(), 0);
    assert_eq!(text.subscriber_count(), 0);
    assert_eq!(number.subscriber_count(), 0);
    assert_eq!(state.subscriber_count(), 0);
    assert_eq!(bound_count(), before);

    // The container itself is still usable.
    container.table(&data);
    assert_eq!(data.subscriber_count(), 1);
    container.unmount();
    assert_eq!(data.subscriber_count(), 0);
}

/// The scenario that used to leak: a callback rebuilding part of the page
/// from long-lived signals, again and again.
#[wasm_bindgen_test]
fn test_rebuilding_a_region_does_not_accumulate() {
    let dapp = Dapp::new();
    let data = Signal::new(people());
    let threshold = Signal::new(0.0);
    let region = dapp.container();
    let before = bound_count();

    let (after_first, mut after_last) = (std::cell::Cell::new(None), (0, 0, 0));
    for round in 0..40 {
        region.clear();
        let shown = computed!(data, threshold => {
            data.filter(|row| row.number("age") >= Some(threshold))
        });
        region.metric("Rows", shown.map(|t| t.n_rows().to_string()));
        region.table(&shown);
        region.bar_chart(&shown, "name", "age");
        let slider = region.slider("Minimum age", 0.0, 100.0, 0.0);
        region.text(live!("At least {}", slider.value()));

        threshold.set(f64::from(round));
        after_last = (
            data.subscriber_count(),
            threshold.subscriber_count(),
            bound_count() - before,
        );
        if after_first.get().is_none() {
            after_first.set(Some(after_last));
        }
    }
    // Round 40 holds exactly what round 1 did.
    assert_eq!(Some(after_last), after_first.get());
    assert_eq!(after_last.0, 1, "one computed signal listens to the data");

    region.clear();
    assert_eq!(
        (data.subscriber_count(), threshold.subscriber_count()),
        (0, 0)
    );
    assert_eq!(bound_count(), before);
}

/// Bindings follow the page even when other code removes the element.
#[wasm_bindgen_test]
async fn test_removal_by_plain_dom_code_is_noticed() {
    let dapp = Dapp::new();
    let value = Signal::new(1);
    let card = dapp.card();
    card.text(value.clone());
    card.subheader(value.map(|v| v * 2));
    settle().await;
    assert_eq!(value.subscriber_count(), 2);

    // Not `unmount`: the element is simply taken out of the document.
    card.element().remove();
    settle().await;
    assert_eq!(value.subscriber_count(), 0);
}

#[wasm_bindgen_test]
async fn test_moving_an_element_keeps_its_bindings() {
    let dapp = Dapp::new();
    let value = Signal::new(1);
    let [left, right] = dapp.columns();
    let text = left.text(value.clone());
    settle().await;

    // Taken out and put back elsewhere in the same turn: a move.
    right.element().append_child(text.element()).unwrap();
    settle().await;
    assert_eq!(value.subscriber_count(), 1);
    value.set(7);
    assert_eq!(text.element().text_content().unwrap(), "7");
    assert!(right.element().contains(Some(text.element())));
}

/// A component built before it is added to the page is not mistaken for a
/// removed one.
#[wasm_bindgen_test]
async fn test_a_component_not_yet_on_the_page_keeps_its_bindings() {
    let dapp = Dapp::new();
    let data = Signal::new(people());
    let table = Table::new(&data); // built, not added
    dapp.text("something else changes the page");
    settle().await;
    assert_eq!(data.subscriber_count(), 1);

    dapp.container()
        .element()
        .append_child(table.element())
        .unwrap();
    settle().await;
    data.set(people().head(1));
    assert_eq!(
        table
            .element()
            .query_selector_all("tbody tr")
            .unwrap()
            .length(),
        1
    );
    table.unmount();
    assert_eq!(data.subscriber_count(), 0);
}

#[wasm_bindgen_test]
fn test_unmounted_inputs_and_buttons_stop_listening() {
    let dapp = Dapp::new();

    let name = dapp.text_input("Name");
    let value = name.value();
    let input: HtmlInputElement = name.control().clone().unchecked_into();
    let type_text = |text: &str| {
        input.set_value(text);
        input.dispatch_event(&Event::new("input").unwrap()).unwrap();
    };
    type_text("Ada");
    assert_eq!(value.get(), "Ada");
    name.unmount();
    assert_eq!(value.subscriber_count(), 0);
    type_text("ignored");
    assert_eq!(value.get(), "Ada");

    let clicks = Signal::new(0);
    let button = dapp.button("Click");
    let clicks_in = clicks.clone();
    button.pressed(move || clicks_in.set(clicks_in.get() + 1));
    button.element().click();
    assert_eq!(clicks.get(), 1);
    button.unmount();
    button.element().click();
    assert_eq!(clicks.get(), 1);

    // A radio group: one listener per option, all released together.
    let size = dapp.radio("Size", &["S", "M"]);
    let size_value = size.value();
    let before = bound_count();
    size.unmount();
    assert_eq!(size_value.subscriber_count(), 0);
    assert_eq!(before - bound_count(), 3, "the group and its two options");

    // Suggestions and a multi-select let go of the options they follow.
    let names: Signal<Vec<String>> = Signal::new(vec!["serde".to_string()]);
    let name = dapp.text_input("Crate").suggest(&names);
    let picked = dapp.multiselect("Compare", &names);
    assert_eq!(names.subscriber_count(), 2);
    name.unmount();
    picked.unmount();
    assert_eq!(names.subscriber_count(), 0);
    assert_eq!(picked.value().subscriber_count(), 0);
}

/// Data being fetched stops when nobody is waiting for it any more.
#[cfg(feature = "csv")]
#[wasm_bindgen_test]
async fn test_fetch_stops_following_the_url_when_unused() {
    let dapp = Dapp::new();
    let url = Signal::new(String::new());
    let data = fetch_table(&url);
    assert_eq!(url.subscriber_count(), 1);
    let view = dapp.table(&data);
    drop(data); // the table is now the only thing using the fetch
    assert_eq!(url.subscriber_count(), 1);

    url.set("data:text/csv,n%0A1%0A2".to_string());
    for _ in 0..100 {
        if view.element().query_selector("tbody tr").unwrap().is_some() {
            break;
        }
        settle().await;
    }
    assert_eq!(
        view.element()
            .query_selector_all("tbody tr")
            .unwrap()
            .length(),
        2
    );

    // Off the page, the table no longer listens -- but `view` is still a
    // handle to its data, so the fetch behind it is kept until that goes too.
    view.unmount();
    assert_eq!(url.subscriber_count(), 1);
    drop(view);
    assert_eq!(url.subscriber_count(), 0);
}

/// A subscription you hold yourself is yours: unmounting does not end it.
#[wasm_bindgen_test]
fn test_subscriptions_you_hold_are_left_alone() {
    let dapp = Dapp::new();
    let value = Signal::new(0);
    let seen = Signal::new(0);
    let seen_in = seen.clone();
    let mine = value.subscribe(move |v| seen_in.set(*v));
    let text = dapp.text(value.clone());
    assert_eq!(value.subscriber_count(), 2);

    text.unmount();
    assert_eq!(value.subscriber_count(), 1);
    value.set(9);
    assert_eq!(seen.get(), 9);
    drop(mine);
    assert_eq!(value.subscriber_count(), 0);
}

/// A component may remove itself from inside its own click handler.
#[wasm_bindgen_test]
fn test_a_component_can_unmount_itself_while_handling_its_own_click() {
    let dapp = Dapp::new();
    let count = Signal::new(3);
    let after = Signal::new(false);
    let before = bound_count();

    let chip = dapp.container();
    chip.set_id("self-removing");
    let button = chip.button("dismiss");
    button.bind_text(count.map(|c| format!("{c} left")));
    assert_eq!(count.subscriber_count(), 1);

    let (count_in, after_in) = (count.clone(), after.clone());
    button.pressed(move || {
        chip.unmount();
        // Still running, with everything it captured intact.
        count_in.set(count_in.get() - 1);
        after_in.set(true);
    });
    let element = button.element().clone();
    drop(button);

    element.click();
    assert!(after.get());
    assert_eq!(count.get(), 2);
    assert_eq!(count.subscriber_count(), 0);
    assert_eq!(bound_count(), before);
    assert!(
        web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .get_element_by_id("self-removing")
            .is_none()
    );
    // The listener went with it.
    element.click();
    assert_eq!(count.get(), 2);
}

/// A clone of a component is another handle to the same component, not a
/// copy: what is done through one shows through the other.
#[wasm_bindgen_test]
fn test_a_clone_is_another_handle_to_the_same_component() {
    let dapp = Dapp::new();

    // A container: what the clone adds lands in the same place.
    let log = dapp.container();
    let log_for_later = log.clone();
    log_for_later.text("From the clone");
    assert!(log.element().is_same_node(Some(log_for_later.element())));
    assert_eq!(log.element().text_content().unwrap(), "From the clone");

    // A field: one value, one box on the page.
    let name = dapp.text_input("Name");
    name.clone().set("Ada".to_string());
    assert_eq!(name.value().get(), "Ada");
    let input: HtmlInputElement = name
        .element()
        .query_selector("input")
        .unwrap()
        .unwrap()
        .unchecked_into();
    assert_eq!(input.value(), "Ada");

    // A button: a callback added through a clone runs on its clicks.
    let button = dapp.button("Go");
    let clicks = Signal::new(0);
    let counter = clicks.clone();
    button
        .clone()
        .pressed(move || counter.set(counter.get() + 1));
    button.element().click();
    assert_eq!(clicks.get(), 1);
}

/// Dropping a handle leaves the component on the page, still following its
/// Signal. Unmounting through any handle removes it and ends its links.
#[wasm_bindgen_test]
fn test_dropping_a_clone_keeps_the_component_and_unmount_through_any_ends_it() {
    let dapp = Dapp::new();
    let name = Signal::new("Ada".to_string());
    let text = dapp.text(live!("Hello, {}!", name));
    let element = text.element().clone();

    drop(text.clone());
    name.set("Alan".to_string());
    assert!(element.is_connected());
    assert_eq!(element.text_content().unwrap(), "Hello, Alan!");
    assert_eq!(name.subscriber_count(), 1);

    let other = text.clone();
    drop(text);
    other.unmount();
    assert!(!element.is_connected());
    assert_eq!(name.subscriber_count(), 0);
}

/// `set_after_delay` sets the value once the delay is over. It keeps the
/// Signal until then, even with no other handle left, and lets it go after.
#[wasm_bindgen_test]
async fn test_set_after_delay_sets_the_value_later() {
    let message = Signal::new("Saving…".to_string());
    message.set_after_delay("Saved.".to_string(), 5);
    assert_eq!(message.get(), "Saving…");
    settle().await;
    assert_eq!(message.get(), "Saved.");

    let counter = Signal::new(0);
    let weak = counter.downgrade();
    counter.set_after_delay(1, 5);
    drop(counter);
    assert!(weak.upgrade().is_some(), "kept until the delay is over");
    settle().await;
    assert!(weak.upgrade().is_none(), "let go once it has been set");
}

/// `debounced` passes on the last value once nothing has come for a while.
#[wasm_bindgen_test]
async fn test_debounced_waits_for_a_pause() {
    let typed = Signal::new("s".to_string());
    let settled = typed.debounced(40);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&seen);
    let _reading = settled.subscribe(move |value: &String| log.borrow_mut().push(value.clone()));
    // The value it starts with is there at once.
    assert_eq!(settled.get(), "s");

    for text in ["se", "ser", "serd", "serde"] {
        typed.set(text.to_string());
        wait(10).await;
    }
    assert_eq!(settled.get(), "s", "still typing");
    assert!(seen.borrow().is_empty());
    wait(80).await;
    assert_eq!(*seen.borrow(), ["serde"], "once, with the last value");

    // The next change waits again.
    typed.set("tokio".to_string());
    assert_eq!(settled.get(), "serde");
    wait(80).await;
    assert_eq!(settled.get(), "tokio");
}

/// Dropping the debounced Signal ends the wait and the link to its source,
/// and a callback may set the source again.
#[wasm_bindgen_test]
async fn test_debounced_ends_with_its_signal() {
    let source = Signal::new(0);
    let settled = source.debounced(10);
    let weak = settled.downgrade();
    source.set(1);
    drop(settled);
    assert!(weak.upgrade().is_none());
    assert_eq!(source.subscriber_count(), 0);
    wait(40).await; // nothing left to run

    // Setting the source from the callback replaces the wait that is just
    // over, and dropping the last handle frees the one that is running.
    let settled = source.debounced(5);
    let held: Rc<RefCell<Option<Subscription>>> = Rc::default();
    let (again, last) = (source.clone(), Rc::clone(&held));
    let reading = settled.subscribe(move |value| {
        if *value < 5 {
            again.set(value + 1);
        } else {
            last.borrow_mut().take();
        }
    });
    *held.borrow_mut() = Some(reading);
    let weak = settled.downgrade();
    drop(settled);
    source.set(2);
    wait(120).await;
    assert_eq!(source.get(), 5);
    assert!(weak.upgrade().is_none());
    assert_eq!(source.subscriber_count(), 0);
}

//! The text API: one method per kind of text, a macro mirroring each, and
//! `live!`. Text shows its current value at once, then follows its Signal.
use dappr::framework::dom::bound_count;
use dappr::prelude::*;
use wasm_bindgen_test::*;
use web_sys::window;

wasm_bindgen_test_configure!(run_in_browser);

/// The text a component shows.
fn shown(component: &impl Component) -> String {
    component.get_element().text_content().unwrap_or_default()
}

#[wasm_bindgen_test]
fn test_static_text_insertion() {
    let dapp = Dapp::new();
    dapp.text("Test Static Text");

    let body = window().unwrap().document().unwrap().body().unwrap();
    assert!(body.inner_html().contains("<p>Test Static Text</p>"));
}

#[wasm_bindgen_test]
fn test_each_kind_of_text_has_its_tag_and_class() {
    let dapp = Dapp::new();
    let kinds = [
        (dapp.title("A title"), "H1", ""),
        (dapp.subtitle("A subtitle"), "P", "dappr-subtitle"),
        (dapp.header("A header"), "H2", ""),
        (dapp.subheader("A subheader"), "H3", ""),
        (dapp.text("A paragraph"), "P", ""),
        (dapp.caption("A caption"), "P", "dappr-caption"),
    ];
    for (text, tag, class) in &kinds {
        assert_eq!(text.get_element().tag_name(), *tag);
        assert_eq!(text.get_element().class_name(), *class);
    }
    assert_eq!(shown(&kinds[3].0), "A subheader");
}

/// A Signal's current value is shown as soon as the text is made, not
/// only from its first change.
#[wasm_bindgen_test]
fn test_text_shows_its_signal_at_once_and_follows_it() {
    let dapp = Dapp::new();
    let name = Signal::new("Ada".to_string());
    let text = dapp.text(&name);
    assert_eq!(shown(&text), "Ada");
    name.set("Grace".to_string());
    assert_eq!(shown(&text), "Grace");

    // A Signal of a number is text too.
    let count = Signal::new(3);
    let header = dapp.header(&count);
    assert_eq!(shown(&header), "3");
    count.set(4);
    assert_eq!(shown(&header), "4");
}

/// `live!` fills its template in at once, and again when any of its
/// Signals changes; format specs and named variables work.
#[wasm_bindgen_test]
fn test_live_text_fills_in_its_template_and_follows_every_signal() {
    let dapp = Dapp::new();
    let done = Signal::new(1);
    let total = Signal::new(4);
    let unit = "tasks";
    let share = computed!(done, total => done as f64 * 100.0 / total as f64);
    let text = dapp.text(live!("{} of {} {unit} ({:.1}%)", done, total, share));
    assert_eq!(shown(&text), "1 of 4 tasks (25.0%)");

    done.set(3);
    assert_eq!(shown(&text), "3 of 4 tasks (75.0%)");
    total.set(8);
    assert_eq!(shown(&text), "3 of 8 tasks (37.5%)");
}

/// Text that can never change is written once, and nothing is bound to
/// it; text following a Signal that others hold is bound.
#[wasm_bindgen_test]
fn test_fixed_text_binds_nothing() {
    let dapp = Dapp::new();
    let before = bound_count();
    let region = "North";
    dapp.title("Fixed");
    dapp.caption(String::from("Owned"));
    dapp.text(Signal::new("A Signal no one else holds".to_string()));
    dapp.html("<b>Fixed HTML</b>");
    text!("Hello from the {region}");
    assert_eq!(bound_count(), before);

    let name = Signal::new("Ada".to_string());
    let followed = dapp.text(&name);
    assert_eq!(bound_count(), before + 1);
    followed.unmount();
    assert_eq!(bound_count(), before);
}

/// The macros write to the current container: the one being filled by
/// `with`, otherwise the page. Each makes the same element as its method.
#[wasm_bindgen_test]
fn test_text_macros_write_to_the_current_container() {
    let card = Dapp::new().card();
    let count = Signal::new(2);
    card.with(|_| {
        title!("T");
        subtitle!("S");
        header!("H");
        subheader!("SH");
        text!("P {}", count);
        caption!("C");
    });

    let el = card.get_element();
    let text_of = |selector: &str| {
        el.query_selector(selector)
            .unwrap()
            .unwrap_or_else(|| panic!("no {selector} in the card"))
            .text_content()
            .unwrap()
    };
    assert_eq!(text_of("h1"), "T");
    assert_eq!(text_of(".dappr-subtitle"), "S");
    assert_eq!(text_of("h2"), "H");
    assert_eq!(text_of("h3"), "SH");
    assert_eq!(text_of("p:not([class])"), "P 2");
    assert_eq!(text_of(".dappr-caption"), "C");

    count.set(5);
    assert_eq!(text_of("p:not([class])"), "P 5");
}

/// As in `println!`, a string literal is a template: `{name}` fills in a
/// variable, and doubled braces show as one.
#[wasm_bindgen_test]
fn test_a_lone_literal_in_text_macros_is_a_template() {
    let card = Dapp::new().card();
    let name = "Ada";
    let (hello, braces) =
        card.with(|_| (text!("Hello, {name}!"), caption!("Write {{}} for a value")));
    assert_eq!(shown(&hello), "Hello, Ada!");
    assert_eq!(shown(&braces), "Write {} for a value");
}

/// Anything but a literal is shown as it is, braces and all, and a Signal
/// given alone is followed.
#[wasm_bindgen_test]
fn test_text_macros_show_other_text_as_it_is() {
    let card = Dapp::new().card();
    let braces = String::from("{not a template}");
    let count = Signal::new(7);
    let (owned, followed) = card.with(|_| (text!(braces), header!(&count)));
    assert_eq!(shown(&owned), "{not a template}");
    assert_eq!(shown(&followed), "7");
    count.set(8);
    assert_eq!(shown(&followed), "8");
}

/// `bind_text` gives any component text: fixed, or a Signal to follow.
/// Binding again replaces the earlier text, and lets go of its Signal.
#[wasm_bindgen_test]
fn test_bind_text_shows_text_and_replaces_what_it_followed() {
    let dapp = Dapp::new();
    let button = dapp.button("Start");
    let count = Signal::new(2);
    button.bind_text(live!("{} left", count));
    assert_eq!(shown(&button), "2 left");
    assert_eq!(count.subscriber_count(), 1);
    count.set(1);
    assert_eq!(shown(&button), "1 left");

    button.bind_text("Done");
    assert_eq!(shown(&button), "Done");
    assert_eq!(count.subscriber_count(), 0);
    count.set(0);
    assert_eq!(shown(&button), "Done");
}

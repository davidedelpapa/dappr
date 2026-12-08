//! Notices (`error`, `warning`, `info`, `success`), and how the outcome of a
//! `#[dappr::main]` function is shown.
#![allow(dead_code)]
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

fn window() -> web_sys::Window {
    web_sys::window().unwrap()
}

fn page_root() -> HtmlElement {
    window()
        .document()
        .unwrap()
        .get_element_by_id("dapp")
        .unwrap()
        .dyn_into()
        .unwrap()
}

fn style_of(el: &Element, pseudo: Option<&str>) -> web_sys::CssStyleDeclaration {
    match pseudo {
        Some(pseudo) => window()
            .get_computed_style_with_pseudo_elt(el, pseudo)
            .unwrap()
            .unwrap(),
        None => window().get_computed_style(el).unwrap().unwrap(),
    }
}

fn css(el: &Element, property: &str) -> String {
    style_of(el, None).get_property_value(property).unwrap()
}

fn icon_css(el: &Element, property: &str) -> String {
    style_of(el, Some("::before"))
        .get_property_value(property)
        .unwrap()
}

/// Takes no room on the page.
fn takes_no_room(el: &Element) -> bool {
    let bounds = el.get_bounding_client_rect();
    bounds.width() == 0.0 && bounds.height() == 0.0
}

#[wasm_bindgen_test]
fn test_each_kind_has_its_class_its_role_and_its_text() {
    let dapp = Dapp::new();
    let cases = [
        (dapp.error("It failed"), "error", "alert", "It failed"),
        (dapp.warning("Careful"), "warning", "status", "Careful"),
        (dapp.info("Good to know"), "info", "status", "Good to know"),
        (dapp.success("It worked"), "success", "status", "It worked"),
    ];
    for &(ref notice, kind, role, text) in &cases {
        let el = notice.get_element();
        assert_eq!(el.tag_name(), "DIV");
        assert_eq!(el.class_name(), format!("dappr-notice dappr-notice-{kind}"));
        assert_eq!(el.get_attribute("role").as_deref(), Some(role), "{kind}");
        assert_eq!(el.text_content().as_deref(), Some(text));
    }
    // Added in order, at the end of the page.
    let elements: Vec<Element> = cases
        .iter()
        .map(|(notice, ..)| notice.get_element().clone().unchecked_into())
        .collect();
    for pair in elements.windows(2) {
        assert_eq!(pair[0].next_element_sibling().as_ref(), Some(&pair[1]));
    }
    assert_eq!(page_root().last_element_child().as_ref(), elements.last());
}

#[wasm_bindgen_test]
fn test_each_kind_has_its_own_colour_and_icon() {
    let dapp = Dapp::new();
    let notices = [
        dapp.error("e"),
        dapp.warning("w"),
        dapp.info("i"),
        dapp.success("s"),
    ];
    let mut edges = Vec::new();
    let mut icons = Vec::new();
    for notice in &notices {
        let el = notice.get_element();
        assert_eq!(css(el, "display"), "flex");
        let edge = css(el, "border-left-color");
        // The icon is painted in the edge's colour, through the kind's shape.
        assert_eq!(icon_css(el, "background-color"), edge);
        let icon = icon_css(el, "mask-image");
        assert!(icon.contains("data:image/svg+xml"), "{icon}");
        // A tint of the same colour behind the text: see-through, not solid.
        let tint = css(el, "background-color");
        assert!(
            tint.starts_with("rgba(") || tint.starts_with("color("),
            "{tint}"
        );
        let width: f64 = icon_css(el, "width")
            .trim_end_matches("px")
            .parse()
            .unwrap();
        assert!(width > 10.0, "the icon has room: {width}px");
        edges.push(edge);
        icons.push(icon);
    }
    for i in 0..4 {
        for j in i + 1..4 {
            assert_ne!(edges[i], edges[j], "kinds {i} and {j} share a colour");
            assert_ne!(icons[i], icons[j], "kinds {i} and {j} share an icon");
        }
    }
}

#[wasm_bindgen_test]
fn test_a_notice_follows_a_signal() {
    let dapp = Dapp::new();
    let missing = Signal::new(0);
    let notice = dapp.warning(missing.map(|n| format!("{n} rows have no date")));
    assert_eq!(
        notice.get_element().text_content().as_deref(),
        Some("0 rows have no date")
    );
    missing.set(3);
    assert_eq!(
        notice.get_element().text_content().as_deref(),
        Some("3 rows have no date")
    );
}

#[wasm_bindgen_test]
fn test_a_notice_keeps_line_breaks_and_wraps_long_words() {
    let dapp = Dapp::new();
    let notice = dapp.error("Two problems:\n- no date\n- no region");
    let el = notice.get_element();
    assert_eq!(css(el, "white-space"), "pre-line");
    let line: f64 = css(el, "line-height")
        .trim_end_matches("px")
        .parse()
        .unwrap();
    assert!(
        el.get_bounding_client_rect().height() > 2.5 * line,
        "three lines, not one"
    );

    let narrow = dapp.container();
    narrow
        .get_element()
        .style()
        .set_property("width", "12rem")
        .unwrap();
    let long = narrow.error(format!("https://example.com/{}", "a".repeat(200)));
    assert!(
        long.get_element().scroll_width() <= narrow.get_element().client_width(),
        "a long URL wraps inside the notice"
    );
}

#[wasm_bindgen_test]
fn test_a_hidden_notice_takes_no_room_and_comes_back() {
    let dapp = Dapp::new();
    let failed = Signal::new(false);
    let notice = dapp.error("It failed").visible(&failed);
    assert!(
        takes_no_room(notice.get_element()),
        "hidden despite display: flex"
    );
    failed.set(true);
    assert!(!takes_no_room(notice.get_element()));
    assert_eq!(css(notice.get_element(), "display"), "flex");
}

#[wasm_bindgen_test]
fn test_a_container_has_notices_too() {
    let dapp = Dapp::new();
    let card = dapp.card();
    let notice = card.success("Saved");
    assert_eq!(
        notice.get_element().parent_element().unwrap(),
        card.get_element().clone().unchecked_into::<Element>()
    );
}

#[wasm_bindgen_test]
fn test_a_clone_is_another_handle_to_the_same_notice() {
    let dapp = Dapp::new();
    let notice = dapp.info("Before");
    let other = notice.clone();
    other.bind_text("After");
    assert_eq!(
        notice.get_element().text_content().as_deref(),
        Some("After")
    );
}

#[wasm_bindgen_test]
fn test_a_failed_load_looks_like_an_error_notice() {
    let dapp = Dapp::new();
    let data = Signal::new(Loadable::<String>::Loading);
    let status = dapp.load_status(&data);
    let error = dapp.error("It failed");
    let (status_el, error_el) = (status.get_element(), error.get_element());

    // Loading: a muted line with Pico's spinner, not a notice.
    assert_ne!(css(status_el, "display"), "flex");
    assert_ne!(css(status_el, "color"), css(error_el, "color"));
    assert!(!icon_css(status_el, "mask-image").contains("data:image/svg+xml"));

    // Failed: the error notice's box, colours and icon, and its role.
    data.set(Loadable::Failed("the server said no".to_string()));
    for property in [
        "display",
        "color",
        "background-color",
        "border-left-color",
        "border-left-width",
    ] {
        assert_eq!(
            css(status_el, property),
            css(error_el, property),
            "{property}"
        );
    }
    for property in ["mask-image", "background-color"] {
        assert_eq!(
            icon_css(status_el, property),
            icon_css(error_el, property),
            "icon {property}"
        );
    }
    assert_eq!(status_el.get_attribute("role").unwrap(), "alert");
    assert_eq!(
        status_el.text_content().unwrap(),
        "Could not load the data: the server said no"
    );

    // Ready: hidden, and no longer a notice.
    data.set(Loadable::Ready("here".to_string()));
    assert!(takes_no_room(status_el));
    assert!(!status_el.class_list().contains("dappr-notice"));
}

// ---- What a `#[dappr::main]` function returns ------------------------------
// `#[dappr::main]` runs `dappr::__private::start(app)` when the page loads;
// these call it directly. `tests/main_attribute.rs` runs the attribute itself.

fn notices_on_the_page() -> u32 {
    page_root()
        .query_selector_all(":scope > .dappr-notice-error")
        .unwrap()
        .length()
}

#[wasm_bindgen_test]
fn test_an_app_that_returns_nothing_or_ok_shows_no_error() {
    let before = notices_on_the_page();
    dappr::__private::start(|dapp: &Dapp| {
        dapp.text("Returns ()");
    });
    dappr::__private::start(|dapp: &Dapp| -> Result<(), String> {
        dapp.text("Returns Ok");
        Ok(())
    });
    assert_eq!(notices_on_the_page(), before);
}

#[wasm_bindgen_test]
fn test_an_err_is_shown_as_an_error_notice_after_what_was_built() {
    fn load() -> Result<(), String> {
        Err("orders.csv: row 3 has no date".to_string())
    }
    dappr::__private::start(|dapp: &Dapp| -> Result<(), String> {
        dapp.text("Built before the error");
        load()?;
        dapp.text("Never shown");
        Ok(())
    });
    let last = page_root().last_element_child().unwrap();
    assert_eq!(last.class_name(), "dappr-notice dappr-notice-error");
    assert_eq!(last.get_attribute("role").as_deref(), Some("alert"));
    assert_eq!(
        last.text_content().as_deref(),
        Some("orders.csv: row 3 has no date")
    );
    let before = last.previous_element_sibling().unwrap();
    assert_eq!(
        before.text_content().as_deref(),
        Some("Built before the error")
    );
}

#[wasm_bindgen_test]
fn test_an_err_is_written_with_the_alternate_flag_for_its_causes() {
    // Like `anyhow::Error`: `{}` is the outermost message, `{:#}` the chain.
    struct WithCause;
    impl std::fmt::Display for WithCause {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            if f.alternate() {
                write!(f, "Could not load the orders: row 3 has no date")
            } else {
                write!(f, "Could not load the orders")
            }
        }
    }
    dappr::__private::start(|_: &Dapp| -> Result<(), WithCause> { Err(WithCause) });
    let last = page_root().last_element_child().unwrap();
    assert_eq!(
        last.text_content().as_deref(),
        Some("Could not load the orders: row 3 has no date")
    );
}

#[wasm_bindgen_test]
fn test_an_error_inside_a_with_block_still_goes_to_the_page() {
    dappr::__private::start(|dapp: &Dapp| -> Result<(), String> {
        let card = dapp.card();
        card.with(|_| -> Result<(), String> {
            text!("In the card");
            Err("failed in the card".to_string())
        })?;
        Ok(())
    });
    let last = page_root().last_element_child().unwrap();
    assert_eq!(last.text_content().as_deref(), Some("failed in the card"));
    assert_eq!(last.parent_element().unwrap().id(), "dapp");
}

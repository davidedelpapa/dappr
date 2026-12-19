//! The nav bar every app has. The tests share one page, and so one bar;
//! each puts back what it changes.
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{window, Document, HtmlElement};

wasm_bindgen_test_configure!(run_in_browser);

const KEY: &str = "dappr-theme";

fn document() -> Document {
    window().unwrap().document().unwrap()
}

fn data_theme() -> Option<String> {
    document()
        .document_element()
        .unwrap()
        .get_attribute("data-theme")
}

fn storage() -> web_sys::Storage {
    window().unwrap().local_storage().unwrap().unwrap()
}

fn root_variable(name: &str) -> String {
    let root = document().document_element().unwrap();
    window()
        .unwrap()
        .get_computed_style(&root)
        .unwrap()
        .unwrap()
        .get_property_value(name)
        .unwrap()
        .trim()
        .to_string()
}

fn click(component: &impl Component) {
    component
        .get_element()
        .clone()
        .unchecked_into::<HtmlElement>()
        .click();
}

#[wasm_bindgen_test]
fn test_every_page_has_one_nav_bar_before_the_app() {
    let dapp = Dapp::new();
    let _again = Dapp::new();
    assert_eq!(
        document()
            .query_selector_all(".dappr-nav")
            .unwrap()
            .length(),
        1
    );

    let nav = dapp.nav();
    let bar: &HtmlElement = nav.get_element();
    assert_eq!(bar.tag_name(), "HEADER");
    assert!(!bar.has_attribute("hidden"));
    // Before the app, in its parent (the sidebar, once made, goes between).
    let mut next = bar.next_element_sibling();
    while next.as_ref().is_some_and(|el| el.id() != "dapp") {
        next = next.unwrap().next_element_sibling();
    }
    assert!(
        next.is_some(),
        "the bar should come before the app, beside it"
    );
    assert_eq!(dapp.nav().get_element(), bar, "one bar, whoever asks");
    assert_eq!(dapp.container().nav().get_element(), bar);
}

#[wasm_bindgen_test]
fn test_nav_title_is_empty_until_given_fixed_or_following() {
    let dapp = Dapp::new();
    let title = || {
        document()
            .query_selector(".dappr-nav-title")
            .unwrap()
            .unwrap()
            .text_content()
            .unwrap()
    };
    assert_eq!(title(), "");

    dapp.nav().title("Orders explorer");
    assert_eq!(title(), "Orders explorer");

    let region = Signal::new(String::from("North"));
    dapp.nav().title(live!("Sales: {}", region));
    assert_eq!(title(), "Sales: North");
    region.set(String::from("South"));
    assert_eq!(title(), "Sales: South");

    dapp.nav().title("");
}

#[wasm_bindgen_test]
fn test_theme_button_flips_the_page_and_remembers() {
    storage().remove_item(KEY).unwrap();
    let dapp = Dapp::new();
    dapp.set_theme(Theme::Light);
    let button = dapp.nav().theme_button();
    let label = || button.get_element().get_attribute("aria-label").unwrap();
    assert_eq!(label(), "Switch to the dark theme");

    click(&button);
    assert_eq!(data_theme().as_deref(), Some("dark"));
    assert!(dapp.dark_mode().get());
    assert_eq!(storage().get_item(KEY).unwrap().as_deref(), Some("dark"));
    assert_eq!(label(), "Switch to the light theme");

    click(&button);
    assert_eq!(data_theme().as_deref(), Some("light"));
    assert_eq!(storage().get_item(KEY).unwrap().as_deref(), Some("light"));
    assert_eq!(label(), "Switch to the dark theme");

    dapp.set_theme(Theme::System);
    storage().remove_item(KEY).unwrap();
}

/// A shown bar has a height the sidebar and anchors keep clear of; a
/// hidden one takes no room.
#[wasm_bindgen_test]
fn test_hidden_nav_takes_no_room() {
    let dapp = Dapp::new();
    assert_eq!(root_variable("--dappr-nav-height"), "3rem");
    let height = dapp.nav().get_element().get_bounding_client_rect().height();
    assert!(
        height > 30.0,
        "the bar should have its height, got {height}"
    );

    dapp.nav().visible(false);
    assert_eq!(root_variable("--dappr-nav-height"), "0px");
    assert_eq!(
        dapp.nav().get_element().get_bounding_client_rect().height(),
        0.0
    );

    dapp.nav().visible(true);
    assert_eq!(root_variable("--dappr-nav-height"), "3rem");
}

#[wasm_bindgen_test]
fn test_theme_button_can_be_hidden() {
    let dapp = Dapp::new();
    dapp.nav().theme_button().visible(false);
    assert!(dapp
        .nav()
        .theme_button()
        .get_element()
        .has_attribute("hidden"));
    dapp.nav().theme_button().visible(true);
    assert!(!dapp
        .nav()
        .theme_button()
        .get_element()
        .has_attribute("hidden"));
}

/// From 992px up, the sidebar is a column that stays in view: it starts
/// right under the nav bar.
#[wasm_bindgen_test]
fn test_sidebar_starts_below_the_nav_bar() {
    let dapp = Dapp::new();
    let sidebar = dapp.sidebar();
    if window().unwrap().inner_width().unwrap().as_f64().unwrap() < 992.0 {
        return;
    }
    let bar = dapp.nav().get_element().get_bounding_client_rect();
    let side = sidebar.get_element().get_bounding_client_rect();
    assert_eq!(side.top(), bar.bottom());
}

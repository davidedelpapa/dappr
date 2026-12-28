//! Suggestions under a text input, and the multi-select built on them.
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Element, Event, HtmlElement, HtmlInputElement, KeyboardEvent, KeyboardEventInit};

wasm_bindgen_test_configure!(run_in_browser);

fn crates() -> Vec<String> {
    ["serde_json", "my_serde", "serde", "tokio", "serde_derive"]
        .map(String::from)
        .to_vec()
}

fn input_of(el: &Element) -> HtmlInputElement {
    el.query_selector("input")
        .unwrap()
        .unwrap()
        .unchecked_into()
}

fn type_text(input: &HtmlInputElement, text: &str) {
    input.set_value(text);
    input.dispatch_event(&Event::new("input").unwrap()).unwrap();
}

/// Presses `key` in `target`; `false` if the page took it (preventDefault).
fn press(target: &HtmlElement, key: &str) -> bool {
    let init = KeyboardEventInit::new();
    init.set_key(key);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    target.dispatch_event(&event).unwrap()
}

fn popup(el: &Element) -> HtmlElement {
    el.query_selector(".dappr-suggestions")
        .unwrap()
        .unwrap()
        .unchecked_into()
}

/// The options listed, by their text.
fn options(el: &Element) -> Vec<String> {
    let nodes = el.query_selector_all("[role=option]").unwrap();
    (0..nodes.length())
        .map(|i| nodes.item(i).unwrap().text_content().unwrap())
        .collect()
}

fn option(el: &Element, at: u32) -> HtmlElement {
    el.query_selector_all("[role=option]")
        .unwrap()
        .item(at)
        .unwrap()
        .unchecked_into()
}

fn note(el: &Element) -> String {
    el.query_selector(".dappr-suggestions-note")
        .unwrap()
        .unwrap()
        .text_content()
        .unwrap()
}

fn attr(el: &Element, name: &str) -> String {
    el.get_attribute(name).unwrap_or_default()
}

fn chips(el: &Element) -> Vec<String> {
    let nodes = el.query_selector_all(".dappr-chip").unwrap();
    (0..nodes.length())
        .map(|i| attr(&nodes.item(i).unwrap().unchecked_into(), "aria-label"))
        .collect()
}

fn click(el: &HtmlElement) {
    let init = web_sys::MouseEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = web_sys::MouseEvent::new_with_mouse_event_init_dict("click", &init).unwrap();
    el.dispatch_event(&event).unwrap();
}

fn active_element() -> Option<Element> {
    web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .active_element()
}

// ---- Field::suggest ---------------------------------------------------------

#[wasm_bindgen_test]
fn test_typing_lists_names_that_start_with_it_first() {
    let dapp = Dapp::new();
    let name = dapp.text_input("Crate").suggest(crates());
    let el = name.element();
    let input = input_of(el);
    assert!(popup(el).hidden());

    type_text(&input, "SER");
    assert!(!popup(el).hidden());
    assert_eq!(
        options(el),
        ["serde", "serde_json", "serde_derive", "my_serde"]
    );
    // The match is in bold, in the option's own case.
    let bold = option(el, 3).query_selector("strong").unwrap().unwrap();
    assert_eq!(bold.text_content().unwrap(), "ser");
    assert_eq!(note(el), "");
    // Typing alone sets the value: no need to pick a suggestion.
    assert_eq!(name.get(), "SER");

    type_text(&input, "");
    assert!(popup(el).hidden());
}

#[wasm_bindgen_test]
fn test_the_box_is_a_combobox_named_by_its_label() {
    let dapp = Dapp::new();
    let name = dapp.text_input("Crate").suggest(&["serde", "tokio"]);
    let el = name.element();
    let input = input_of(el);

    assert_eq!(attr(&input, "role"), "combobox");
    assert_eq!(attr(&input, "aria-autocomplete"), "list");
    assert_eq!(attr(&input, "autocomplete"), "off");
    let listbox = el.query_selector("[role=listbox]").unwrap().unwrap();
    assert_eq!(attr(&input, "aria-controls"), listbox.id());
    let label = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id(&attr(&input, "aria-labelledby"))
        .unwrap();
    assert_eq!(label.text_content().unwrap(), "Crate");

    assert_eq!(attr(&input, "aria-expanded"), "false");
    type_text(&input, "s");
    assert_eq!(attr(&input, "aria-expanded"), "true");
}

#[wasm_bindgen_test]
fn test_arrow_keys_and_enter_pick_and_escape_closes() {
    let dapp = Dapp::new();
    let name = dapp.text_input("Crate").suggest(crates());
    let el = name.element();
    let input = input_of(el);
    let target: &HtmlElement = input.as_ref();

    type_text(&input, "serde");
    assert!(!press(target, "ArrowDown"));
    assert_eq!(attr(&option(el, 0), "aria-selected"), "true");
    assert_eq!(attr(&input, "aria-activedescendant"), option(el, 0).id());
    press(target, "ArrowDown");
    press(target, "ArrowDown");
    press(target, "ArrowUp");
    assert_eq!(attr(&option(el, 0), "aria-selected"), "false");
    assert_eq!(attr(&option(el, 1), "aria-selected"), "true");
    assert_eq!(attr(&input, "aria-activedescendant"), option(el, 1).id());

    assert!(!press(target, "Enter"));
    assert_eq!(name.get(), "serde_json");
    assert_eq!(input.value(), "serde_json");
    assert!(popup(el).hidden());
    assert_eq!(attr(&input, "aria-expanded"), "false");
    assert_eq!(attr(&input, "aria-activedescendant"), "");

    // Enter with no option chosen is the page's, not the list's.
    type_text(&input, "tok");
    assert!(press(target, "Enter"));
    assert_eq!(name.get(), "tok");
    assert!(!press(target, "Escape"));
    assert!(popup(el).hidden());
    // Down in a closed list opens it again.
    press(target, "ArrowDown");
    assert_eq!(options(el), ["tokio"]);
    // Other keys, and keys with Ctrl, are left alone.
    assert!(press(target, "a"));
}

#[wasm_bindgen_test]
fn test_a_click_on_an_option_picks_it_and_leaving_closes_the_list() {
    let dapp = Dapp::new();
    let name = dapp.text_input("Crate").suggest(crates());
    let el = name.element();
    let input = input_of(el);

    type_text(&input, "tok");
    // Pressing on the list keeps the focus in the box.
    let init = web_sys::MouseEventInit::new();
    init.set_bubbles(true);
    init.set_cancelable(true);
    let press = web_sys::MouseEvent::new_with_mouse_event_init_dict("mousedown", &init).unwrap();
    assert!(!option(el, 0).dispatch_event(&press).unwrap());
    // A click on the bold part of the option counts too.
    let bold: HtmlElement = option(el, 0)
        .query_selector("strong")
        .unwrap()
        .unwrap()
        .unchecked_into();
    click(&bold);
    assert_eq!(name.get(), "tokio");
    assert!(popup(el).hidden());

    type_text(&input, "s");
    assert!(!popup(el).hidden());
    input.dispatch_event(&Event::new("blur").unwrap()).unwrap();
    assert!(popup(el).hidden());

    // A click in the box opens it on the first options.
    type_text(&input, "");
    click(input.as_ref());
    assert_eq!(options(el).len(), 5);
}

#[wasm_bindgen_test]
fn test_the_list_shows_ten_and_says_how_many_more() {
    let dapp = Dapp::new();
    let names: Vec<String> = (0..12_345).map(|n| format!("crate{n}")).collect();
    let name = dapp.text_input("Crate").suggest(&names);
    let el = name.element();
    let input = input_of(el);

    type_text(&input, "crate");
    assert_eq!(options(el).len(), 10);
    assert_eq!(options(el)[..3], ["crate0", "crate1", "crate2"]);
    assert_eq!(note(el), "12,335 more: keep typing to narrow them down");

    type_text(&input, "crate1234");
    assert_eq!(options(el)[0], "crate1234");
    assert_eq!(note(el), "");

    type_text(&input, "nothing like it");
    assert!(options(el).is_empty());
    assert_eq!(note(el), "No match");
    assert!(!popup(el).hidden());
    assert_eq!(attr(&input, "aria-expanded"), "false");
}

#[wasm_bindgen_test]
fn test_the_list_follows_options_that_load_later() {
    let dapp = Dapp::new();
    let names: Signal<Vec<String>> = Signal::new(Vec::new());
    let name = dapp.text_input("Crate").suggest(&names);
    let el = name.element();
    let input = input_of(el);

    // Nothing to suggest yet, and nothing said about it.
    type_text(&input, "ser");
    assert!(options(el).is_empty());
    assert!(popup(el).hidden());

    // The open list fills in when the options arrive.
    names.set(crates());
    assert_eq!(options(el)[0], "serde");
    names.set(vec!["serenity".to_string()]);
    assert_eq!(options(el), ["serenity"]);
}

#[wasm_bindgen_test]
fn test_suggestions_take_any_displayable_options() {
    let dapp = Dapp::new();
    let year = dapp.text_input("Year").suggest(&[2024, 2025, 2026]);
    let input = input_of(year.element());
    type_text(&input, "202");
    assert_eq!(options(year.element()), ["2024", "2025", "2026"]);
    press(input.as_ref(), "ArrowDown");
    press(input.as_ref(), "Enter");
    assert_eq!(year.get(), "2024");
}

/// The part of each option in bold.
fn bold(el: &Element) -> Vec<String> {
    let nodes = el.query_selector_all("[role=option] strong").unwrap();
    (0..nodes.length())
        .map(|i| nodes.item(i).unwrap().text_content().unwrap())
        .collect()
}

#[wasm_bindgen_test]
fn test_match_as_makes_two_spellings_the_same() {
    let dapp = Dapp::new();
    let names = Signal::new(vec!["wasm-bindgen".to_string(), "Wasm_Split".to_string()]);
    let name = dapp
        .text_input("Crate")
        .suggest(&names)
        .match_as(|text| text.replace('_', "-"));
    let input = input_of(name.element());

    // Either spelling finds both, shown as they are, the match in bold.
    for typed in ["wasm_", "WASM-"] {
        type_text(&input, typed);
        assert_eq!(options(name.element()), ["Wasm_Split", "wasm-bindgen"]);
        assert_eq!(bold(name.element()), ["Wasm_", "wasm-"]);
    }
    // The value is what was typed, or the option as it is written.
    assert_eq!(name.get(), "WASM-");
    click(&option(name.element(), 0));
    assert_eq!(name.get(), "Wasm_Split");

    // Options that load later are matched the same way.
    names.set(vec!["serde_json".to_string()]);
    type_text(&input, "e-j");
    assert_eq!(options(name.element()), ["serde_json"]);
    assert_eq!(bold(name.element()), ["e_j"]);
}

#[wasm_bindgen_test]
fn test_match_as_works_on_a_multiselect() {
    let dapp = Dapp::new();
    let picked = dapp
        .multiselect("Compare", &["wasm-bindgen", "serde_json"])
        .match_as(|text| text.replace(['-', '_'], ""));
    type_text(&input_of(picked.element()), "wasmbind");
    assert_eq!(options(picked.element()), ["wasm-bindgen"]);
    assert_eq!(bold(picked.element()), ["wasm-bind"]);
    click(&option(picked.element(), 0));
    assert_eq!(picked.get(), ["wasm-bindgen"]);
}

#[wasm_bindgen_test]
#[should_panic(expected = "Field::match_as goes after Field::suggest")]
fn test_match_as_needs_suggestions() {
    let dapp = Dapp::new();
    dapp.text_input("Name").match_as(|text| text.to_string());
}

#[wasm_bindgen_test]
#[should_panic(expected = "Field::suggest works on a text input")]
fn test_a_textarea_cannot_take_suggestions() {
    let dapp = Dapp::new();
    dapp.textarea("Notes").suggest(&["a"]);
}

// ---- MultiSelect --------------------------------------------------------------

#[wasm_bindgen_test]
fn test_a_multiselect_picks_values_as_chips() {
    let dapp = Dapp::new();
    let picked = dapp.multiselect("Compare", &["serde", "tokio", "rand"]);
    let el = picked.element();
    let input = input_of(el);
    assert!(picked.get().is_empty());
    assert!(chips(el).is_empty());
    assert_eq!(el.tag_name(), "FIELDSET");
    let legend = el.query_selector("legend").unwrap().unwrap();
    assert_eq!(legend.text_content().unwrap(), "Compare");
    assert_eq!(attr(&input, "aria-labelledby"), legend.id());

    // A click opens the list; a pick adds a chip, and the list stays open
    // on what is left.
    click(input.as_ref());
    assert_eq!(options(el), ["serde", "tokio", "rand"]);
    click(&option(el, 1));
    assert_eq!(picked.get(), ["tokio"]);
    assert_eq!(chips(el), ["Remove tokio"]);
    assert_eq!(options(el), ["serde", "rand"]);
    assert!(!popup(el).hidden());

    // By the keyboard: the box empties after each pick.
    type_text(&input, "ra");
    press(input.as_ref(), "ArrowDown");
    press(input.as_ref(), "Enter");
    assert_eq!(picked.get(), ["tokio", "rand"]);
    assert_eq!(input.value(), "");
    assert_eq!(options(el), ["serde"]);
    assert_eq!(chips(el), ["Remove tokio", "Remove rand"]);
    let chip = el.query_selector(".dappr-chip").unwrap().unwrap();
    assert_eq!(chip.text_content().unwrap(), "tokio×");

    // Typing a value that is not an option picks nothing.
    type_text(&input, "syn");
    assert!(press(input.as_ref(), "Enter"));
    assert_eq!(picked.get(), ["tokio", "rand"]);
}

#[wasm_bindgen_test]
fn test_chips_and_backspace_take_values_out() {
    let dapp = Dapp::new();
    let picked = dapp
        .multiselect("Compare", &["serde", "tokio", "rand"])
        .with_value(vec!["serde", "tokio", "rand"]);
    let el = picked.element();
    let input = input_of(el);
    assert_eq!(chips(el).len(), 3);

    let tokio: HtmlElement = el
        .query_selector_all(".dappr-chip")
        .unwrap()
        .item(1)
        .unwrap()
        .unchecked_into();
    tokio.click();
    assert_eq!(picked.get(), ["serde", "rand"]);
    assert_eq!(active_element(), Some(input.clone().into()));

    // Backspace in an empty box takes out the last; with text, it edits.
    type_text(&input, "x");
    assert!(press(input.as_ref(), "Backspace"));
    assert_eq!(picked.get(), ["serde", "rand"]);
    type_text(&input, "");
    assert!(!press(input.as_ref(), "Backspace"));
    assert_eq!(picked.get(), ["serde"]);

    // Setting the value from code redraws the chips.
    picked.set(vec!["rand", "tokio"]);
    assert_eq!(chips(el), ["Remove rand", "Remove tokio"]);
}

#[wasm_bindgen_test]
fn test_a_disabled_multiselect_disables_the_box_and_the_chips() {
    let dapp = Dapp::new();
    let off = Signal::new(true);
    let picked = dapp
        .multiselect("Compare", &["serde", "tokio"])
        .with_value(vec!["serde"])
        .placeholder("Add a crate…")
        .disabled(&off);
    let el = picked.element();
    let input = input_of(el);
    let chip = el.query_selector(".dappr-chip").unwrap().unwrap();
    assert_eq!(attr(&input, "placeholder"), "Add a crate…");
    assert!(input.matches(":disabled").unwrap());
    assert!(chip.matches(":disabled").unwrap());
    off.set(false);
    assert!(!input.matches(":disabled").unwrap());
}

#[wasm_bindgen_test]
fn test_a_multiselect_follows_options_that_load_later() {
    let dapp = Dapp::new();
    let names: Signal<Vec<String>> = Signal::new(Vec::new());
    let picked = dapp.multiselect("Compare", &names);
    let el = picked.element();
    let input = input_of(el);
    type_text(&input, "tok");
    assert!(options(el).is_empty());
    names.set(crates());
    assert_eq!(options(el), ["tokio"]);
    press(input.as_ref(), "ArrowDown");
    press(input.as_ref(), "Enter");
    assert_eq!(picked.get(), ["tokio"]);
}

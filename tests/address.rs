//! The page's address as app state: `query_param` and `in_address`. The
//! tests share one page; each uses parameter names of its own, and puts the
//! address back as it found it.
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{window, HtmlSelectElement};

wasm_bindgen_test_configure!(run_in_browser);

/// The address now: `?a=1&b=2`, or `""`.
fn search() -> String {
    window().unwrap().location().search().unwrap()
}

/// Runs `test` with the address's query set to `query` (`"?a=1"`), then
/// puts the address back.
fn with_address(query: &str, test: impl FnOnce()) {
    let location = window().unwrap().location();
    let before = location.href().unwrap();
    let path = location.pathname().unwrap();
    replace(&format!("{path}{query}"));
    test();
    replace(&before);
}

fn replace(url: &str) {
    window()
        .unwrap()
        .history()
        .unwrap()
        .replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(url))
        .unwrap();
}

/// What the browser does on Back or Forward, after the address changed.
fn back_or_forward_to(query: &str) {
    let path = window().unwrap().location().pathname().unwrap();
    replace(&format!("{path}{query}"));
    let event = web_sys::Event::new("popstate").unwrap();
    window().unwrap().dispatch_event(&event).unwrap();
}

#[wasm_bindgen_test]
fn test_query_param_reads_and_writes_the_address() {
    with_address("?other=1&qp_crate=serde", || {
        let dapp = Dapp::new();
        let name = dapp.query_param("qp_crate");
        assert_eq!(name.get(), "serde");
        assert_eq!(dapp.query_param("qp_missing").get(), "");

        // Both ways, and other parameters stay.
        name.set("tokio".to_string());
        assert_eq!(search(), "?other=1&qp_crate=tokio");
        // Every call gives the same Signal.
        assert_eq!(dapp.query_param("qp_crate").get(), "tokio");

        // Text is encoded, and reads back as it was.
        name.set("a b&c=d".to_string());
        assert_eq!(search(), "?other=1&qp_crate=a+b%26c%3Dd");
        name.set(String::new());
        assert_eq!(search(), "?other=1");
    });
}

#[wasm_bindgen_test]
fn test_a_text_input_starts_from_the_address_and_writes_back() {
    with_address("?ia_text=tokio", || {
        let dapp = Dapp::new();
        let field = dapp.text_input("Crate").in_address("ia_text");
        assert_eq!(field.get(), "tokio");

        field.set("serde".to_string());
        assert_eq!(search(), "?ia_text=serde");
        // Back at its start value, the parameter goes.
        field.set(String::new());
        assert_eq!(search(), "");
    });
}

#[wasm_bindgen_test]
fn test_a_select_takes_only_its_options_from_the_address() {
    with_address("?ia_year=2025&ia_bad=1999&ia_num=abc", || {
        let dapp = Dapp::new();
        let year = dapp
            .select("Year", &[2024, 2025, 2026])
            .in_address("ia_year");
        assert_eq!(year.get(), 2025);
        let shown: HtmlSelectElement = year.control().clone().unchecked_into();
        assert_eq!(shown.selected_index(), 1);

        // Not one of the options: the field keeps its own, and the address
        // drops what the field could not use.
        let bad = dapp.select("Year", &[2024, 2025]).in_address("ia_bad");
        assert_eq!(bad.get(), 2024);
        // Not a number: the same.
        let number = dapp.integer("How many", 3).in_address("ia_num");
        assert_eq!(number.get(), 3);
        assert_eq!(search(), "?ia_year=2025");

        // Picking on the page writes the address.
        shown.set_selected_index(2);
        shown
            .dispatch_event(&web_sys::Event::new("change").unwrap())
            .unwrap();
        assert_eq!(year.get(), 2026);
        assert_eq!(search(), "?ia_year=2026");
    });
}

#[wasm_bindgen_test]
fn test_back_and_forward_move_the_field() {
    with_address("?ia_back=b", || {
        let dapp = Dapp::new();
        let pick = dapp
            .radio("Pick", &["a", "b", "c"].map(String::from))
            .in_address("ia_back");
        assert_eq!(pick.get(), "b");

        back_or_forward_to("?ia_back=c");
        assert_eq!(pick.get(), "c");
        // No parameter: the value the field started with.
        back_or_forward_to("");
        assert_eq!(pick.get(), "a");
        // A value it cannot show changes nothing.
        back_or_forward_to("?ia_back=z");
        assert_eq!(pick.get(), "a");
    });
}

#[wasm_bindgen_test]
fn test_a_multiselect_reads_and_writes_a_list_in_the_address() {
    with_address("?ms_crates=tokio,nope,%20serde,tokio", || {
        let dapp = Dapp::new();
        let picked = dapp
            .multiselect("Compare", &["serde", "tokio", "rand"].map(String::from))
            .in_address("ms_crates");
        // Unknown values and repeats are left out, from the address too.
        assert_eq!(picked.get(), ["tokio", "serde"]);
        assert_eq!(search(), "?ms_crates=tokio,serde");

        picked.update(|names| names.push("rand".to_string()));
        assert_eq!(search(), "?ms_crates=tokio,serde,rand");
        // Back at its start value, the parameter goes.
        picked.set(Vec::new());
        assert_eq!(search(), "");

        back_or_forward_to("?ms_crates=rand");
        assert_eq!(picked.get(), ["rand"]);
        back_or_forward_to("");
        assert!(picked.get().is_empty());
    });
}

#[wasm_bindgen_test]
fn test_a_multiselect_leaves_values_with_commas_out_of_the_address() {
    with_address("", || {
        let dapp = Dapp::new();
        let picked = dapp
            .multiselect("Places", &["Paris, France", "Rome"].map(String::from))
            .in_address("ms_places");
        picked.set(["Paris, France", "Rome"].map(String::from).to_vec());
        assert_eq!(search(), "?ms_places=Rome");
        // Still picked on the page.
        assert_eq!(picked.get(), ["Paris, France", "Rome"]);
    });
}

#[wasm_bindgen_test]
fn test_a_multiselect_takes_any_value_while_its_options_load() {
    with_address("?ms_load=serde,tokio&ms_nums=3,x,5", || {
        let dapp = Dapp::new();
        let names: Signal<Vec<String>> = Signal::new(Vec::new());
        let picked = dapp.multiselect("Compare", &names).in_address("ms_load");
        assert_eq!(picked.get(), ["serde", "tokio"]);
        // Values that do not read as the type are left out.
        let numbers = dapp.multiselect("Sizes", &[1, 3, 5]).in_address("ms_nums");
        assert_eq!(numbers.get(), [3, 5]);
        assert_eq!(search(), "?ms_load=serde,tokio&ms_nums=3,5");
    });
}

#[wasm_bindgen_test]
fn test_a_comma_in_a_text_value_stays_a_comma() {
    with_address("", || {
        let dapp = Dapp::new();
        let place = dapp.text_input("Place").in_address("ms_text");
        place.set("Paris, France".to_string());
        assert_eq!(search(), "?ms_text=Paris,+France");
        assert_eq!(dapp.query_param("ms_text").get(), "Paris, France");
    });
}

#[wasm_bindgen_test]
fn test_a_switch_and_a_query_param_share_the_parameter() {
    with_address("", || {
        let dapp = Dapp::new();
        let compact = dapp.switch("Compact", false).in_address("ia_flag");
        let param = dapp.query_param("ia_flag");
        assert_eq!(param.get(), "");

        compact.set(true);
        assert_eq!(param.get(), "true");
        assert_eq!(search(), "?ia_flag=true");
        // Code that sets the parameter moves the field.
        param.set("false".to_string());
        assert!(!compact.get());
        assert_eq!(search(), "");
    });
}

fn history_length() -> u32 {
    window().unwrap().history().unwrap().length().unwrap()
}

/// The label buttons of a set of tabs, from one of its tabs.
fn tab_button(tab: &Tab, index: u32) -> web_sys::HtmlElement {
    let root = tab
        .get_element()
        .parent_element()
        .unwrap()
        .parent_element()
        .unwrap();
    root.query_selector_all("[role=tab]")
        .unwrap()
        .item(index)
        .unwrap()
        .unchecked_into()
}

fn shown(tabs: &[Tab]) -> Vec<bool> {
    tabs.iter().map(|tab| tab.shown().get()).collect()
}

#[wasm_bindgen_test]
fn test_tabs_in_address_open_on_the_tab_named() {
    with_address("?other=1&ta_open=release-notes", || {
        let dapp = Dapp::new();
        let tabs = dapp.tabs_in_address("ta_open", ["Overview", "Release notes", "Owners"]);
        assert_eq!(shown(&tabs), [false, true, false]);
        assert_eq!(search(), "?other=1&ta_open=release-notes");
    });
    // A value that names no tab is dropped; so is the first tab's. (A name
    // each: the page keeps one Signal per name.)
    for (name, value) in [("ta_bad", "nope"), ("ta_first", "overview")] {
        with_address(&format!("?{name}={value}"), || {
            let dapp = Dapp::new();
            let tabs = dapp.tabs_in_address(name, ["Overview", "Versions"]);
            assert_eq!(shown(&tabs), [true, false]);
            assert_eq!(search(), "");
        });
    }
}

#[wasm_bindgen_test]
fn test_picking_a_tab_is_a_step_in_the_history() {
    with_address("", || {
        let dapp = Dapp::new();
        let tabs = dapp.tabs_in_address("ta_pick", ["Overview", "Versions", "Owners"]);
        let steps = history_length();

        // A click: the address says so, as a new step.
        tab_button(&tabs[1], 1).click();
        assert_eq!(search(), "?ta_pick=versions");
        assert_eq!(history_length(), steps + 1);
        // Clicking the tab already shown adds nothing.
        tab_button(&tabs[1], 1).click();
        assert_eq!(history_length(), steps + 1);
        // Back to the first tab: no parameter, another step.
        tab_button(&tabs[0], 0).click();
        assert_eq!(search(), "");
        assert_eq!(history_length(), steps + 2);

        // From code: the address follows, in place.
        tabs[2].select();
        assert_eq!(search(), "?ta_pick=owners");
        assert_eq!(history_length(), steps + 2);
    });
}

#[wasm_bindgen_test]
fn test_back_and_forward_move_between_tabs() {
    with_address("?ta_back=versions", || {
        let dapp = Dapp::new();
        let tabs = dapp.tabs_in_address("ta_back", ["Overview", "Versions", "Owners"]);
        back_or_forward_to("?ta_back=owners");
        assert_eq!(shown(&tabs), [false, false, true]);
        back_or_forward_to("");
        assert_eq!(shown(&tabs), [true, false, false]);
        // A value that names no tab changes nothing.
        back_or_forward_to("?ta_back=nope");
        assert_eq!(shown(&tabs), [true, false, false]);
        // Code that sets the parameter moves the tabs too.
        dapp.query_param("ta_back").set("versions".to_string());
        assert_eq!(shown(&tabs), [false, true, false]);
    });
}

#[wasm_bindgen_test]
fn test_tabs_removed_stop_following_the_address() {
    with_address("", || {
        let dapp = Dapp::new();
        let param = dapp.query_param("ta_gone");
        let before = param.subscriber_count();
        let container = dapp.container();
        let tabs = container.tabs_in_address("ta_gone", ["One", "Two"]);
        assert!(param.subscriber_count() > before);
        container.clear();
        assert_eq!(param.subscriber_count(), before);
        // The handles still work, and leave the address alone.
        tabs[1].select();
        assert_eq!(search(), "");
    });
}

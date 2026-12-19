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

//! `#[dappr::main]` itself: the function it generates runs the app with the
//! page, and shows the app's error on it.
//!
//! In an app, the browser runs that function when the page loads. The test
//! harness runs no start function, so the test calls it, then checks what
//! the app left on the page. This file holds no other test, so nothing else
//! writes to the page first.
use dappr::prelude::*;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

struct MissingFile;

impl std::fmt::Display for MissingFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "orders.csv is missing")
    }
}

fn load_orders() -> Result<DTable, MissingFile> {
    Err(MissingFile)
}

#[dappr::main]
fn app(dapp: &Dapp) -> Result<(), MissingFile> {
    title!("Built before the error");
    let orders = load_orders()?;
    dapp.table(orders);
    text!("Never shown");
    Ok(())
}

#[wasm_bindgen_test]
fn test_the_app_runs_with_the_page_and_its_error_is_shown() {
    __dappr_main();
    let root = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .get_element_by_id("dapp")
        .unwrap();
    let mut shown = Vec::new();
    let mut next = root.first_element_child();
    while let Some(el) = next {
        shown.push((el.class_name(), el.text_content().unwrap_or_default()));
        next = el.next_element_sibling();
    }
    assert_eq!(
        shown,
        vec![
            (String::new(), "Built before the error".to_string()),
            (
                "dappr-notice dappr-notice-error".to_string(),
                "orders.csv is missing".to_string()
            ),
        ]
    );
}

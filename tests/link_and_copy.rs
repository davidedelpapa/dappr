//! `dapp.link` and `dapp.copy_button`: the address of a link is checked, and
//! a copy button says what came of the press.
use dappr::framework::dom::bound_count;
use dappr::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

async fn wait(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

fn shown(component: &impl Component) -> String {
    component.element().text_content().unwrap_or_default()
}

fn colour(component: &impl Component) -> String {
    web_sys::window()
        .unwrap()
        .get_computed_style(component.element())
        .unwrap()
        .unwrap()
        .get_property_value("color")
        .unwrap()
}

#[wasm_bindgen_test]
fn test_a_link_follows_its_label_and_address() {
    let dapp = Dapp::new();
    let name = Signal::new("serde".to_string());
    let link = dapp.link(
        live!("{} on crates.io", name),
        name.map(|name| format!("https://crates.io/crates/{name}")),
    );
    assert_eq!(link.element().tag_name(), "A");
    assert_eq!(shown(&link), "serde on crates.io");
    name.set("tokio".to_string());
    assert_eq!(shown(&link), "tokio on crates.io");
    assert_eq!(
        link.get_attribute("href").as_deref(),
        Some("https://crates.io/crates/tokio")
    );

    // Two links are two lines, each as wide as its text.
    let next = dapp.link("Home", "/");
    let (first, second) = (
        link.element().get_bounding_client_rect(),
        next.element().get_bounding_client_rect(),
    );
    assert!(second.top() >= first.bottom());
    assert!(second.width() < first.width());

    // Fixed texts bind nothing.
    let bound = bound_count();
    dapp.link("Docs", "https://docs.rs/dappr");
    assert_eq!(bound_count(), bound);
}

#[wasm_bindgen_test]
async fn test_a_link_without_a_safe_address_is_only_text() {
    let dapp = Dapp::new();
    let address = Signal::new(String::new());
    let text = dapp.text("Plain text");
    let link = dapp.link("Homepage", &address);
    assert_eq!(link.get_attribute("href"), None);
    assert_eq!(colour(&link), colour(&text), "it does not look like a link");

    address.set("https://serde.rs".to_string());
    assert!(link.get_attribute("href").is_some());
    wait(400).await; // Pico fades from one colour to the other
    assert_ne!(colour(&link), colour(&text));

    address.set("javascript:alert(1)".to_string());
    assert_eq!(link.get_attribute("href"), None);
    assert_eq!(shown(&link), "Homepage");
}

/// A clipboard in the browser's place, which keeps what it is given, or
/// refuses it, and the older way of copying switched off.
#[wasm_bindgen(inline_js = "
export function stand_in_clipboard(accept) {
    globalThis.copied = [];
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: {
        writeText(text) {
            if (!accept) return Promise.reject(new Error('not allowed'));
            globalThis.copied.push(text);
            return Promise.resolve();
        },
    }});
    document.execCommand = () => false;
}
export function no_clipboard() {
    globalThis.copied = [];
    Object.defineProperty(navigator, 'clipboard', { configurable: true, value: undefined });
    document.execCommand = () => {
        globalThis.copied.push(document.activeElement.value);
        return true;
    };
}
export function copied() { return globalThis.copied.join('|'); }
")]
extern "C" {
    fn stand_in_clipboard(accept: bool);
    fn no_clipboard();
    fn copied() -> String;
}

#[wasm_bindgen_test]
async fn test_a_copy_button_copies_the_current_text_and_says_so() {
    stand_in_clipboard(true);
    let dapp = Dapp::new();
    let text = Signal::new("cargo add serde".to_string());
    let label = Signal::new("Copy".to_string());
    let button = dapp.copy_button(&label, &text);
    assert_eq!(shown(&button), "Copy");

    text.set("cargo add tokio".to_string());
    button.element().click();
    wait(20).await;
    assert_eq!(copied(), "cargo add tokio");
    assert_eq!(shown(&button), "Copied!");
    assert_eq!(button.clicks().get(), 1);

    // A second press starts the two seconds over, and a new label waits for
    // them to end.
    wait(1200).await;
    button.element().click();
    label.set("Copy again".to_string());
    wait(1200).await;
    assert_eq!(shown(&button), "Copied!", "the first wait was called off");
    wait(1000).await;
    assert_eq!(shown(&button), "Copy again");
}

#[wasm_bindgen_test]
async fn test_a_copy_button_without_a_clipboard() {
    let dapp = Dapp::new();
    // The browser refuses, and so does the older way.
    stand_in_clipboard(false);
    let button = dapp.copy_button("Copy", "text");
    button.element().click();
    wait(20).await;
    assert_eq!(shown(&button), "Couldn't copy");

    // A page without https has no clipboard: the older way does it, and
    // leaves nothing on the page.
    no_clipboard();
    let areas = || {
        let document = web_sys::window().unwrap().document().unwrap();
        document.query_selector_all("textarea").unwrap().length()
    };
    let before = areas();
    let button = dapp.copy_button("Copy", "two\nlines");
    button.element().focus().unwrap();
    button.element().click();
    wait(20).await;
    assert_eq!(copied(), "two\nlines");
    assert_eq!(shown(&button), "Copied!");
    assert_eq!(areas(), before);
    let focused = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .active_element();
    assert_eq!(focused.as_ref(), Some(button.element().as_ref()));
    // Taken off the page while it says "Copied!".
    button.unmount();
}

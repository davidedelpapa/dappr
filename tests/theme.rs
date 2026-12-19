//! Light and dark. The tests share one page, so each starts from the
//! system theme with no saved choice.
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{window, Element, HtmlInputElement};

wasm_bindgen_test_configure!(run_in_browser);

const KEY: &str = "dappr-theme";

async fn sleep(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

fn html() -> Element {
    window()
        .unwrap()
        .document()
        .unwrap()
        .document_element()
        .unwrap()
}

fn data_theme() -> Option<String> {
    html().get_attribute("data-theme")
}

fn storage() -> web_sys::Storage {
    window().unwrap().local_storage().unwrap().unwrap()
}

fn system_is_dark() -> bool {
    window()
        .unwrap()
        .match_media("(prefers-color-scheme: dark)")
        .unwrap()
        .unwrap()
        .matches()
}

/// A page on the system theme, with no choice saved from an earlier test.
fn fresh_page() -> Dapp {
    storage().remove_item(KEY).unwrap();
    let dapp = Dapp::new();
    dapp.set_theme(Theme::System);
    dapp
}

/// The viewer flipping the switch: the browser changes `checked`, then
/// fires `change`.
fn flip(switch: &Field<bool>) {
    let input: &HtmlInputElement = switch.control().unchecked_ref();
    input.set_checked(!input.checked());
    input
        .dispatch_event(&web_sys::Event::new("change").unwrap())
        .unwrap();
}

#[wasm_bindgen_test]
fn test_set_theme_marks_the_page_and_dark_mode_follows() {
    let dapp = fresh_page();
    let dark = dapp.dark_mode();
    assert_eq!(data_theme(), None);
    assert_eq!(dark.get(), system_is_dark());

    dapp.set_theme(Theme::Dark);
    assert_eq!(data_theme().as_deref(), Some("dark"));
    assert!(dark.get(), "dark_mode should change at once");

    dapp.set_theme(Theme::Light);
    assert_eq!(data_theme().as_deref(), Some("light"));
    assert!(!dark.get());

    dapp.set_theme(Theme::System);
    assert_eq!(data_theme(), None);
    assert_eq!(dark.get(), system_is_dark());
}

#[wasm_bindgen_test]
fn test_set_theme_follows_a_signal_until_called_again() {
    let dapp = fresh_page();
    let theme = Signal::new(Theme::Dark);
    dapp.set_theme(&theme);
    assert_eq!(data_theme().as_deref(), Some("dark"));
    theme.set(Theme::Light);
    assert_eq!(data_theme().as_deref(), Some("light"));

    // A later call replaces the Signal: changing it does nothing any more.
    dapp.set_theme(Theme::System);
    theme.set(Theme::Dark);
    assert_eq!(data_theme(), None);
}

/// A page that embeds the app may set `data-theme` itself.
#[wasm_bindgen_test]
async fn test_dark_mode_sees_a_theme_set_by_someone_else() {
    let dapp = fresh_page();
    let dark = dapp.dark_mode();
    html().set_attribute("data-theme", "dark").unwrap();
    sleep(0).await;
    assert!(dark.get());
    html().set_attribute("data-theme", "light").unwrap();
    sleep(0).await;
    assert!(!dark.get());
    dapp.set_theme(Theme::System);
}

#[wasm_bindgen_test]
fn test_theme_switch_flips_the_page_and_remembers() {
    let dapp = fresh_page();
    let switch = dapp.theme_switch("Dark mode");
    let starts_dark = system_is_dark();
    assert_eq!(switch.get(), starts_dark);
    assert_eq!(storage().get_item(KEY).unwrap(), None, "nothing saved yet");

    flip(&switch);
    let (theme, saved) = if starts_dark {
        ("light", "light")
    } else {
        ("dark", "dark")
    };
    assert_eq!(data_theme().as_deref(), Some(theme));
    assert_eq!(dapp.dark_mode().get(), !starts_dark);
    assert_eq!(switch.get(), !starts_dark);
    assert_eq!(storage().get_item(KEY).unwrap().as_deref(), Some(saved));

    flip(&switch);
    assert_eq!(dapp.dark_mode().get(), starts_dark);
    assert_eq!(switch.get(), starts_dark);

    dapp.set_theme(Theme::System);
    storage().remove_item(KEY).unwrap();
}

#[wasm_bindgen_test]
fn test_theme_switch_opens_in_the_saved_choice() {
    let dapp = fresh_page();
    storage().set_item(KEY, "dark").unwrap();
    let switch = dapp.theme_switch("Dark mode");
    assert_eq!(data_theme().as_deref(), Some("dark"));
    assert!(switch.get());
    let input: &HtmlInputElement = switch.control().unchecked_ref();
    assert!(input.checked());

    dapp.set_theme(Theme::System);
    storage().remove_item(KEY).unwrap();
}

/// The switch shows the page's theme, whoever sets it; the app setting it
/// is not the viewer's choice, so nothing is saved.
#[wasm_bindgen_test]
fn test_theme_switch_follows_the_page() {
    let dapp = fresh_page();
    let switch = dapp.theme_switch("Dark mode");
    let input: &HtmlInputElement = switch.control().unchecked_ref();

    dapp.set_theme(Theme::Dark);
    assert!(switch.get());
    assert!(input.checked());
    dapp.set_theme(Theme::Light);
    assert!(!switch.get());
    assert!(!input.checked());
    assert_eq!(storage().get_item(KEY).unwrap(), None);

    dapp.set_theme(Theme::System);
}

#[wasm_bindgen_test]
fn test_theme_names_read_well_as_options() {
    let dapp = fresh_page();
    let choice = dapp.radio("Theme", &[Theme::System, Theme::Light, Theme::Dark]);
    let labels = choice.get_element().text_content().unwrap();
    assert!(labels.contains("System") && labels.contains("Light") && labels.contains("Dark"));

    dapp.set_theme(choice.value());
    choice.set(Theme::Dark);
    assert_eq!(data_theme().as_deref(), Some("dark"));
    dapp.set_theme(Theme::System);
}

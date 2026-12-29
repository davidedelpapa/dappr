//! The button of [`Dapp::copy_button`](crate::app::Dapp::copy_button): it
//! puts a text on the clipboard, and says so.
use crate::communication::signals::Signal;
use crate::components::button::Button;
use crate::framework::dom::{create_element, document};
use crate::framework::timer::Timer;
use crate::framework::traits::Component;
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{HtmlDocument, HtmlElement, HtmlTextAreaElement};

/// How long the button says what came of it, in milliseconds.
const SAID_FOR: u32 = 2000;

/// A button showing `label` that copies the current value of `text`.
pub(crate) fn copy_button(label: &Signal<String>, text: Signal<String>) -> Button {
    // What the last press came to, until the label comes back.
    let said: Signal<Option<&'static str>> = Signal::new(None);
    let button = Button::new(
        label
            .zip(&said)
            .map(|(label, said)| said.map_or_else(|| label.clone(), str::to_string)),
    );
    // A screen reader hears "Copied!" too.
    button.set_attribute("aria-live", "polite");

    let back: Rc<RefCell<Option<Timer>>> = Rc::default();
    button.pressed(move || {
        let text = text.get();
        // Asked for now, while the browser still counts it as part of the
        // press: some refuse the clipboard otherwise.
        let writing = web_sys::window()
            .map(|window| window.navigator().clipboard())
            // Only pages on https (or this computer) have a clipboard.
            .filter(|clipboard| !clipboard.is_undefined())
            .map(|clipboard| clipboard.write_text(&text));
        let (said, back) = (said.clone(), Rc::clone(&back));
        spawn_local(async move {
            let copied = match writing {
                Some(writing) => JsFuture::from(writing).await.is_ok(),
                None => false,
            };
            let copied = copied || copy_a_selection(&text);
            said.set(Some(if copied { "Copied!" } else { "Couldn't copy" }));
            // Another press meanwhile starts the wait over.
            *back.borrow_mut() = Some(Timer::after(SAID_FOR, move || said.set(None)));
        });
    });
    button
}

/// Copies `text` the older way, by selecting it on the page: for a page
/// without https, or in a frame that may not use the clipboard. Returns
/// whether it worked.
fn copy_a_selection(text: &str) -> bool {
    let document = document();
    let Some(body) = document.body() else {
        return false;
    };
    let focused = document
        .active_element()
        .and_then(|el| el.dyn_into::<HtmlElement>().ok());

    let area: HtmlTextAreaElement = create_element("textarea").unchecked_into();
    area.set_value(text);
    // Out of sight, without moving the page.
    let _ = area.set_attribute("style", "position: fixed; top: 0; opacity: 0");
    let _ = body.append_child(&area);
    area.select();
    let copied = document
        .dyn_ref::<HtmlDocument>()
        .is_some_and(|document| document.exec_command("copy").unwrap_or(false));
    area.remove();
    if let Some(focused) = focused {
        let _ = focused.focus();
    }
    copied
}

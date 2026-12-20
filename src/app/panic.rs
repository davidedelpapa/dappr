//! What a panic looks like in the browser.
//!
//! Without a hook, a panic in a wasm app shows only `RuntimeError:
//! unreachable` in the console, and the page stays as it was when the app
//! stopped, with no sign that anything went wrong. `#[dappr::main]` installs
//! the hook below before the app function runs, so a panic, then or later in
//! a callback, is written to the console with its message and place, and
//! shown on the page as an error notice.
use std::cell::Cell;
use std::panic::PanicHookInfo;
use wasm_bindgen::JsCast;

thread_local! {
    /// Whether the page already shows a panic: after the first, the app is
    /// stopped, and one notice says so.
    static SHOWN: Cell<bool> = const { Cell::new(false) };
}

/// Sends every panic to the console and the page from now on. It replaces
/// any hook set before; an app that sets its own afterwards replaces this one.
pub(crate) fn install() {
    std::panic::set_hook(Box::new(|info| report(&describe(info))));
}

/// The panic's message and where it happened:
/// `index out of bounds (src/lib.rs:12:5)`.
pub(crate) fn describe(info: &PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("the app panicked");
    match info.location() {
        Some(at) => with_location(message, at.file(), at.line(), at.column()),
        None => message.to_string(),
    }
}

fn with_location(message: &str, file: &str, line: u32, column: u32) -> String {
    format!("{message} ({file}:{line}:{column})")
}

/// Writes the panic to the console as an `Error`, so the browser adds the
/// stack, and once to the page. Nothing here may panic itself: a panic
/// inside the hook would abort before anything is shown.
pub(crate) fn report(description: &str) {
    let error = js_sys::Error::new(&format!("The app panicked: {description}"));
    web_sys::console::error_1(&error);
    if !SHOWN.with(|shown| shown.replace(true)) {
        show_on_page(description);
    }
}

/// An error notice at the end of the page, built from the DOM alone: the
/// hook can run while the app's own state is borrowed, and must not touch it.
fn show_on_page(description: &str) -> Option<()> {
    use crate::DAPPR_STYLE as css;
    let document = web_sys::window()?.document()?;
    let root = document.get_element_by_id("dapp")?;
    let notice = document
        .create_element("div")
        .ok()?
        .dyn_into::<web_sys::HtmlElement>()
        .ok()?;
    notice.set_class_name(&format!(
        "{} {}",
        css::dappr_notice,
        css::dappr_notice_error
    ));
    notice.set_attribute("role", "alert").ok()?;
    notice.set_text_content(Some(&format!(
        "The app stopped because of a bug: {description}"
    )));
    root.append_child(&notice).ok()?;
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        static SEEN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    #[test]
    fn a_panic_is_described_by_its_message_and_place() {
        // Other tests' panics may reach this hook while it is set; they are
        // kept on their own threads' lists, not this one.
        std::panic::set_hook(Box::new(|info| {
            SEEN.with(|seen| seen.borrow_mut().push(describe(info)));
        }));
        let line = line!() + 1;
        let fixed = std::panic::catch_unwind(|| panic!("a fixed message"));
        let written = std::panic::catch_unwind(|| panic!("row {} of {}", 3, 10));
        let _ = std::panic::take_hook();
        assert!(fixed.is_err() && written.is_err());

        let seen = SEEN.with(|seen| seen.take());
        let at = |line: u32| format!("({}:{line}:", file!());
        assert_eq!(seen.len(), 2);
        assert!(seen[0].starts_with("a fixed message "), "{}", seen[0]);
        assert!(seen[0].contains(&at(line)), "{}", seen[0]);
        assert!(seen[1].starts_with("row 3 of 10 "), "{}", seen[1]);
        assert!(seen[1].contains(&at(line + 1)), "{}", seen[1]);
    }
}

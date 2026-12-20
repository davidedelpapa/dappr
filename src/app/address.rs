//! The page's address as app state: `?crate=serde` in a link opens the app
//! on that crate, and picking another crate changes the address, so the link
//! a visitor copies opens the app as they see it.
//!
//! | Method | Does |
//! |---|---|
//! | [`query_param`](Dapp::query_param) | one parameter of the address, as a `Signal<String>`, both ways |
//! | [`in_address`](crate::components::field::Field::in_address) | keeps an input's value in the address |
//! | [`tabs_in_address`](Dapp::tabs_in_address) | keeps the tab shown in the address |
//!
//! The address changes in place (`history.replaceState`): no reload, and no
//! entry in the browser's history for each change. The one exception is a
//! tab the viewer picks, which is a step that Back undoes.
use crate::app::Dapp;
use crate::communication::signals::Signal;
use std::cell::RefCell;
use std::collections::HashMap;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;

thread_local! {
    /// One Signal per parameter name, so every caller sees the same value.
    static PARAMS: RefCell<HashMap<String, Signal<String>>> = RefCell::new(HashMap::new());
}

/// Parameters of the address
impl Dapp {
    /// The parameter `name` of the page's address, `?name=value`, as a
    /// `Signal<String>`: `""` while the address has none. It goes both ways.
    /// Setting the Signal changes the address, and `""` removes the
    /// parameter.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// // Opened as /app/?crate=serde
    /// let name = dapp.query_param("crate");
    /// dapp.text(live!("Showing {}", name)); // "Showing serde"
    /// name.set("tokio".to_string()); // the address is now /app/?crate=tokio
    /// ```
    ///
    /// To keep an input in the address, [`in_address`] is one line:
    /// `dapp.text_input("Crate").in_address("crate")`.
    ///
    /// Every call with the same `name` gives the same Signal. It follows the
    /// browser's Back and Forward buttons too.
    ///
    /// [`in_address`]: crate::components::field::Field::in_address
    pub fn query_param(&self, name: &str) -> Signal<String> {
        param(name)
    }
}

/// The Signal for the parameter `name`, made the first time it is asked for.
pub(crate) fn param(name: &str) -> Signal<String> {
    if let Some(signal) = PARAMS.with(|params| params.borrow().get(name).cloned()) {
        return signal;
    }
    follow_back_and_forward();
    let signal = Signal::new(read(name));
    let key = name.to_string();
    // The registry keeps the Signal, and so this subscription, for the life
    // of the page.
    signal
        .subscribe(move |value| write(&key, value, Step::Replace))
        .detach();
    PARAMS.with(|params| params.borrow_mut().insert(name.to_string(), signal.clone()));
    signal
}

/// Sets the parameter `name` as a new step in the browser's history, so that
/// Back returns to the value before. For a change the viewer makes by a
/// click, such as picking a tab; [`param`]'s Signal replaces the current step
/// instead, which suits values typed a letter at a time.
pub(crate) fn push(name: &str, value: &str) {
    let signal = param(name);
    if signal.get() == value {
        return;
    }
    write(name, value, Step::Push);
    // The address already says `value`, so the Signal's own write does nothing.
    signal.set(value.to_string());
}

/// How a change reaches the browser's history.
#[derive(Clone, Copy)]
enum Step {
    /// Rewrites the current entry: Back skips the change.
    Replace,
    /// Adds an entry: Back undoes the change.
    Push,
}

/// The value of `name` in the current address, or `""`.
fn read(name: &str) -> String {
    current_url()
        .and_then(|url| url.search_params().get(name))
        .unwrap_or_default()
}

/// Puts `name=value` in the address, or takes `name` out for `""`, if that
/// changes it.
fn write(name: &str, value: &str, step: Step) {
    let Some(url) = current_url() else {
        return;
    };
    let params = url.search_params();
    if params.get(name).unwrap_or_default() == value {
        return;
    }
    if value.is_empty() {
        params.delete(name);
    } else {
        params.set(name, value);
    }
    // Lists read better with their commas as they are, `?crates=serde,tokio`
    // rather than `serde%2Ctokio`; a comma means nothing special in a query,
    // so both read back the same.
    url.set_search(&String::from(params.to_string()).replace("%2C", ","));
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Ok(history) = window.history() {
        let (state, href) = (&wasm_bindgen::JsValue::NULL, Some(url.href()));
        let _ = match step {
            Step::Replace => history.replace_state_with_url(state, "", href.as_deref()),
            Step::Push => history.push_state_with_url(state, "", href.as_deref()),
        };
    }
}

fn current_url() -> Option<web_sys::Url> {
    let href = web_sys::window()?.location().href().ok()?;
    web_sys::Url::new(&href).ok()
}

/// Back and Forward change the address without the app: read every known
/// parameter again then. Set up once per page.
fn follow_back_and_forward() {
    thread_local! {
        static LISTENING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }
    if LISTENING.with(|listening| listening.replace(true)) {
        return;
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let on_pop = Closure::<dyn FnMut()>::new(|| {
        let params: Vec<(String, Signal<String>)> = PARAMS.with(|params| {
            params
                .borrow()
                .iter()
                .map(|(name, signal)| (name.clone(), signal.clone()))
                .collect()
        });
        for (name, signal) in params {
            let value = read(&name);
            if signal.get() != value {
                signal.set(value);
            }
        }
    });
    let _ = window.add_event_listener_with_callback("popstate", on_pop.as_ref().unchecked_ref());
    // The page's one listener, for as long as the page lives.
    on_pop.forget();
}

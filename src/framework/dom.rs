use crate::communication::subscription::Subscription;
use std::cell::RefCell;
use std::collections::HashSet;
use wasm_bindgen::prelude::*;
use web_sys::{Document, HtmlElement, Window};

/// Get the global window object
pub fn window() -> Window {
    web_sys::window().expect("No global window exists")
}

/// Get the document object from the window
pub fn document() -> Document {
    window()
        .document()
        .expect("Should have a document on the window")
}

/// Get the body element from the document
#[allow(dead_code)]
pub fn body() -> HtmlElement {
    document().body().expect("Should have a body tag")
}

/// Create a new element with the given tag
pub fn create_element(tag: &str) -> HtmlElement {
    document()
        .create_element(tag)
        .expect("Failed to create element")
        .dyn_into::<HtmlElement>()
        .expect("Failed to convert to HtmlElement")
}

/// Append the given element to the body
pub fn append_to_body(element: &HtmlElement) {
    document()
        .body()
        .expect("Document should have a body")
        .append_child(element)
        .expect("Failed to append to body");
}

/// The `id` of the `<style>` element holding Dappr's baseline stylesheet.
pub const BASE_STYLE_ID: &str = "dappr-base-style";

thread_local! {
    /// Stylesheets already added through [`inject_style`], so that calling it
    /// again with the same CSS (e.g. from a function that builds a component
    /// many times) adds nothing.
    static INJECTED_STYLES: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

fn head() -> web_sys::HtmlHeadElement {
    document().head().expect("Document should have a head")
}

/// Puts the baseline stylesheet in a `<style>` element at the very start of
/// `<head>`, once per document.
///
/// Being first means anything else on the page -- a stylesheet linked from
/// `index.html`, or CSS added with [`inject_style`] -- comes later in the
/// cascade and can override it.
pub fn inject_base_style(css: &str) {
    if document().get_element_by_id(BASE_STYLE_ID).is_some() {
        return;
    }
    let style = create_element("style");
    style.set_id(BASE_STYLE_ID);
    style.set_text_content(Some(css));
    let head = head();
    head.insert_before(&style, head.first_child().as_ref())
        .expect("Failed to add the base style to head");
}

/// Appends `css` to `<head>` in its own `<style>` element. Adding the same
/// CSS a second time does nothing.
pub fn inject_style(css: &str) {
    let is_new = INJECTED_STYLES.with(|seen| seen.borrow_mut().insert(css.to_string()));
    if !is_new {
        return;
    }
    let style = create_element("style");
    style.set_text_content(Some(css));
    head()
        .append_child(&style)
        .expect("Failed to add a style to head");
}

/// Calls `callback` every time `event` fires on `element`, until the
/// returned [`Subscription`] is dropped. Usually you hand that straight to
/// [`bind`], so the listener lasts while the element is on the page.
#[must_use = "dropping the returned Subscription immediately removes the listener"]
pub fn on(
    element: &HtmlElement,
    event: &str,
    callback: impl FnMut(web_sys::Event) + 'static,
) -> Subscription {
    let closure = Closure::<dyn FnMut(web_sys::Event)>::new(callback);
    element
        .add_event_listener_with_callback(event, closure.as_ref().unchecked_ref())
        .unwrap_or_else(|_| panic!("Cannot add the event listener of type: {event}"));
    let (element, event) = (element.clone(), event.to_string());
    // Owns `closure`, which must stay alive for as long as the listener is
    // attached, and is freed with it.
    Subscription::new_owning(move || {
        let _ =
            element.remove_event_listener_with_callback(&event, closure.as_ref().unchecked_ref());
    })
}

// ---- Lifetimes: things that last while an element is on the page ------------

/// One element and what is tied to it.
struct Bound {
    element: web_sys::Element,
    /// What is tied to the element. A keyed one (see [`bind_keyed`]) is
    /// replaced by the next one with the same key.
    subscriptions: Vec<(Option<&'static str>, Subscription)>,
    /// Whether the element has been seen on the page. Until it has, not
    /// being on the page only means "not added yet".
    seen_on_page: bool,
    /// Debug builds: when the element got its first binding, in
    /// milliseconds since the epoch.
    #[cfg(debug_assertions)]
    bound_at: f64,
    /// Debug builds: whether the console has been told it was never shown.
    #[cfg(debug_assertions)]
    warned: bool,
}

thread_local! {
    static BOUND: RefCell<Vec<Bound>> = const { RefCell::new(Vec::new()) };
    static WATCHING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Debug builds: whether a check for elements never shown is pending.
    #[cfg(debug_assertions)]
    static CHECK_PENDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Makes `subscription` last for as long as `element` is on the page.
///
/// This is how components stay reactive without leaking. A component's
/// link to a Signal, and its event listeners, are bound to its element:
/// they work while the element is shown and end when it is removed --
/// through [`Component::unmount`](crate::framework::traits::Component::unmount),
/// by a container being cleared, or by any other code taking the element
/// out of the page. Ending them frees what they held, including Signals
/// derived just for that component.
///
/// An element that is taken out and put back within the same turn of the
/// event loop (moved, in other words) keeps its bindings.
pub fn bind(element: &HtmlElement, subscription: Subscription) {
    add_binding(element, None, subscription);
}

/// Like [`bind`], but at most one binding per `key` on each element: a new
/// one with the same key replaces the old one, which ends.
///
/// Setters that can follow a Signal use it, so the last call wins:
/// `.visible(a).visible(b)` follows `b` only, with no two subscriptions
/// fighting over the element.
pub fn bind_keyed(element: &HtmlElement, key: &'static str, subscription: Subscription) {
    add_binding(element, Some(key), subscription);
}

fn add_binding(element: &HtmlElement, key: Option<&'static str>, subscription: Subscription) {
    watch_for_removals();
    // Handed back rather than dropped here, so that ending it -- which runs
    // code -- never happens while the list is borrowed.
    let replaced = BOUND.with(|bound| {
        let mut bound = bound.borrow_mut();
        let element: &web_sys::Element = element;
        match bound.iter_mut().find(|entry| entry.element == *element) {
            Some(entry) => {
                let same_key = key.and_then(|key| {
                    entry
                        .subscriptions
                        .iter_mut()
                        .find(|(existing, _)| *existing == Some(key))
                });
                match same_key {
                    Some((_, old)) => Some(std::mem::replace(old, subscription)),
                    None => {
                        entry.subscriptions.push((key, subscription));
                        None
                    }
                }
            }
            None => {
                bound.push(Bound {
                    element: element.clone(),
                    subscriptions: vec![(key, subscription)],
                    seen_on_page: element.is_connected(),
                    #[cfg(debug_assertions)]
                    bound_at: js_sys::Date::now(),
                    #[cfg(debug_assertions)]
                    warned: false,
                });
                None
            }
        }
    });
    drop(replaced);
    #[cfg(debug_assertions)]
    if !element.is_connected() {
        check_unseen_later();
    }
}

/// Ends the binding with this key on `element`, if there is one. An
/// element left with no bindings is forgotten.
fn unbind_keyed(element: &HtmlElement, key: &'static str) {
    let removed = BOUND.with(|bound| {
        let mut bound = bound.borrow_mut();
        let element: &web_sys::Element = element;
        let at = bound.iter().position(|entry| entry.element == *element)?;
        let entry = &mut bound[at];
        let index = entry
            .subscriptions
            .iter()
            .position(|(existing, _)| *existing == Some(key))?;
        let subscription = entry.subscriptions.swap_remove(index);
        let emptied = entry
            .subscriptions
            .is_empty()
            .then(|| bound.swap_remove(at));
        Some((subscription, emptied))
    });
    // Ended here, outside the borrow; see `add_binding`.
    drop(removed);
}

/// Makes `element` follow `source`, now and whenever it changes, by calling
/// `apply` with the value; for as long as the element is on the page.
///
/// Keyed like [`bind_keyed`]: a later call with the same key takes over. A
/// Signal nothing else can change (a plain value passed in) is applied
/// once, with nothing bound.
pub(crate) fn follow<T: Clone + 'static>(
    element: &HtmlElement,
    key: &'static str,
    source: crate::communication::signals::Signal<T>,
    apply: impl Fn(&T) + 'static,
) {
    apply(&source.get());
    if source.is_fixed() {
        unbind_keyed(element, key);
    } else {
        bind_keyed(element, key, source.subscribe(move |value| apply(value)));
    }
}

/// Sets or removes a boolean attribute (`hidden`, `disabled`, ...).
pub(crate) fn toggle_attribute(element: &web_sys::Element, name: &str, on: bool) {
    let done = if on {
        element.set_attribute(name, "")
    } else {
        element.remove_attribute(name)
    };
    done.unwrap_or_else(|_| panic!("Cannot change the attribute: {name}"));
}

/// Ends everything bound to `element` and to the elements inside it, now.
/// Called when a component is unmounted or a container cleared.
pub fn release(element: &web_sys::Element) {
    let released =
        take_bound(|entry| *element == entry.element || element.contains(Some(&entry.element)));
    drop(released);
}

/// How many elements currently have something bound to them. For tests.
pub fn bound_count() -> usize {
    BOUND.with(|bound| bound.borrow().len())
}

/// Removes and returns the entries matching `gone`. They are handed back
/// rather than dropped here, so that ending them -- which runs code -- never
/// happens while the list is borrowed.
fn take_bound(mut gone: impl FnMut(&mut Bound) -> bool) -> Vec<Bound> {
    BOUND.with(|bound| {
        let mut bound = bound.borrow_mut();
        let mut released = Vec::new();
        let mut index = 0;
        while index < bound.len() {
            if gone(&mut bound[index]) {
                released.push(bound.swap_remove(index));
            } else {
                index += 1;
            }
        }
        released
    })
}

/// Ends the bindings of every element that was on the page and no longer is.
fn sweep() {
    let released = take_bound(|entry| {
        if entry.element.is_connected() {
            entry.seen_on_page = true;
            false
        } else {
            entry.seen_on_page
        }
    });
    drop(released);
}

/// Debug builds: how long an element may hold bindings without having been
/// on the page before the console says so. Components are normally added
/// in the same turn they are built.
#[cfg(debug_assertions)]
const UNSEEN_WARNING_MS: f64 = 10_000.0;

/// Debug builds: warns, once each, about elements that have held bindings
/// for `older_than_ms` without ever being on the page. Their bindings last
/// until they are shown or unmounted, so a component built and then
/// forgotten keeps its links to signals for the life of the page.
///
/// Returns how many were reported now, and whether others not yet on the
/// page are too recent to report.
#[cfg(debug_assertions)]
#[doc(hidden)]
pub fn warn_unseen(older_than_ms: f64) -> (usize, bool) {
    let now = js_sys::Date::now();
    let mut recent = false;
    let mut unseen = Vec::new();
    BOUND.with(|bound| {
        for entry in bound.borrow_mut().iter_mut() {
            if entry.seen_on_page || entry.warned {
                continue;
            }
            if entry.element.is_connected() {
                entry.seen_on_page = true;
            } else if now - entry.bound_at >= older_than_ms {
                entry.warned = true;
                unseen.push((entry.element.clone(), now - entry.bound_at));
            } else {
                recent = true;
            }
        }
    });
    for (element, age) in &unseen {
        let message = format!(
            "dappr: a component built {:.0} s ago has never been on the page, \
             but still follows signals or events, and keeps what they hold. \
             If it will not be shown, call unmount() on it to let it go.",
            age / 1000.0
        );
        web_sys::console::warn_2(&message.into(), element);
    }
    (unseen.len(), recent)
}

/// Debug builds: runs [`warn_unseen`] once the newest element not yet on
/// the page could be reported, with at most one check pending.
#[cfg(debug_assertions)]
fn check_unseen_later() {
    if CHECK_PENDING.with(|pending| pending.replace(true)) {
        return;
    }
    let check = Closure::once_into_js(|| {
        CHECK_PENDING.with(|pending| pending.set(false));
        let (_, recent) = warn_unseen(UNSEEN_WARNING_MS);
        if recent {
            check_unseen_later();
        }
    });
    // A little after the limit, so an element bound just now is old enough.
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(
        check.unchecked_ref(),
        UNSEEN_WARNING_MS as i32 + 250,
    );
}

/// Starts (once) watching the document for elements being added or
/// removed, so bindings follow what is actually on the page whoever
/// changes it.
fn watch_for_removals() {
    if WATCHING.with(|watching| watching.replace(true)) {
        return;
    }
    // The browser calls this after the change, once the code that made it
    // has finished -- so an element merely being moved is back in place.
    let on_change = Closure::<dyn FnMut()>::new(sweep);
    let Ok(observer) = web_sys::MutationObserver::new(on_change.as_ref().unchecked_ref()) else {
        return;
    };
    let options = web_sys::MutationObserverInit::new();
    options.set_child_list(true);
    options.set_subtree(true);
    if let Some(root) = document().document_element() {
        let _ = observer.observe_with_options(&root, &options);
    }
    // One observer for the whole life of the page.
    on_change.forget();
    std::mem::forget(observer);
}

//! ## LoadStatus: what is happening with data being loaded
use crate::communication::signals::Signal;
use crate::data::load::Loadable;
use crate::framework::dom;
use crate::framework::traits::Component;
use web_sys::HtmlElement;

/// A line that tells the user about a [`Loadable`]: a spinner and
/// "Loading..." while it loads, an error notice with the reason if it failed,
/// and nothing at all (it is hidden) otherwise.
///
/// The failure looks and is announced like
/// [`dapp.error`](crate::app::Dapp::error): the same box and icon, and a
/// screen reader reads it out at once. "Loading..." is announced when the
/// reader is idle.
#[derive(Clone)]
pub struct LoadStatus {
    el: HtmlElement,
}

impl LoadStatus {
    /// A status line following `source`.
    #[doc(hidden)]
    pub fn new<T: Clone + 'static>(source: &Signal<Loadable<T>>) -> Self {
        let el = dom::create_element("p");
        el.set_class_name(crate::DAPPR_STYLE::dappr_load_status);

        show(&el, &source.get());
        let el_in = el.clone();
        dom::bind(&el, source.subscribe(move |state| show(&el_in, state)));
        LoadStatus { el }
    }
}

crate::framework::traits::debug_as_component!(LoadStatus);

impl Component for LoadStatus {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

fn show<T>(el: &HtmlElement, state: &Loadable<T>) {
    let (text, busy, failed) = match state {
        Loadable::Loading => (Some("Loading\u{2026}".to_string()), true, false),
        Loadable::Failed(message) => (
            Some(format!("Could not load the data: {message}")),
            false,
            true,
        ),
        Loadable::Idle | Loadable::Ready(_) => (None, false, false),
    };
    use crate::DAPPR_STYLE as css;
    // A failure is an error notice. The role is set before the text, so a
    // screen reader hears the failure at once ("alert") and "Loading..."
    // when it is idle ("status").
    let classes = el.class_list();
    let _ = classes.toggle_with_force(css::dappr_notice, failed);
    let _ = classes.toggle_with_force(css::dappr_notice_error, failed);
    let _ = el.set_attribute("role", if failed { "alert" } else { "status" });
    el.set_hidden(text.is_none());
    el.set_text_content(text.as_deref());
    // Pico draws a spinner on anything with aria-busy="true".
    let _ = el.set_attribute("aria-busy", if busy { "true" } else { "false" });
}

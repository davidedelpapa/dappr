use crate::communication::IntoSignal;
use crate::communication::dispatcher::Dispatcher;
use crate::communication::signals::Signal;
use crate::framework::dom;
use crate::framework::traits::Component;
use web_sys::HtmlElement;

/// A button to press: run code on each press, or follow how many times it
/// has been pressed.
///
/// - [`pressed`](Button::pressed) runs a callback on every press.
/// - [`clicks`](Button::clicks) is a `Signal<u32>` counting the presses, for
///   text and other components to follow.
///
/// # Example
/// ```no_run
/// use dappr::prelude::*;
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) {
///     let add = dapp.button("Add one");
///     text!("Pressed {} times", add.clicks());
///
///     // A callback runs on every press, and can add to the page.
///     add.pressed(|| {
///         text!("Pressed!"); // a new line each time
///     });
/// }
/// ```
///
/// A clone is another handle to the same button: it shares the callbacks
/// and the count.
#[derive(Clone)]
pub struct Button {
    el: HtmlElement,
    dsp: Dispatcher,
    clicks: Signal<u32>,
}
impl Button {
    /// A button showing `label`. [`Dapp::button`](crate::app::Dapp::button)
    /// makes one and adds it to the page.
    #[doc(hidden)]
    pub fn new(label: impl IntoSignal<String>) -> Self {
        let el = dom::create_element("button");
        // The same link as `bind_text`, so calling that later replaces it.
        let target = el.clone();
        dom::follow(&el, "text", label.into_signal(), move |label| {
            target.set_text_content(Some(label))
        });
        let button = Button {
            el,
            dsp: Dispatcher::new(),
            clicks: Signal::new(0),
        };

        let dispatcher = button.dsp.clone();
        let clicks = button.clicks.clone();
        // The listener lasts while the button is on the page. The count goes
        // up first, so the callbacks see the new one.
        dom::bind(
            &button.el,
            button.add_event_listener("click", move |_event| {
                clicks.set(clicks.get().saturating_add(1));
                dispatcher.dispatch();
            }),
        );

        button
    }
    /// Disables the button while `disabled` is `true`, and enables it while
    /// it is `false`. Give a Signal of `bool` to follow it. A disabled
    /// button cannot be pressed. Chainable.
    ///
    /// Calling it (or [`set_disabled`](Button::set_disabled)) again replaces
    /// the previous condition.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let agree = dapp.checkbox("I agree to the terms", false);
    /// let send = dapp.button("Send").disabled(agree.value().map(|ok| !ok));
    /// ```
    pub fn disabled(self, disabled: impl IntoSignal<bool>) -> Self {
        self.set_disabled(disabled);
        self
    }

    /// Disables or enables the button, e.g. from a callback: the same as
    /// [`disabled`](Button::disabled), without taking the button.
    pub fn set_disabled(&self, disabled: impl IntoSignal<bool>) {
        let el = self.el.clone();
        dom::follow(&self.el, "disabled", disabled.into_signal(), move |off| {
            dom::toggle_attribute(&el, "disabled", *off)
        });
    }

    /// Runs `callback` on every press.
    ///
    /// Call it more than once and every callback runs, in the order they
    /// were added. A callback may do anything: change Signals, add or remove
    /// components, even call `pressed` again. It stays for the button's
    /// whole life, and is freed with the button once it has been removed
    /// from the page.
    pub fn pressed(&self, callback: impl Fn() + 'static) {
        self.dsp.subscribe(callback).detach();
    }

    /// How many times the button has been pressed, from 0: a Signal to
    /// follow.
    ///
    /// The count goes up before the [`pressed`](Button::pressed) callbacks
    /// run, so they see the new one. A disabled button cannot be pressed, so
    /// it does not count. Set the Signal to start again: `clicks().set(0)`.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let add = dapp.button("Add one");
    /// dapp.text(live!("Pressed {} times", add.clicks()));
    ///
    /// // Whether it has been pressed at all:
    /// let started = add.clicks().map(|count| *count > 0);
    /// dapp.info("Off you go!").visible(started);
    ///
    /// // Back to 0 from another button:
    /// let presses = add.clicks();
    /// dapp.button("Reset").pressed(move || presses.set(0));
    /// ```
    pub fn clicks(&self) -> Signal<u32> {
        self.clicks.clone()
    }
}

crate::framework::traits::debug_as_component!(Button);

impl Component for Button {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

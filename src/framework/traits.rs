#![allow(dead_code)]
use crate::communication::subscription::Subscription;
use crate::communication::IntoSignal;
use crate::framework::dom;
use crate::framework::event::Event;
use std::fmt;
use web_sys::HtmlElement;

/// An element as `{:?}` shows it: `<button id="go" class="secondary">`.
pub(crate) struct ElementSummary<'a>(pub(crate) &'a HtmlElement);

impl fmt::Debug for ElementSummary<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let element = self.0;
        write!(f, "<{}", element.tag_name().to_lowercase())?;
        let id = element.id();
        if !id.is_empty() {
            write!(f, " id={id:?}")?;
        }
        let class = element.class_name();
        if !class.is_empty() {
            write!(f, " class={class:?}")?;
        }
        f.write_str(">")
    }
}

/// `Debug` for a component: its type and its element, such as
/// `Button { element: <button id="go"> }`.
macro_rules! debug_as_component {
    ($name:ident) => {
        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_struct(stringify!($name))
                    .field(
                        "element",
                        &$crate::framework::traits::ElementSummary(
                            $crate::framework::traits::Component::element(self),
                        ),
                    )
                    .finish()
            }
        }
    };
}
pub(crate) use debug_as_component;

/// What every component on the page can do: its element, id, classes and
/// attributes, events, showing and hiding, text, and removal.
///
/// A component is a handle to its element, as a
/// [`Signal`](crate::communication::signals::Signal) is a handle to its
/// value: cloning one gives another handle to the same component, not a
/// copy. Clone it to use it in a callback and keep using it outside;
/// [`clone!`](crate::clone) does that for you.
/// Dropping a handle leaves the component on the page;
/// [`unmount`](Component::unmount), through any handle, removes it.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let log = dapp.container();
/// let add = dapp.button("Add a line");
///
/// add.pressed(clone!(log => move || {    // a clone: the same container
///     log.text("Another line");
/// }));
/// log.add_class("log"); // still usable here
/// ```
pub trait Component {
    /// The component's HTML element.
    fn element(&self) -> &HtmlElement;

    /// Sets the element's `id`, for CSS, links to `#id`, or tests.
    fn set_id(&self, id: &str) {
        self.element().set_id(id);
    }

    /// Adds a CSS class to the element
    fn add_class(&self, class_name: &str) {
        self.element()
            .class_list()
            .add_1(class_name)
            .unwrap_or_else(|_| panic!("Cannot add the class: {}", class_name));
    }

    /// Removes a CSS class from the element
    fn remove_class(&self, class_name: &str) {
        self.element()
            .class_list()
            .remove_1(class_name)
            .unwrap_or_else(|_| panic!("Cannot remove the class: {}", class_name));
    }

    /// Sets an attribute on the element
    fn set_attribute(&self, name: &str, value: &str) {
        self.element()
            .set_attribute(name, value)
            .unwrap_or_else(|_| panic!("Cannot set the attribute: {} = {}", name, value));
    }

    /// Gets the value of an attribute from the element
    fn get_attribute(&self, name: &str) -> Option<String> {
        self.element().get_attribute(name)
    }

    /// Calls `callback` every time the event `event_type` happens on the
    /// component: `"click"`, `"keydown"`, `"pointermove"`, `"input"` or any
    /// other the browser knows. The callback gets an [`Event`], which tells
    /// which key, which mouse button, where the pointer was, and what a
    /// field holds.
    ///
    /// Returns a [`Subscription`]. Drop it to remove the listener, or call
    /// `.detach()` to keep it attached for the remainder of the program.
    ///
    /// ```rust
    /// # use dappr::prelude::*;
    /// # fn demo(dapp: &Dapp) {
    /// let spot = Signal::new(String::from("Click anywhere in the card."));
    /// let card = dapp.card_titled("Where?");
    /// card.add_event_listener("click", clone!(spot => move |event| {
    ///     if let (Some(x), Some(y)) = (event.x(), event.y()) {
    ///         spot.set(format!("{x:.0} px across, {y:.0} px down."));
    ///     }
    /// }))
    /// .detach();
    /// card.text(spot);
    /// # }
    /// ```
    #[must_use = "dropping the returned Subscription immediately removes the listener -- \
                  see Subscription's docs"]
    fn add_event_listener<F>(&self, event_type: &str, mut callback: F) -> Subscription
    where
        F: 'static + FnMut(Event),
    {
        let element = self.element().clone();
        // The Subscription owns the listener, which must stay alive for as
        // long as it is attached -- including after `.detach()`. (To tie a
        // listener to the component's time on the page instead, pass this
        // Subscription to `dom::bind`.)
        dom::on(self.element(), event_type, move |raw| {
            callback(Event::new(raw, element.clone()));
        })
    }

    /// Shows or hides the component: `true` shows it, `false` hides it. Give
    /// a Signal of `bool` to follow it. Chainable.
    ///
    /// A hidden component keeps its state (what was typed, what was drawn)
    /// and keeps following its own Signals, ready to be shown again. It
    /// takes no room on the page and is skipped by the keyboard and screen
    /// readers. A hidden [`sidebar`](crate::app::Dapp::sidebar) gives its
    /// width to the page, a hidden column its share to the other columns.
    ///
    /// Calling it again replaces the previous condition.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let details = dapp.switch("Show details", false);
    /// let more = dapp.container().visible(details.value());
    /// more.text("Only while the switch is on.");
    /// ```
    fn visible(self, visible: impl IntoSignal<bool>) -> Self
    where
        Self: Sized,
    {
        let element = self.element().clone();
        let target = element.clone();
        crate::framework::dom::follow(&element, "hidden", visible.into_signal(), move |shown| {
            crate::framework::dom::toggle_attribute(&target, "hidden", !*shown)
        });
        self
    }

    /// Puts the component in the middle of its row: its text, and the
    /// component itself when it is narrower than the row, as a button, an
    /// image or a drawing is.
    ///
    /// On a container, it centers everything in it, including what is added
    /// later: text, buttons, drawings, and whatever is narrower than the
    /// container, such as a card with a [`max_width`](Component::max_width).
    /// The container itself keeps its place and width, so a centered column
    /// stays as wide as the others. Table cells and the text typed in a
    /// field keep their own alignment.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.title("Crate Pulse").centered();
    /// dapp.button("Start").centered();
    ///
    /// let hero = dapp.container().centered();
    /// hero.text("The Rust ecosystem, live.");
    /// hero.button("Look up a crate");
    /// ```
    fn centered(self) -> Self
    where
        Self: Sized,
    {
        self.add_class(crate::DAPPR_STYLE::dappr_centered);
        self
    }

    /// Makes the component at most `rem` wide, in the middle of its row: a
    /// narrower column for a form, a login box, or text that reads better
    /// narrow. What is in it keeps its own alignment; add
    /// [`centered`](Component::centered) to center that too.
    ///
    /// The width is in rem, the height of the page's text: 16 pixels on a
    /// phone, up to 21 on a wide screen, as Pico scales the text with the
    /// window. A line of 32rem holds about 65 characters. On a screen
    /// narrower than that, the component takes the whole row as before.
    ///
    /// Calling it again replaces the previous width.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let login = dapp.card().max_width(24);
    /// login.text_input("Name");
    /// login.button("Sign in");
    /// ```
    fn max_width(self, rem: impl Into<f64>) -> Self
    where
        Self: Sized,
    {
        let width = format!("{}rem", rem.into());
        self.element()
            .style()
            .set_property("max-width", &width)
            .unwrap_or_else(|_| panic!("Cannot set the width: {width}"));
        self.add_class(crate::DAPPR_STYLE::dappr_narrow);
        self
    }

    /// Removes this component from the page, and ends what was tied to it.
    ///
    /// The element is taken out of the DOM, and everything bound to it or
    /// to elements inside it stops at once: links to Signals, event
    /// listeners, and Signals derived only for them. For a container, that
    /// covers everything in it.
    ///
    /// A [`Subscription`] you are holding yourself -- one returned by
    /// [`add_event_listener`](Component::add_event_listener), say -- is
    /// yours: it ends when you drop it.
    ///
    /// See `examples/lifecycle` for components being created and removed
    /// while the app runs.
    fn unmount(&self) {
        let element = self.element();
        element.remove();
        crate::framework::dom::release(element);
    }

    /// Makes the component's text a fixed text, or one that follows a
    /// Signal: the current value now, and each new one as it comes. It
    /// replaces everything inside the element.
    ///
    /// The link lasts while the component's element is on the page, and
    /// calling it again replaces it.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let button = dapp.button("Count");
    /// // A button's label is its text: here, how many times it was pressed.
    /// button.bind_text(live!("Clicked {} times", button.clicks()));
    /// ```
    fn bind_text(&self, text: impl IntoSignal<String>) {
        let target = self.element().clone();
        crate::framework::dom::follow(self.element(), "text", text.into_signal(), move |text| {
            target.set_text_content(Some(text))
        });
    }
}

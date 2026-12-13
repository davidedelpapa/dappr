//! The event a listener receives: [`Event`], and the [`MouseButton`] it
//! may be about.

use wasm_bindgen::JsCast;
use web_sys::{
    HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, KeyboardEvent,
    MouseEvent,
};

/// An event on the page, as a listener added with
/// [`add_event_listener`](crate::framework::traits::Component::add_event_listener)
/// receives it.
///
/// It answers the usual questions directly: which key, which mouse button,
/// where the pointer was, what a field holds now. An answer the event does
/// not carry is `None`, or `false` for the modifier keys: the
/// [`key`](Event::key) of a click is `None`. For anything else,
/// [`raw`](Event::raw) gives the browser's own event.
///
/// ```rust
/// # use dappr::prelude::*;
/// # fn demo(dapp: &Dapp) {
/// let pressed = Signal::new(String::from("nothing yet"));
/// let card = dapp.card_titled("Click here, then type");
/// card.set_attribute("tabindex", "0"); // so it can take the keyboard
///
/// card.add_event_listener("keydown", clone!(pressed => move |event| {
///     if let Some(key) = event.key() {
///         let ctrl = if event.ctrl() { "Ctrl + " } else { "" };
///         pressed.set(format!("{ctrl}{key}"));
///     }
/// }))
/// .detach();
///
/// card.text(live!("You pressed {}.", pressed));
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct Event {
    raw: web_sys::Event,
    /// The element listening, which [`x`](Event::x) and [`y`](Event::y)
    /// measure from.
    element: HtmlElement,
}

impl Event {
    /// The event `raw`, heard by a listener on `element`.
    pub(crate) fn new(raw: web_sys::Event, element: HtmlElement) -> Self {
        Self { raw, element }
    }

    /// The key pressed or released, as it reads with the user's keyboard
    /// layout: `"a"`, `"A"` with Shift, `"Enter"`, `"ArrowUp"`, `"Escape"`,
    /// `" "` for the space bar. `None` unless it is a keyboard event
    /// (`keydown`, `keyup`).
    pub fn key(&self) -> Option<String> {
        self.keyboard().map(KeyboardEvent::key)
    }

    /// The key's place on the keyboard, whatever the layout: `"KeyA"`,
    /// `"Digit1"`, `"Space"`, `"Enter"`. For a shortcut that should stay in
    /// the same place on every keyboard. `None` unless it is a keyboard
    /// event.
    pub fn code(&self) -> Option<String> {
        self.keyboard().map(KeyboardEvent::code)
    }

    /// Whether Ctrl was held. `false` for an event without keys to hold,
    /// such as `input`.
    pub fn ctrl(&self) -> bool {
        self.modifier(KeyboardEvent::ctrl_key, MouseEvent::ctrl_key)
    }

    /// Whether Shift was held. `false` for an event without keys to hold.
    pub fn shift(&self) -> bool {
        self.modifier(KeyboardEvent::shift_key, MouseEvent::shift_key)
    }

    /// Whether Alt (Option on a Mac) was held. `false` for an event without
    /// keys to hold.
    pub fn alt(&self) -> bool {
        self.modifier(KeyboardEvent::alt_key, MouseEvent::alt_key)
    }

    /// Whether Meta was held: ⌘ on a Mac, the Windows key on Windows.
    /// `false` for an event without keys to hold.
    pub fn meta(&self) -> bool {
        self.modifier(KeyboardEvent::meta_key, MouseEvent::meta_key)
    }

    /// How far the pointer was from the left edge of the component
    /// listening, in CSS pixels. `None` unless it is a mouse or pointer
    /// event (`click`, `mousemove`, `pointerdown` and the others).
    ///
    /// Read it in the listener: it measures from where the component is
    /// when you ask.
    pub fn x(&self) -> Option<f64> {
        let mouse = self.mouse()?;
        let left = self.element.get_bounding_client_rect().left();
        Some(f64::from(mouse.client_x()) - left)
    }

    /// How far the pointer was from the top edge of the component
    /// listening, in CSS pixels. `None` unless it is a mouse or pointer
    /// event. Like [`x`](Event::x), read it in the listener.
    pub fn y(&self) -> Option<f64> {
        let mouse = self.mouse()?;
        let top = self.element.get_bounding_client_rect().top();
        Some(f64::from(mouse.client_y()) - top)
    }

    /// The mouse button the event is about: the one pressed for
    /// `mousedown` and `pointerdown`, the one released for `mouseup`,
    /// `click` and `auxclick`. `None` unless it is a mouse or pointer event.
    /// For an event no button causes, such as `mousemove`, it reads
    /// [`Main`](MouseButton::Main).
    pub fn button(&self) -> Option<MouseButton> {
        self.mouse().map(|mouse| MouseButton::from_dom(mouse.button()))
    }

    /// What the field the event came from holds now: the text of an input
    /// or a text area, the chosen option of a select. For an `input` or
    /// `change` listener, on the field or on a container around it. `None`
    /// when the event did not come from a field.
    pub fn value(&self) -> Option<String> {
        let target = self.raw.target()?;
        if let Some(input) = target.dyn_ref::<HtmlInputElement>() {
            Some(input.value())
        } else if let Some(area) = target.dyn_ref::<HtmlTextAreaElement>() {
            Some(area.value())
        } else {
            target.dyn_ref::<HtmlSelectElement>().map(HtmlSelectElement::value)
        }
    }

    /// Stops what the browser would do next on its own: a link followed, a
    /// form sent, a key typed into a field, the page scrolled by an arrow
    /// key.
    pub fn prevent_default(&self) {
        self.raw.prevent_default();
    }

    /// Stops the event here, so the elements around this one do not hear
    /// it: a click on a button inside a card, handled by the button only.
    pub fn stop_propagation(&self) {
        self.raw.stop_propagation();
    }

    /// The browser's own event, for anything else. To read what only one
    /// kind of event has, cast it with `dyn_ref` (from
    /// `wasm_bindgen::JsCast`), with that type's feature turned on for
    /// `web-sys` in your dependencies: `event.raw().dyn_ref::<WheelEvent>()`.
    pub fn raw(&self) -> &web_sys::Event {
        &self.raw
    }

    fn keyboard(&self) -> Option<&KeyboardEvent> {
        self.raw.dyn_ref()
    }

    /// Pointer events are mouse events too.
    fn mouse(&self) -> Option<&MouseEvent> {
        self.raw.dyn_ref()
    }

    fn modifier(
        &self,
        keyboard: fn(&KeyboardEvent) -> bool,
        mouse: fn(&MouseEvent) -> bool,
    ) -> bool {
        if let Some(event) = self.keyboard() {
            keyboard(event)
        } else {
            self.mouse().is_some_and(mouse)
        }
    }
}

/// A mouse button, as [`Event::button`] gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    /// The main button: usually the left one, the right one on a mouse set
    /// up for the left hand. A tap on a touch screen too.
    Main,
    /// The middle button, or a press on the wheel.
    Middle,
    /// The secondary button, which usually opens the context menu.
    Secondary,
    /// The "back" button some mice have on the side.
    Back,
    /// The "forward" button some mice have on the side.
    Forward,
    /// Any other button, by the number the browser gives it.
    Other(i16),
}

impl MouseButton {
    /// From the browser's `MouseEvent.button` number.
    fn from_dom(button: i16) -> Self {
        match button {
            0 => Self::Main,
            1 => Self::Middle,
            2 => Self::Secondary,
            3 => Self::Back,
            4 => Self::Forward,
            other => Self::Other(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MouseButton;

    #[test]
    fn mouse_buttons_follow_the_browsers_numbers() {
        let buttons: Vec<_> = (0..6).map(MouseButton::from_dom).collect();
        assert_eq!(
            buttons,
            [
                MouseButton::Main,
                MouseButton::Middle,
                MouseButton::Secondary,
                MouseButton::Back,
                MouseButton::Forward,
                MouseButton::Other(5),
            ]
        );
    }
}

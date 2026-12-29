//! Light and dark: the page follows the viewer's system setting until the
//! app or the viewer picks one. The viewer picks with the button in the
//! [nav bar](Dapp::nav), which every app has, or with a
//! [`theme_switch`](Dapp::theme_switch) placed anywhere.
//!
//! | Method | Does |
//! |---|---|
//! | [`set_theme`](Dapp::set_theme) | shows the page light, dark, or as the system says; fixed or following a Signal |
//! | [`theme_switch`](Dapp::theme_switch) | a switch for the viewer, remembered on their next visit |
//! | [`dark_mode`](Dapp::dark_mode) | a `Signal<bool>`, `true` while the page is dark, for drawing in colours that suit it |
//!
//! Everything Dappr draws (text, inputs, tables, its own charts, notices)
//! changes with the theme by itself. `dark_mode` is for what the app draws
//! with colours of its own, such as a plotters chart.
use crate::app::Dapp;
use crate::communication::IntoSignal;
use crate::communication::signals::Signal;
use crate::components::button::Button;
use crate::components::field::Field;
use crate::framework::dom;
use crate::framework::traits::Component;
use std::cell::RefCell;
use std::fmt;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::HtmlElement;

/// How the page is shown: light, dark, or as the viewer's system says.
///
/// It implements `Display` ("System", "Light", "Dark"), so it can be the
/// options of a [`select`](Dapp::select) or a [`radio`](Dapp::radio):
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let theme = dapp.radio("Theme", &[Theme::System, Theme::Light, Theme::Dark]);
/// dapp.set_theme(theme.value());
/// ```
///
/// More themes may be added in a minor release, so a `match` on it needs a
/// `_` arm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Theme {
    /// Follow the viewer's system setting, and its changes. The default.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Theme::System => "System",
            Theme::Light => "Light",
            Theme::Dark => "Dark",
        })
    }
}

/// Where the nav bar's button and [`theme_switch`](Dapp::theme_switch) keep
/// the viewer's choice, in the browser's `localStorage`: `"light"` or
/// `"dark"`.
const STORAGE_KEY: &str = "dappr-theme";

/// Light and dark
impl Dapp {
    /// Shows the page light, dark, or as the viewer's system says
    /// ([`Theme::System`], the default). Give a Signal of [`Theme`] to
    /// follow it.
    ///
    /// The theme is the whole page's, whichever container this is called
    /// on. Calling it again, or the viewer using the nav bar's button or a
    /// [`theme_switch`](Dapp::theme_switch), replaces the earlier choice.
    /// An app that sets one theme for good can hide the button:
    /// `dapp.nav().theme_button().visible(false)`.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// // A dashboard for a wall screen in a dark room
    /// dapp.set_theme(Theme::Dark);
    /// ```
    pub fn set_theme(&self, theme: impl IntoSignal<Theme>) {
        set_page_theme(theme);
    }

    /// Whether the page is dark right now: a `Signal<bool>` that changes
    /// when the system setting, [`set_theme`](Dapp::set_theme), the
    /// [nav bar](Dapp::nav)'s button or a
    /// [`theme_switch`](Dapp::theme_switch) changes the theme.
    ///
    /// Dappr's own components change colour by themselves. This is for what
    /// the app draws with colours of its own, such as a chart from another
    /// crate:
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let background = dapp.dark_mode().map(|dark| if *dark { "#13171f" } else { "#ffffff" });
    /// dapp.text(live!("Draw on {}", background));
    /// ```
    pub fn dark_mode(&self) -> Signal<bool> {
        dark_signal()
    }

    /// A labelled switch for the viewer to pick light or dark. It starts from
    /// the theme the page shows, and follows the system setting until the
    /// viewer uses it. It always agrees with the [nav bar](Dapp::nav)'s
    /// button, which is enough for most apps; the switch is for an app with
    /// its bar hidden, or for a settings panel.
    ///
    /// The viewer's choice is kept in the browser (`localStorage`), so the
    /// app opens in it on their next visit. The returned field's value is
    /// `true` while the page is dark.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.sidebar().theme_switch("Dark mode");
    /// ```
    pub fn theme_switch(&self, label: &str) -> Field<bool> {
        restore_saved_choice();
        let dark = dark_signal();
        let field = self.switch(label, dark.get());

        // The switch shows the page's theme, however it changes.
        let value = field.value();
        dom::bind(
            field.element(),
            dark.subscribe(move |dark| {
                if value.get() != *dark {
                    value.set(*dark);
                }
            }),
        );

        // The viewer's flips: only these are remembered. The field's own
        // listener has already updated its value.
        let value = field.value();
        let control = field.control().clone();
        dom::bind(
            &control,
            dom::on(&control, "change", move |_| {
                choose(if value.get() {
                    Theme::Dark
                } else {
                    Theme::Light
                })
            }),
        );
        field
    }
}

/// What [`Dapp::set_theme`] does; it needs no Dapp.
fn set_page_theme(theme: impl IntoSignal<Theme>) {
    dom::follow(&root(), "dappr-theme", theme.into_signal(), |theme| {
        apply(*theme)
    });
}

/// The viewer picked `theme`: show it, and keep it for their next visit.
fn choose(theme: Theme) {
    set_page_theme(theme);
    save_choice(theme);
}

/// Opens the page in the theme the viewer picked on an earlier visit, if
/// the browser kept one. The nav bar does this when the app starts.
pub(crate) fn restore_saved_choice() {
    if let Some(saved) = saved_choice() {
        set_page_theme(saved);
    }
}

/// A circle, half filled: light and dark at once.
const THEME_ICON: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="2"/><path d="M12 3.5a8.5 8.5 0 0 1 0 17Z" fill="currentColor"/></svg>"#;

/// The nav bar's button: a click turns the page light or dark, and the
/// choice is kept like a [`theme_switch`](Dapp::theme_switch)'s. Its label,
/// read out and shown on hover, says what a click will do.
pub(crate) fn theme_button() -> Button {
    let button = Button::new("");
    let el = button.element().clone();
    el.set_inner_html(THEME_ICON);
    el.set_class_name(crate::DAPPR_STYLE::dappr_theme_button);
    let _ = el.set_attribute("type", "button");
    let target = el.clone();
    dom::follow(&el, "theme-label", dark_signal(), move |dark| {
        let label = if *dark {
            "Switch to the light theme"
        } else {
            "Switch to the dark theme"
        };
        let _ = target.set_attribute("aria-label", label);
        let _ = target.set_attribute("title", label);
    });
    button.pressed(|| {
        choose(if is_dark_now() {
            Theme::Light
        } else {
            Theme::Dark
        })
    });
    button
}

/// The `<html>` element, where `data-theme` goes, as Pico expects.
fn root() -> HtmlElement {
    dom::document()
        .document_element()
        .and_then(|root| root.dyn_into::<HtmlElement>().ok())
        .expect("The page has no <html> element")
}

/// Shows `theme`: Pico and Dappr's styles read `data-theme` on `<html>`.
fn apply(theme: Theme) {
    let root = root();
    let _ = match theme {
        Theme::System => root.remove_attribute("data-theme"),
        Theme::Light => root.set_attribute("data-theme", "light"),
        Theme::Dark => root.set_attribute("data-theme", "dark"),
    };
    // At once, not only when the observer runs: code right after
    // `set_theme` reads the new value.
    refresh();
}

/// Whether the page is dark: `data-theme` wins over the system setting.
fn is_dark_now() -> bool {
    match root().get_attribute("data-theme").as_deref() {
        Some("dark") => true,
        Some("light") => false,
        _ => system_prefers_dark(),
    }
}

fn system_prefers_dark() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-color-scheme: dark)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| query.matches())
}

thread_local! {
    /// Made on first use, then kept for the life of the page.
    static DARK: RefCell<Option<Signal<bool>>> = const { RefCell::new(None) };
}

/// Brings the `dark_mode` Signal up to date, if anyone asked for it yet.
fn refresh() {
    if let Some(dark) = DARK.with(|dark| dark.borrow().clone()) {
        let now = is_dark_now();
        if dark.get() != now {
            dark.set(now);
        }
    }
}

/// The `dark_mode` Signal. The first call starts watching the system
/// setting, and `data-theme` on `<html>`, whoever changes it (a page that
/// embeds the app may).
fn dark_signal() -> Signal<bool> {
    if let Some(dark) = DARK.with(|dark| dark.borrow().clone()) {
        return dark;
    }
    let dark = Signal::new(is_dark_now());
    DARK.with(|slot| *slot.borrow_mut() = Some(dark.clone()));

    // Both watchers last as long as the page.
    let on_change = Closure::<dyn FnMut()>::new(refresh);
    if let Some(query) = web_sys::window().and_then(|window| {
        window
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten()
    }) {
        let _ =
            query.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref());
    }
    if let Ok(observer) = web_sys::MutationObserver::new(on_change.as_ref().unchecked_ref()) {
        let options = web_sys::MutationObserverInit::new();
        options.set_attributes(true);
        options.set_attribute_filter(&js_sys::Array::of1(&"data-theme".into()));
        let _ = observer.observe_with_options(&root(), &options);
        std::mem::forget(observer);
    }
    on_change.forget();
    dark
}

/// The viewer's earlier choice, from the nav bar's button or a
/// [`theme_switch`](Dapp::theme_switch), if the browser kept one.
fn saved_choice() -> Option<Theme> {
    let storage = web_sys::window()?.local_storage().ok()??;
    match storage.get_item(STORAGE_KEY).ok()??.as_str() {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    }
}

fn save_choice(theme: Theme) {
    let value = match theme {
        Theme::Light => "light",
        Theme::Dark => "dark",
        Theme::System => return,
    };
    // Storage can be off (a private window, a blocked site): the choice
    // then lasts only until the page is closed.
    if let Some(storage) =
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    {
        let _ = storage.set_item(STORAGE_KEY, value);
    }
}

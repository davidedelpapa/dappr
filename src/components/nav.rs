//! The nav bar: a slim bar across the top of every app, which stays in view
//! while the page scrolls. It holds the button that turns the page light or
//! dark, and an optional title.
use crate::app::theme;
use crate::communication::IntoSignal;
use crate::components::button::Button;
use crate::framework::dom;
use crate::framework::traits::Component;
use std::cell::RefCell;
use web_sys::HtmlElement;

/// The nav bar at the top of the page. Every app has one;
/// [`Dapp::nav`](crate::app::Dapp::nav) gives it.
///
/// It is empty on the left, with the theme button on the right. Give it a
/// title with [`title`](Nav::title); hide it, or its button, with
/// [`visible`](Component::visible):
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// dapp.nav().title("Orders explorer");
/// dapp.nav().theme_button().visible(false); // this app has one theme
/// ```
///
/// An app opened with `?embed=true` in its address starts with the nav bar
/// hidden, for a page that shows it inside a frame of its own.
///
/// A clone is another handle to the same bar.
#[derive(Clone)]
pub struct Nav {
    el: HtmlElement,
    title: HtmlElement,
    theme_button: Button,
}

/// The nav bar's id on the page.
const NAV_ID: &str = "dappr-nav";

thread_local! {
    /// The page's one nav bar, once made.
    static NAV: RefCell<Option<Nav>> = const { RefCell::new(None) };
}

impl Nav {
    /// The page's nav bar, made the first time: before `app_root`, in its
    /// parent, which the sidebar shares too. Made at start-up, so a choice
    /// of theme from an earlier visit shows before anything else.
    pub(crate) fn for_page(app_root: &HtmlElement) -> Nav {
        if let Some(nav) = NAV.with(|nav| nav.borrow().clone()) {
            if nav.el.is_connected() {
                return nav;
            }
        }
        theme::restore_saved_choice();
        let nav = Nav::new();
        if let Some(parent) = app_root.parent_element() {
            let _ = parent.insert_before(&nav.el, Some(app_root));
        }
        if embedded() {
            dom::toggle_attribute(&nav.el, "hidden", true);
        }
        NAV.with(|slot| *slot.borrow_mut() = Some(nav.clone()));
        nav
    }

    /// `<header><nav><ul><li>title</li></ul><ul><li>button</li></ul></nav></header>`,
    /// the markup Pico styles as a nav bar.
    fn new() -> Nav {
        use crate::DAPPR_STYLE as css;
        let el = dom::create_element("header");
        el.set_id(NAV_ID);
        el.set_class_name(css::dappr_nav);
        let nav = dom::create_element("nav");
        nav.set_class_name(crate::PICO_STYLE::container_fluid);

        let start = dom::create_element("ul");
        let title = dom::create_element("li");
        title.set_class_name(css::dappr_nav_title);
        let _ = start.append_child(&title);

        let end = dom::create_element("ul");
        let item = dom::create_element("li");
        let theme_button = theme::theme_button();
        let _ = item.append_child(theme_button.get_element());
        let _ = end.append_child(&item);

        let _ = nav.append_child(&start);
        let _ = nav.append_child(&end);
        let _ = el.append_child(&nav);
        Nav {
            el,
            title,
            theme_button,
        }
    }

    /// Shows `title` on the left of the bar: fixed text, or a Signal to
    /// follow. Calling it again replaces the earlier title. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let region = dapp.select("Region", &["North", "South"]);
    /// dapp.nav().title(live!("Sales: {}", region.value()));
    /// ```
    pub fn title(self, title: impl IntoSignal<String>) -> Self {
        let target = self.title.clone();
        dom::follow(
            &self.title,
            "nav-title",
            title.into_signal(),
            move |title| target.set_text_content(Some(title)),
        );
        self
    }

    /// The button that turns the page light or dark. Hide it with
    /// [`visible`](Component::visible) when the app sets one theme with
    /// [`set_theme`](crate::app::Dapp::set_theme).
    pub fn theme_button(&self) -> Button {
        self.theme_button.clone()
    }
}

impl Component for Nav {
    fn get_element(&self) -> &HtmlElement {
        &self.el
    }
}

/// Whether the app was opened with `?embed=true` (or `?embed`), as a page
/// that frames it asks for: it then has chrome of its own.
fn embedded() -> bool {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .is_some_and(|search| asks_to_embed(&search))
}

/// Whether a query string (`?a=1&embed=true`) has `embed`, `embed=true`
/// or `embed=1`.
fn asks_to_embed(search: &str) -> bool {
    search
        .trim_start_matches('?')
        .split('&')
        .any(|pair| match pair.split_once('=') {
            Some((key, value)) => key == "embed" && matches!(value, "true" | "1" | ""),
            None => pair == "embed",
        })
}

#[cfg(test)]
mod tests {
    use super::asks_to_embed;

    #[test]
    fn embed_is_asked_for_in_the_query_string() {
        for yes in [
            "?embed=true",
            "?embed",
            "?embed=1",
            "?a=1&embed=true",
            "embed=",
        ] {
            assert!(asks_to_embed(yes), "{yes}");
        }
        for no in [
            "",
            "?",
            "?embed=false",
            "?embedded=true",
            "?a=embed",
            "?embed=0",
        ] {
            assert!(!asks_to_embed(no), "{no}");
        }
    }
}

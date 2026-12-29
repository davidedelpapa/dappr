//! The nav bar: a slim bar across the top of every app, which stays in view
//! while the page scrolls. It holds the button that turns the page light or
//! dark, an optional title, and a menu of links and dropdowns, which folds
//! behind a ☰ button on narrow screens.
use crate::app::theme;
use crate::communication::IntoSignal;
use crate::components::button::Button;
use crate::framework::dom;
use crate::framework::traits::Component;
use std::cell::RefCell;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// The nav bar at the top of the page. Every app has one;
/// [`Dapp::nav`](crate::app::Dapp::nav) gives it.
///
/// It is empty on the left, with the theme button on the right. Give it a
/// title with [`title`](Nav::title), and a menu with [`link`](Nav::link) and
/// [`dropdown`](Nav::dropdown); hide it, or its button, with
/// [`visible`](Component::visible):
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// dapp.nav()
///     .title("Orders explorer")
///     .link("Docs", "https://docs.rs/dappr");
/// dapp.nav().theme_button().visible(false); // this app has one theme
/// ```
///
/// On narrow screens the menu folds behind a ☰ button, which shows only when
/// the menu has something in it.
///
/// An app opened with `?embed=true` in its address starts with the nav bar
/// hidden, for a page that shows it inside a frame of its own.
///
/// A clone is another handle to the same bar.
#[derive(Clone)]
pub struct Nav {
    el: HtmlElement,
    title: HtmlElement,
    menu: HtmlElement,
    theme_button: Button,
}

/// A dropdown in the [nav bar](Nav)'s menu: a label that opens a short list
/// of links. [`Nav::dropdown`] makes one.
///
/// A clone is another handle to the same dropdown.
#[derive(Clone)]
pub struct NavDropdown {
    el: HtmlElement,
    list: HtmlElement,
}

/// The nav bar's id on the page.
const NAV_ID: &str = "dappr-nav";
/// The menu's id, which the ☰ button names as what it opens.
const MENU_ID: &str = "dappr-nav-menu";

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

    /// `<header><nav>` with three lists: the title, the menu, and the ☰ and
    /// theme buttons. Pico styles it as a nav bar.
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

        let menu = dom::create_element("ul");
        menu.set_id(MENU_ID);
        menu.set_class_name(css::dappr_nav_menu);

        let end = dom::create_element("ul");
        end.set_class_name(css::dappr_nav_end);
        let toggle = menu_toggle(&el);
        let theme_button = theme::theme_button();
        for button in [&toggle, theme_button.element()] {
            let item = dom::create_element("li");
            let _ = item.append_child(button);
            let _ = end.append_child(&item);
        }

        let _ = nav.append_child(&start);
        let _ = nav.append_child(&menu);
        let _ = nav.append_child(&end);
        let _ = el.append_child(&nav);
        close_after_a_pick(&el, &menu);
        Nav {
            el,
            title,
            menu,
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

    /// Adds a link to the menu, after those already there. `href` is any
    /// address: a page, a file, `#an-id` on this page. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.nav()
    ///     .link("Docs", "https://docs.rs/dappr")
    ///     .link("Source", "https://github.com/davidedelpapa/dappr");
    /// ```
    pub fn link(self, label: &str, href: &str) -> Self {
        let item = dom::create_element("li");
        let _ = item.append_child(&anchor(label, href));
        let _ = self.menu.append_child(&item);
        self
    }

    /// Adds a dropdown to the menu: `label`, which opens the links added to
    /// the returned [`NavDropdown`]. One level: a dropdown holds links only.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.nav()
    ///     .dropdown("Data")
    ///     .link("Orders (CSV)", "orders.csv")
    ///     .link("Products (JSON)", "products.json");
    /// ```
    pub fn dropdown(&self, label: &str) -> NavDropdown {
        let details = dom::create_element("details");
        details.set_class_name(crate::PICO_STYLE::dropdown);
        let summary = dom::create_element("summary");
        summary.set_text_content(Some(label));
        let list = dom::create_element("ul");
        let _ = details.append_child(&summary);
        let _ = details.append_child(&list);
        let item = dom::create_element("li");
        let _ = item.append_child(&details);
        let _ = self.menu.append_child(&item);
        NavDropdown { el: details, list }
    }

    /// The button that turns the page light or dark. Hide it with
    /// [`visible`](Component::visible) when the app sets one theme with
    /// [`set_theme`](crate::app::Dapp::set_theme).
    pub fn theme_button(&self) -> Button {
        self.theme_button.clone()
    }
}

crate::framework::traits::debug_as_component!(Nav);

impl Component for Nav {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

impl NavDropdown {
    /// Adds a link to the dropdown, after those already there. Chainable.
    pub fn link(self, label: &str, href: &str) -> Self {
        let item = dom::create_element("li");
        let _ = item.append_child(&anchor(label, href));
        let _ = self.list.append_child(&item);
        self
    }
}

crate::framework::traits::debug_as_component!(NavDropdown);

impl Component for NavDropdown {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

/// `<a href>label</a>`.
fn anchor(label: &str, href: &str) -> HtmlElement {
    let a = dom::create_element("a");
    let _ = a.set_attribute("href", href);
    a.set_text_content(Some(label));
    a
}

/// Three lines, the usual sign for a menu.
const MENU_ICON: &str = r#"<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6.5h16M4 12h16M4 17.5h16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>"#;

/// The ☰ button, seen on narrow screens when the menu has items: it opens
/// and closes the menu, as a list below the bar.
fn menu_toggle(bar: &HtmlElement) -> HtmlElement {
    let button = dom::create_element("button");
    button.set_inner_html(MENU_ICON);
    button.set_class_name(crate::DAPPR_STYLE::dappr_nav_toggle);
    let _ = button.set_attribute("type", "button");
    let _ = button.set_attribute("aria-label", "Menu");
    let _ = button.set_attribute("aria-controls", MENU_ID);
    let _ = button.set_attribute("aria-expanded", "false");
    let (bar, target) = (bar.clone(), button.clone());
    dom::bind(
        &button,
        dom::on(&button, "click", move |_| {
            let open = target.get_attribute("aria-expanded").as_deref() != Some("true");
            set_menu_open(&bar, open);
        }),
    );
    button
}

/// Opens or closes the folded menu: the bar's `dappr-nav-open` class, which
/// the CSS reads, and the ☰ button's `aria-expanded`.
fn set_menu_open(bar: &HtmlElement, open: bool) {
    let _ = bar.class_list().toggle_with_force("dappr-nav-open", open);
    if let Ok(Some(button)) = bar.query_selector(".dappr-nav-toggle") {
        let _ = button.set_attribute("aria-expanded", if open { "true" } else { "false" });
    }
}

/// A link picked in the menu closes what was open to reach it: its
/// dropdown, and the folded menu. A link to `#an-id` on the page would leave
/// them open otherwise. Escape closes them too.
fn close_after_a_pick(bar: &HtmlElement, menu: &HtmlElement) {
    let close = {
        let bar = bar.clone();
        move || {
            if let Ok(open) = bar.query_selector_all("details[open]") {
                for i in 0..open.length() {
                    if let Some(details) = open
                        .item(i)
                        .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
                    {
                        let _ = details.remove_attribute("open");
                    }
                }
            }
            set_menu_open(&bar, false);
        }
    };
    let on_pick = close.clone();
    dom::bind(
        menu,
        dom::on(menu, "click", move |event| {
            let picked = event
                .target()
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                .and_then(|target| target.closest("a").ok().flatten());
            if picked.is_some() {
                on_pick();
            }
        }),
    );
    dom::bind(
        bar,
        dom::on(bar, "keydown", move |event| {
            if event
                .dyn_ref::<web_sys::KeyboardEvent>()
                .is_some_and(|key| key.key() == "Escape")
            {
                close();
            }
        }),
    );
}

/// Whether the app was opened with `?embed=true` (or `?embed`), as a page
/// that frames it asks for: it then has chrome of its own.
pub(crate) fn embedded() -> bool {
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

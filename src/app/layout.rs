//! Layout containers: columns, cards, expanders, the sidebar, the footer.
//!
//! A [`Container`] is a region of the page that you fill exactly like the
//! page itself: it has every method [`Dapp`] has (`button`, `input`, `h2`,
//! `columns`, ...), so layouts nest freely.
//!
//! ```no_run
//! use dappr::prelude::*;
//!
//! #[dappr::main]
//! fn app(dapp: &Dapp) {
//!     let sidebar = dapp.sidebar();
//!     let name = sidebar.text_input("Your name");
//!
//!     let [left, right] = dapp.columns();
//!     left.subheader("Left");
//!     right.with(|_| text!("Hello, {}!", name.value()));
//!
//!     let details = dapp.expander("More");
//!     details.text("Hidden until opened.");
//! }
//! ```
use crate::app::Dapp;
use crate::communication::IntoSignal;
use crate::components::nav::{Nav, embedded};
use crate::framework::dom::{self, create_element, document};
use crate::framework::traits::Component;
use std::ops::Deref;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

/// The classes of a page of [`PageWidth::Narrow`] and [`PageWidth::Full`].
const PAGE_NARROW: &str = crate::DAPPR_STYLE::dappr_page_narrow;
const PAGE_FULL: &str = crate::DAPPR_STYLE::dappr_page_full;

/// The `id` of the sidebar element created by [`Dapp::sidebar`].
pub const SIDEBAR_ID: &str = "dappr-sidebar";

/// The `id` of the footer element created by [`Dapp::footer`].
pub const FOOTER_ID: &str = "dappr-footer";

/// A region of the page, returned by the layout methods of [`Dapp`].
///
/// It dereferences to [`Dapp`], so everything you can add to the page you can
/// add to a `Container`, including more containers. It is also a
/// [`Component`], so `add_class`, `id`, `set_attribute` and `unmount` apply to
/// the container's own element.
///
/// To make [`text!`](crate::text) write into a container, use
/// [`with`](Dapp::with).
///
/// Cloning a `Container` gives another handle to the same region of the
/// page: clone it to fill it from a callback, as in the
/// [`Component`] example.
#[derive(Clone)]
pub struct Container {
    dapp: Dapp,
}

impl Container {
    fn new(root: HtmlElement) -> Self {
        Container {
            dapp: Dapp::from_root(root),
        }
    }

    /// Makes the container at least as tall as the window below the nav
    /// bar, with what is in it in the middle of that height: a welcome
    /// screen, a single card, a message while there is nothing to show.
    ///
    /// Add [`centered`](Component::centered) to center it across as well:
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let welcome = dapp.container().centered().middle();
    /// welcome.title("Welcome");
    /// welcome.button("Begin");
    /// ```
    ///
    /// Something above the container on the page pushes it down, so that the
    /// page scrolls; it is meant for what fills the page, or a column.
    pub fn middle(self) -> Self {
        self.add_class(crate::DAPPR_STYLE::dappr_middle);
        self
    }
}

/// How wide the page is, for [`Dapp::page_width`].
///
/// More widths may be added in a minor release, so a `match` on it needs a
/// `_` arm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PageWidth {
    /// One reading column of at most 46rem (about 90 characters), in the
    /// middle of the window: for text, forms, and apps with a single
    /// column of content. Streamlit's default, `layout="centered"`.
    Narrow,
    /// Pico's container: the window's width up to a size that grows with
    /// it, 1450 pixels at most. The default.
    #[default]
    Normal,
    /// The whole width of the window, less a small margin: for dashboards
    /// with many columns, and wide tables. Streamlit's `layout="wide"`.
    Full,
}

impl Deref for Container {
    type Target = Dapp;
    fn deref(&self) -> &Dapp {
        &self.dapp
    }
}

crate::framework::traits::debug_as_component!(Container);

impl Component for Container {
    fn element(&self) -> &HtmlElement {
        &self.dapp.root
    }
}

/// A `<tag>` showing `text`: the title of a card, the label of an expander.
fn label_element(tag: &str, text: impl IntoSignal<String>) -> HtmlElement {
    let el = create_element(tag);
    let target = el.clone();
    dom::follow(&el, "text", text.into_signal(), move |text| {
        target.set_text_content(Some(text))
    });
    el
}

/// Layouts
impl Dapp {
    /// Empties this container (or the page): removes everything in it, and
    /// ends what was tied to those components -- their links to Signals,
    /// their event listeners, and Signals derived only for them.
    ///
    /// This is the way to rebuild part of a page: clear the container, then
    /// add the new content.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let results = dapp.container();
    /// let search = dapp.button("Search");
    /// search.pressed(move || {
    ///     results.clear();
    ///     results.text("Fresh results, replacing the old ones.");
    /// });
    /// ```
    pub fn clear(&self) {
        while let Some(child) = self.root.first_element_child() {
            child.remove();
            crate::framework::dom::release(&child);
        }
        // Whatever is left is loose text.
        self.root.set_text_content(None);
    }

    /// Appends a new element with the given tag and returns it as a Container.
    pub(crate) fn child_container(&self, tag: &str) -> Container {
        let el = create_element(tag);
        self.append(&el);
        Container::new(el)
    }

    /// A plain, invisible container (a `<div>`).
    ///
    /// Useful to reserve a place on the page and fill it later, or to group
    /// components so they can be styled or removed together.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let results = dapp.container();
    /// dapp.text("This paragraph comes after the container...");
    /// results.text("...but this one is shown before it.");
    /// ```
    pub fn container(&self) -> Container {
        let container = self.child_container("div");
        container.add_class(crate::DAPPR_STYLE::dappr_container);
        container
    }

    /// A `<section>`: like [`container`](Dapp::container), with some space
    /// after it to set it apart from what follows.
    pub fn section(&self) -> Container {
        self.child_container("section")
    }

    /// Side-by-side columns of equal width. The number of columns is the
    /// number of names you bind.
    ///
    /// On narrow screens the columns stack vertically.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let [left, middle, right] = dapp.columns();
    /// left.subheader("One");
    /// middle.subheader("Two");
    /// right.subheader("Three");
    /// ```
    pub fn columns<const N: usize>(&self) -> [Container; N] {
        self.columns_weighted([1; N])
    }

    /// Side-by-side columns with relative widths: `[2, 1]` makes the first
    /// column twice as wide as the second.
    ///
    /// On narrow screens the columns stack vertically.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let [main, aside] = dapp.columns_weighted([3, 1]);
    /// main.subheader("Wide");
    /// aside.subheader("Narrow");
    /// ```
    pub fn columns_weighted<const N: usize>(&self, weights: [u32; N]) -> [Container; N] {
        let row = self.columns_row();
        weights.map(|weight| row.column(weight))
    }

    /// `n` side-by-side columns of equal width, for when the count is only
    /// known as the app runs: one column per region in the data, say. Use
    /// [`columns`](Dapp::columns) when you can write the count in the code.
    ///
    /// With `n` at 0, nothing is added and the list is empty. On narrow
    /// screens the columns stack vertically.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let regions = ["North", "South", "East", "West"];
    /// for (column, region) in dapp.columns_n(regions.len()).iter().zip(regions) {
    ///     column.subheader(region);
    /// }
    /// ```
    pub fn columns_n(&self, n: usize) -> Vec<Container> {
        if n == 0 {
            return Vec::new();
        }
        let row = self.columns_row();
        (0..n).map(|_| row.column(1)).collect()
    }

    /// The row that holds a set of columns.
    fn columns_row(&self) -> Container {
        let row = self.child_container("div");
        row.add_class(crate::DAPPR_STYLE::dappr_columns);
        row
    }

    /// Appends one column to a row made by `columns_row`. A weight of 0
    /// counts as 1.
    fn column(&self, weight: u32) -> Container {
        let column = self.child_container("div");
        column.add_class(crate::DAPPR_STYLE::dappr_column);
        column
            .element()
            .style()
            .set_property("--dappr-weight", &weight.max(1).to_string())
            .expect("Failed to set the column width");
        column
    }

    /// A card: a bordered, padded box (an `<article>`).
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let card = dapp.card();
    /// card.subheader("Revenue");
    /// card.text("1.2M");
    /// ```
    pub fn card(&self) -> Container {
        self.child_container("article")
    }

    /// A [`card`](Dapp::card) with a title bar: fixed text, or a Signal to
    /// follow.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let region = dapp.select("Region", &["North", "South"]);
    /// let card = dapp.card_titled(live!("Sales in the {}", region.value()));
    /// card.text("1.2M");
    /// ```
    pub fn card_titled(&self, title: impl IntoSignal<String>) -> Container {
        let card = self.card();
        card.append(&label_element("header", title));
        card
    }

    /// A collapsible section (`<details>`): only `label` shows until the
    /// user clicks it, fixed text or a Signal to follow. It starts closed;
    /// see [`expander_open`](Dapp::expander_open).
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let help = dapp.expander("How is this computed?");
    /// help.text("Shown only when expanded.");
    /// ```
    pub fn expander(&self, label: impl IntoSignal<String>) -> Container {
        let details = self.child_container("details");
        details.append(&label_element("summary", label));
        details
    }

    /// An [`expander`](Dapp::expander) that starts expanded.
    pub fn expander_open(&self, label: impl IntoSignal<String>) -> Container {
        let details = self.expander(label);
        details.set_attribute("open", "");
        details
    }

    /// The nav bar: a slim bar across the top of the page, which stays in
    /// view while the page scrolls. Every app has one, with a button on the
    /// right that turns the page light or dark (see
    /// [`set_theme`](Dapp::set_theme)). The left is empty until you give it
    /// a [`title`](Nav::title).
    ///
    /// It is the page's bar, whichever container this is called on.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.nav().title("Orders explorer");
    /// ```
    ///
    /// To show the app without it, call `dapp.nav().visible(false)`, or open
    /// the app with `?embed=true` in its address, as a page that frames the
    /// app would.
    pub fn nav(&self) -> Nav {
        let app_root = crate::app::DAPP_INSTANCE.with(|dapp| dapp.borrow().root.clone());
        Nav::for_page(&app_root)
    }

    /// Sets how wide the page is: a [`Narrow`](PageWidth::Narrow) reading
    /// column, Pico's [`Normal`](PageWidth::Normal) width (the default), or
    /// the [`Full`](PageWidth::Full) window.
    ///
    /// It is the page's width, whichever container this is called on; on
    /// screens narrower than the width chosen, the page fills the screen as
    /// usual. Calling it again replaces the previous width.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.page_width(PageWidth::Narrow);
    /// dapp.title("Release notes");
    /// dapp.markdown("A column that reads like a page of a book.");
    /// ```
    pub fn page_width(&self, width: PageWidth) {
        let app_root = crate::app::DAPP_INSTANCE.with(|dapp| dapp.borrow().root.clone());
        let set = |el: &Element, class: &str, on: bool| {
            el.class_list()
                .toggle_with_force(class, on)
                .expect("Failed to set the page's width");
        };
        // The footer is as wide as the page above it.
        let footer = document().get_element_by_id(FOOTER_ID);
        for el in [Some(app_root.into()), footer].iter().flatten() {
            set(el, PAGE_NARROW, width == PageWidth::Narrow);
            set(el, PAGE_FULL, width == PageWidth::Full);
        }
    }

    /// The app's sidebar: a panel on the left of the page, the usual home for
    /// the inputs that drive what the main area shows. On narrow screens it
    /// sits above the page instead.
    ///
    /// There is one sidebar per app. The first call creates it; every call,
    /// from the page or from any container, returns the same one.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let sidebar = dapp.sidebar();
    /// sidebar.subheader("Settings");
    /// let city = sidebar.text_input("City");
    /// dapp.text(live!("Weather in {}", city.value()));
    /// ```
    pub fn sidebar(&self) -> Container {
        if let Some(existing) = document().get_element_by_id(SIDEBAR_ID) {
            return Container::new(existing.unchecked_into());
        }

        // The sidebar goes right before the app's root element, and their
        // shared parent (normally <body>) becomes the two-column layout.
        let app_root = crate::app::DAPP_INSTANCE.with(|dapp| dapp.borrow().root.clone());
        let parent = app_root
            .parent_element()
            .expect("The dapp root should be attached to the page");
        let sidebar = create_element("aside");
        sidebar.set_id(SIDEBAR_ID);
        sidebar.set_class_name(crate::DAPPR_STYLE::dappr_sidebar);
        parent
            .insert_before(&sidebar, Some(&app_root))
            .expect("Failed to add the sidebar to the page");
        parent
            .class_list()
            .add_1(crate::DAPPR_STYLE::dappr_has_sidebar)
            .expect("Failed to mark the page as having a sidebar");
        Container::new(sidebar)
    }

    /// The app's footer: a line or two of small muted text below everything
    /// else, for who made it, where the data comes from, a link to the
    /// source.
    ///
    /// There is one footer per app. The first call creates it; every call,
    /// from the page or from any container, returns the same one. It is as
    /// wide as the [page](Dapp::page_width), next to the
    /// [sidebar](Dapp::sidebar) if there is one, and on a page shorter than
    /// the window it sits at the bottom of the window.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.footer()
    ///     .markdown("Built with [Dappr](https://github.com/davidedelpapa/dappr).");
    /// ```
    ///
    /// Like the [nav bar](Dapp::nav), it starts hidden when the app is
    /// opened with `?embed=true` in its address, as the page that frames the
    /// app has a footer of its own: `dapp.footer().visible(true)` shows it
    /// there too.
    pub fn footer(&self) -> Container {
        if let Some(existing) = document().get_element_by_id(FOOTER_ID) {
            return Container::new(existing.unchecked_into());
        }

        // Right after the app's root element, in their shared parent.
        let app_root = crate::app::DAPP_INSTANCE.with(|dapp| dapp.borrow().root.clone());
        let footer = create_element("footer");
        footer.set_id(FOOTER_ID);
        let mut classes = vec![
            crate::PICO_STYLE::container,
            crate::DAPPR_STYLE::dappr_footer,
        ];
        // A width set before the footer was made is its width too.
        let page = app_root.class_list();
        classes.extend(
            [PAGE_NARROW, PAGE_FULL]
                .iter()
                .filter(|class| page.contains(class)),
        );
        footer.set_class_name(&classes.join(" "));
        if embedded() {
            dom::toggle_attribute(&footer, "hidden", true);
        }
        app_root
            .after_with_node_1(&footer)
            .expect("Failed to add the footer to the page");
        Container::new(footer)
    }
}

use crate::framework::dom::{
    append_to_body, create_element, document, inject_base_style, inject_style,
};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::HtmlElement;

/// Showing data: tables, charts, headline figures, your own drawings
pub mod data;

/// Typed inputs: number, slider, checkbox, switch, select, radio, text, file
pub mod inputs;

/// Layout containers: columns, cards, expanders, the sidebar
pub mod layout;

/// Markdown text and LaTeX equations
#[cfg(any(feature = "markdown", feature = "latex"))]
pub mod prose;

/// Text: titles, headings, paragraphs, raw HTML, and the `text!` macro
pub mod text;

/// Dapp is the main hub to create data apps in a structured way.
///
/// For a more ergonomic usage, see the following macros:
/// - [`dapp!`](crate::dapp) macro: Creates an environment for your app.
/// - [`text!`](crate::text) macro: displays text on the page.
///
/// # Example
/// ```no_run
/// use dappr::prelude::*;
/// use wasm_bindgen::prelude::*;
///
/// #[wasm_bindgen(main)]
/// pub fn main() {
///     dapp!(dapp, {
///         text!("Hello Dappr!", _title);
///         text!("Data apps in Rust made easy.", _subtitle);
///         let input = dapp.input("What's your name?");
///         text!("Hello, {}!", input.text());
///         let button = dapp.button("Press me!");
///         button.pressed(move || {
///             text!("Button pressed");
///         });
///     });
/// }
/// ```
#[derive(Clone)]
pub struct Dapp {
    pub(crate) root: HtmlElement,
}

impl Default for Dapp {
    fn default() -> Self {
        Self::new()
    }
}

impl Dapp {
    /// [`Dapp`] main constructor.
    ///
    /// To use the Dapp without [`dapp!`](crate::dapp) macro, you need to first build your own Dapp.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(main)]
    /// fn main() {
    ///     let dapp = Dapp::new();
    ///     dapp.title_static("Hello, Dapp!");
    /// }
    /// ```
    ///
    /// The Dapp renders into the element with `id="dapp"`, creating a
    /// `<main id="dapp" class="container">` in the body if the page has none.
    /// It also adds Dappr's baseline stylesheet (Pico CSS, shipped inside the
    /// crate) to the page, so `index.html` needs no stylesheet link.
    pub fn new() -> Self {
        inject_base_style(&[crate::PICO_STYLE::CSS, crate::DAPPR_STYLE::CSS].concat());
        let root = match document().get_element_by_id("dapp") {
            Some(dapp_el) => dapp_el
                .dyn_into::<HtmlElement>()
                .expect("Failed to convert dapp root element to HtmlElement"),
            None => {
                let root = create_element("main");
                root.set_id("dapp");
                root.set_class_name(crate::PICO_STYLE::container);
                append_to_body(&root);
                root
            }
        };
        Self { root }
    }

    /// Adds custom CSS to the page.
    ///
    /// Meant to be used with the [`style!`](crate::style) macro, which scopes
    /// the CSS and generates the class names to go with it. Calling this
    /// again with the same CSS adds nothing, so it is safe inside code that
    /// runs many times.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// style!("badge", ".pill { border-radius: 999px; padding: 0 0.5rem; }");
    ///
    /// #[wasm_bindgen(main)]
    /// pub fn main() {
    ///     dapp!(dapp, {
    ///         dapp.style(badge::CSS);
    ///         let button = dapp.button("New");
    ///         button.add_class(badge::pill);
    ///     });
    /// }
    /// ```
    pub fn style(&self, css: &str) {
        inject_style(css);
    }

    /// A Dapp that renders into `root`. This is what a layout container is.
    pub(crate) fn from_root(root: HtmlElement) -> Self {
        Self { root }
    }

    /// Runs `body` with this Dapp (or [`Container`](crate::app::layout::Container))
    /// as the place where [`text!`](crate::text) and [`dapp!`](crate::dapp)
    /// put things -- Dappr's version of Streamlit's `with col:` block.
    ///
    /// `body` also receives the container, for calling methods on it.
    ///
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(main)]
    /// pub fn main() {
    ///     dapp!(dapp, {
    ///         let [left, right] = dapp.columns();
    ///         left.with(|col| {
    ///             text!("In the left column", _h3);
    ///             col.button("Also in the left column");
    ///         });
    ///         right.with(|_| text!("In the right column"));
    ///         text!("Back in the page, below both columns");
    ///     });
    /// }
    /// ```
    ///
    /// This covers the code that runs *inside* `body`. A callback registered
    /// there (say, with `button.pressed`) runs later, after `with` has
    /// returned, so it should call `with` again on the container it targets.
    pub fn with<R>(&self, body: impl FnOnce(&Dapp) -> R) -> R {
        struct PopOnDrop;
        impl Drop for PopOnDrop {
            fn drop(&mut self) {
                SCOPES.with(|scopes| scopes.borrow_mut().pop());
            }
        }
        SCOPES.with(|scopes| scopes.borrow_mut().push(self.clone()));
        let _pop = PopOnDrop; // pops even if `body` panics
        body(self)
    }

    pub(crate) fn append(&self, el: &HtmlElement) {
        self.root
            .append_child(el)
            .expect("Failed to append to dapp's root");
    }
}

// Global instance of Dapp
thread_local! {
    #[doc(hidden)]
    pub static DAPP_INSTANCE: Rc<RefCell<Dapp>> = Rc::new(RefCell::new(Dapp::new()));
}

thread_local! {
    /// The containers currently entered with [`Dapp::with`], innermost last.
    static SCOPES: RefCell<Vec<Dapp>> = const { RefCell::new(Vec::new()) };
}

/// Calls `f` with the Dapp that `text!` and `dapp!` currently target: the
/// innermost container entered with [`Dapp::with`], or the page-level Dapp.
#[doc(hidden)]
pub fn with_current<R>(f: impl FnOnce(&Dapp) -> R) -> R {
    let current = SCOPES
        .with(|scopes| scopes.borrow().last().cloned())
        .unwrap_or_else(|| DAPP_INSTANCE.with(|dapp| dapp.borrow().clone()));
    f(&current)
}

/// The dapp! macro open a context to use the global Dapp for reactive purposes.
///
/// Inside a [`Dapp::with`] block it gives the container being filled instead.
///
/// # Example
/// ```no_run
/// use dappr::prelude::*;
/// use wasm_bindgen::prelude::*;
///
/// #[wasm_bindgen(main)]
/// pub fn main() {
///     dapp!(dapp, {
///         let input = dapp.input("What's your name?");
///         text!("Hello, {}!", input.text());
///     });
/// }
/// ```
#[macro_export]
macro_rules! dapp {
    ($var:ident, $code:block) => {
        $crate::app::with_current(|$var| $code);
    };
}

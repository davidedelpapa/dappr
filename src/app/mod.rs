use crate::framework::dom::{
    append_to_body, create_element, document, inject_base_style, inject_style,
};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use web_sys::HtmlElement;

pub mod address;

pub mod data;

pub mod inputs;

pub mod layout;

pub mod notices;

pub(crate) mod panic;

pub mod tabs;

#[cfg(any(feature = "markdown", feature = "latex"))]
pub mod prose;

pub mod text;

pub mod theme;

/// Dapp is the main hub to create data apps in a structured way.
///
/// An app is a function marked [`#[dappr::main]`](crate::main): it is
/// handed the page, a `&Dapp`, and fills it. Text macros such as
/// [`text!`](crate::text) write to the page too, without naming it.
///
/// # Example
/// ```no_run
/// use dappr::prelude::*;
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) {
///     title!("Hello Dappr!");
///     subtitle!("Data apps in Rust made easy.");
///     let input = dapp.text_input("What's your name?");
///     text!("Hello, {}!", input.value());
///     let button = dapp.button("Press me!");
///     button.pressed(move || {
///         text!("Button pressed");
///     });
/// }
/// ```
#[derive(Clone)]
pub struct Dapp {
    pub(crate) root: HtmlElement,
}

impl std::fmt::Debug for Dapp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Dapp")
            .field(
                "element",
                &crate::framework::traits::ElementSummary(&self.root),
            )
            .finish()
    }
}

impl Default for Dapp {
    fn default() -> Self {
        Self::new()
    }
}

impl Dapp {
    /// The page, built by hand.
    ///
    /// Most apps never call this: [`#[dappr::main]`](crate::main) hands the
    /// app function the page. It is for an app that starts itself, from its
    /// own `#[wasm_bindgen(start)]` function:
    ///
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(start)]
    /// pub fn run() {
    ///     let dapp = Dapp::new();
    ///     dapp.title("Hello, Dapp!");
    /// }
    /// ```
    ///
    /// The Dapp renders into the element with `id="dapp"`, creating a
    /// `<main id="dapp" class="container">` in the body if the page has none.
    /// It also adds Dappr's baseline stylesheet (Pico CSS, shipped inside the
    /// crate) to the page, so `index.html` needs no stylesheet link, and the
    /// [nav bar](Dapp::nav) above the app.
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
        crate::components::nav::Nav::for_page(&root);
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
    ///
    /// style!("badge", ".pill { border-radius: 999px; padding: 0 0.5rem; }");
    ///
    /// #[dappr::main]
    /// fn app(dapp: &Dapp) {
    ///     dapp.style(badge::CSS);
    ///     let button = dapp.button("New");
    ///     button.add_class(badge::pill);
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
    ///
    /// #[dappr::main]
    /// fn app(dapp: &Dapp) {
    ///     let [left, right] = dapp.columns();
    ///     left.with(|col| {
    ///         subheader!("In the left column");
    ///         col.button("Also in the left column");
    ///     });
    ///     right.with(|_| text!("In the right column"));
    ///     text!("Back in the page, below both columns");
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

/// What an app function marked [`#[dappr::main]`](crate::main) may return:
/// nothing, or a `Result<(), E>` whose error implements `Display`.
///
/// An `Err` is shown at the end of the page as an
/// [error notice](Dapp::error), written with `{:#}`: for an
/// `anyhow::Error`, that is its whole chain of causes.
#[diagnostic::on_unimplemented(
    message = "a `#[dappr::main]` function cannot return `{Self}`",
    label = "return nothing, or a `Result<(), E>`",
    note = "the error `E` must implement `Display`: it is shown on the page"
)]
pub trait MainReturn {
    /// Shows the outcome on `dapp`: nothing for `()` or `Ok`, an error
    /// notice for `Err`.
    fn show_on(self, dapp: &Dapp);
}

impl MainReturn for () {
    fn show_on(self, _dapp: &Dapp) {}
}

impl<E: std::fmt::Display> MainReturn for Result<(), E> {
    fn show_on(self, dapp: &Dapp) {
        if let Err(error) = self {
            dapp.error(format!("{error:#}"));
        }
    }
}

/// The shapes `#[dappr::main]` turns away, each with its own message.
///
/// ```compile_fail
/// # use dappr::prelude::*;
/// #[dappr::main]
/// async fn app(dapp: &Dapp) {} // cannot be async
/// ```
///
/// ```compile_fail
/// # use dappr::prelude::*;
/// #[dappr::main]
/// fn app() {} // takes the page
/// ```
///
/// ```compile_fail
/// # use dappr::prelude::*;
/// #[dappr::main]
/// fn app(dapp: Dapp) {} // borrows it
/// ```
///
/// ```compile_fail
/// # use dappr::prelude::*;
/// #[dappr::main]
/// fn app(dapp: &Dapp) -> i32 { 0 } // returns nothing or a Result
/// ```
///
/// ```compile_fail
/// # use dappr::prelude::*;
/// struct NotDisplay;
/// #[dappr::main]
/// fn app(dapp: &Dapp) -> Result<(), NotDisplay> { Ok(()) } // the error is shown
/// ```
///
/// And the ones it takes:
///
/// ```no_run
/// # use dappr::prelude::*;
/// #[dappr::main]
/// fn app(dapp: &Dapp) -> Result<(), Box<dyn std::error::Error>> {
///     dapp.title("Any name, any error that implements Display");
///     Ok(())
/// }
/// ```
#[cfg(doctest)]
pub struct MainShapes;

/// What `#[dappr::main]` runs when the page loads: `app` with the page, then
/// its outcome shown on the page. First it sends panics to the console and
/// the page, from then on (see [`panic`]).
#[doc(hidden)]
pub fn start<R: MainReturn>(app: impl FnOnce(&Dapp) -> R) {
    panic::install();
    let dapp = DAPP_INSTANCE.with(|dapp| dapp.borrow().clone());
    app(&dapp).show_on(&dapp);
}

/// Names the place where macros such as [`text!`](crate::text) write: the
/// container being filled by [`Dapp::with`], or else the page.
///
/// For code that is not handed the page: a helper function that adds the
/// same group of components wherever it is called, say.
///
/// ```no_run
/// use dappr::prelude::*;
///
/// /// A counter, added to the page or to the container being filled.
/// fn counter() {
///     dapp!(dapp, {
///         let add = dapp.button("Add one");
///         text!("Count: {}", add.clicks());
///     });
/// }
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) {
///     counter(); // on the page
///     dapp.card().with(|_| counter()); // in a card
/// }
/// ```
#[macro_export]
macro_rules! dapp {
    ($var:ident, $code:block) => {
        $crate::app::with_current(|$var| $code);
    };
}

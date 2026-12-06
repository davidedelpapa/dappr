use crate::communication::signals::Signal;
use crate::components::button::Button;
#[cfg(any(feature = "sanitizehtml", doc, test))]
use crate::components::html::Sanitize;
use crate::components::html::{RawHtml, RawHtmlStatic};
use crate::components::input::SimpleInput;
use crate::components::text::{Text, TextStatic};
use crate::framework::dom::{
    append_to_body, create_element, document, inject_base_style, inject_style,
};
use crate::framework::traits::Component;
//use dappr_macros::style;
use std::cell::RefCell;
use std::fmt::Display;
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

/// Generates a `Dapp` method that appends a **static** text element to the page.
///
/// Every static text/heading method (`h1_static`, `title_static`, `p_static`, ...)
/// shares the exact same body: build a [`TextStatic`] of some underlying tag,
/// append it to the root, and return it. Only the method name, the underlying
/// tag, and the doc comment differ between them, so we generate them from a single
///  template.
///
/// Usage:
/// ```ignore
/// static_text_el! {
///     /// Doc comment(s) go here, same as on a normal fn.
///     fn h1_static => TextStatic::h1
/// }
/// ```
macro_rules! static_text_el {
    ($(#[$doc:meta])* fn $name:ident => TextStatic::$tag:ident) => {
        $(#[$doc])*
        pub fn $name(&self, text: &str) -> TextStatic {
            let el = TextStatic::$tag(text);
            self.append(el.get_element());
            el
        }
    };
}

/// Generates a `Dapp` method that appends a **reactive** text element to the page.
///
/// Mirrors [`static_text_el!`] for the reactive (`Signal`-backed) variants
/// (`h1`, `title`, `p`, ...), which all share the same
/// `(template, signal, init)` signature and only differ in which underlying
/// [`Text`] constructor they call.
macro_rules! reactive_text_el {
    ($(#[$doc:meta])* fn $name:ident => Text::$tag:ident) => {
        $(#[$doc])*
        pub fn $name<T: Display + Clone + 'static>(
            &self,
            template: &str,
            signal: Signal<T>,
            init: Option<&str>,
        ) -> Text {
            let el = Text::$tag(template, signal, init);
            self.append(el.get_element());
            el
        }
    };
}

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

    /// Returns an input field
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
    ///     let input = dapp.input("What is your name?");
    ///     text!("Hello, {}!", input.text());
    /// }
    /// ```
    pub fn input(&self, placeholder: &str) -> SimpleInput {
        let el = SimpleInput::new(placeholder);
        self.append(el.get_element());
        el
    }

    /// Returns a button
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
    ///     let button = dapp.button("Press me!");
    ///     button.pressed(move || {
    ///         text!("Button pressed");
    ///     });
    /// }
    /// ```
    pub fn button(&self, label: &str) -> Button {
        let el = Button::new(label);
        self.append(el.get_element());
        el
    }

    // ---- Static text/heading elements ----------------------------------
    // Body: `TextStatic::<tag>(text)` -> append -> return.
    // See `static_text_el!` above for what each of these expands to.

    static_text_el! {
        /// Returns a static Text element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<p>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.text_static("Helo, world!");
        /// }
        /// ```
        fn text_static => TextStatic::p
    }

    static_text_el! {
        /// Returns a static h1 element.
        ///
        /// Internally it wraps a `<h1>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.h1_static("Helo, world!");
        /// }
        /// ```
        fn h1_static => TextStatic::h1
    }

    static_text_el! {
        /// Returns a static h2 element.
        ///
        /// Internally it wraps a `<h2>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.h2_static("Helo, world!");
        /// }
        /// ```
        fn h2_static => TextStatic::h2
    }

    static_text_el! {
        /// Returns a static h3 element.
        ///
        /// Internally it wraps a `<h3>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.h3_static("Helo, world!");
        /// }
        /// ```
        fn h3_static => TextStatic::h3
    }

    static_text_el! {
        /// Returns a static h4 element.
        ///
        /// Internally it wraps a `<h4>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.h4_static("Helo, world!");
        /// }
        /// ```
        fn h4_static => TextStatic::h4
    }

    static_text_el! {
        /// Returns a static h5 element.
        ///
        /// Internally it wraps a `<h5>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.h5_static("Helo, world!");
        /// }
        /// ```
        fn h5_static => TextStatic::h5
    }

    static_text_el! {
        /// Returns a static p element.
        ///
        /// Internally it wraps a `<p>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.p_static("Helo, world!");
        /// }
        /// ```
        fn p_static => TextStatic::p
    }

    static_text_el! {
        /// Returns a static div element.
        ///
        /// Internally it wraps a `<div>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.div_static("Helo, world!");
        /// }
        /// ```
        fn div_static => TextStatic::div
    }

    static_text_el! {
        /// Returns a static Title element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h1>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.title_static("Helo, world!");
        /// }
        /// ```
        fn title_static => TextStatic::h1
    }

    static_text_el! {
        /// Returns a static Subtitle element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<div>` tag.
        /// It can be applied after any header element.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.subtitle_static("Helo, world!");
        /// }
        /// ```
        fn subtitle_static => TextStatic::div
    }

    static_text_el! {
        /// Returns a static part element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h2>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.part_static("Helo, world!");
        /// }
        /// ```
        fn part_static => TextStatic::h2
    }

    static_text_el! {
        /// Returns a static Chapter element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h3>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.chapter_static("Helo, world!");
        /// }
        /// ```
        fn chapter_static => TextStatic::h3
    }

    static_text_el! {
        /// Returns a static Paragraph element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h4>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.paragraph_static("Helo, world!");
        /// }
        /// ```
        fn paragraph_static => TextStatic::h4
    }

    static_text_el! {
        /// Returns a static Subparagraph element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h5>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.subparagraph_static("Helo, world!");
        /// }
        /// ```
        fn subparagraph_static => TextStatic::h5
    }

    static_text_el! {
        /// Returns a static element to style a date.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<div>` tag.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let text = dapp.date_static("Helo, world!");
        /// }
        /// ```
        fn date_static => TextStatic::div
    }

    // ---- Reactive (Signal-backed) text/heading elements -----------------
    // Body: `Text::<tag>(template, signal, init)` -> append -> return.
    // See `reactive_text_el!` above for what each of these expands to.

    reactive_text_el! {
        /// Returns a reactive Text element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<p>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let text = dapp.text("Hello, {}!", input.text(), None);
        /// }
        /// ```
        fn text => Text::p
    }

    reactive_text_el! {
        /// Returns a reactive h1 element.
        ///
        /// Internally it wraps a `<h1>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let h1 = dapp.h1("Hello, {}!", input.text(), Some("Waiting for your name..."));
        /// }
        /// ```
        fn h1 => Text::h1
    }

    reactive_text_el! {
        /// Returns a reactive h2 element.
        ///
        /// Internally it wraps a `<h2>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let h2 = dapp.h2("Hello, {}!", input.text(), Some("Waiting for your name..."));
        /// }
        /// ```
        fn h2 => Text::h2
    }

    reactive_text_el! {
        /// Returns a reactive h3 element.
        ///
        /// Internally it wraps a `<h3>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let h3 = dapp.h3("Hello, {}!", input.text(), Some("Waiting for your name..."));
        /// }
        /// ```
        fn h3 => Text::h3
    }

    reactive_text_el! {
        /// Returns a reactive h4 element.
        ///
        /// Internally it wraps a `<h4>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let h4 = dapp.h4("Hello, {}!", input.text(), Some("Waiting for your name..."));
        /// }
        /// ```
        fn h4 => Text::h4
    }

    reactive_text_el! {
        /// Returns a reactive h5 element.
        ///
        /// Internally it wraps a `<h5>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let h5 = dapp.h5("Hello, {}!", input.text(), Some("Waiting for your name..."));
        /// }
        /// ```
        fn h5 => Text::h5
    }

    reactive_text_el! {
        /// Returns a reactive p element.
        ///
        /// Internally it wraps a `<p>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let p = dapp.p("Hello, {}!", input.text(), Some("Waiting for your name..."));
        /// }
        /// ```
        fn p => Text::p
    }

    reactive_text_el! {
        /// Returns a reactive div element.
        ///
        /// Internally it wraps a `<div>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let div = dapp.div("Hello, {}!", input.text(), Some("Waiting for your name..."));
        /// }
        /// ```
        fn div => Text::div
    }

    reactive_text_el! {
        /// Returns a reactive Title element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h1>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let title = dapp.title("Hello, {}!", input.text(), None);
        /// }
        /// ```
        fn title => Text::h1
    }

    reactive_text_el! {
        /// Returns a reactive Subtitle element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<div>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// It can be placed after any semantic header element
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let subtitle = dapp.subtitle("Hello, {}!", input.text(), None);
        /// }
        /// ```
        fn subtitle => Text::div
    }

    reactive_text_el! {
        /// Returns a reactive element that styles a date.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<div>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let date_input = dapp.input("What day is it?");
        ///     let date = dapp.title("Hello, today is {}!", date_input.text(), None);
        /// }
        /// ```
        fn date => Text::div
    }

    reactive_text_el! {
        /// Returns a reactive Part element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h2>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let part = dapp.part("Hello, {}!", input.text(), None);
        /// }
        /// ```
        fn part => Text::h2
    }

    reactive_text_el! {
        /// Returns a reactive Chapter element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h3>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let chapter = dapp.chapter("Hello, {}!", input.text(), None);
        /// }
        /// ```
        fn chapter => Text::h3
    }

    reactive_text_el! {
        /// Returns a reactive Paragraph element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h4>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let paragraph = dapp.paragraph("Hello, {}!", input.text(), None);
        /// }
        /// ```
        fn paragraph => Text::h4
    }

    reactive_text_el! {
        /// Returns a reactive Subparagraph element.
        ///
        /// > Semantic Element
        ///
        /// Internally it wraps a `<h5>` tag.
        /// Optionally, it can take an initial value.
        /// If present, the text will be initialized to that initial value,
        /// otherwise the text will be rendered only when the Signal is first dispatched.
        ///
        /// # Example
        /// ```no_run
        /// use dappr::prelude::*;
        /// use wasm_bindgen::prelude::*;
        ///
        /// #[wasm_bindgen(main)]
        /// fn main() {
        ///     let dapp = Dapp::new();
        ///     let input = dapp.input("What is your name?");
        ///     let subparagraph = dapp.subparagraph("Hello, {}!", input.text(), None);
        /// }
        /// ```
        fn subparagraph => Text::h5
    }

    // ---- Raw / sanitized HTML injection ---------------------------------
    // These have different signatures from the text methods above (and the
    // sanitized variants are feature-gated), so they're left hand-written
    // rather than folded into the macros.

    /// Returns a static element that injects Raw HTML in the page.
    ///
    /// > Data Display
    /// Internally it wraps a `<div>` tag that wraps around the injected HTML.
    ///
    /// <div class="warning">This is potentially dangerous, as the HTML injected is not sanitized in any way</div>
    ///
    /// # Example
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(main)]
    /// fn main() {
    ///     let dapp = Dapp::new();
    ///     let html = dapp.html_static("<h1>Injected Title</h1>");
    /// }
    /// ```
    pub fn html_static(&self, raw_html: &str) -> RawHtmlStatic {
        let el = RawHtmlStatic::new(raw_html);
        self.append(el.get_element());
        el
    }

    /// Returns a reactive element that injects Raw HTML in the page.
    ///
    /// > Data Display
    /// Internally it wraps a `<div>` tag that wraps around the injected HTML.
    /// Optionally, it can take an initial value.
    /// If present, the text will be initialized to that initial value,
    /// otherwise the text will be rendered only when the Signal is first dispatched.
    ///
    /// <div class="warning">This is potentially dangerous, as the HTML injected is not sanitized in any way.</div>
    ///
    /// # Example
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(main)]
    /// fn main() {
    ///     let dapp = Dapp::new();
    ///     let html_input = dapp.input("Html to inject");
    ///     let html = dapp.html("{}", html_input.text(), Some("Injected code goes here!"));
    /// }
    /// ```
    pub fn html<T: Display + Clone + 'static>(
        &self,
        template: &str,
        signal: Signal<T>,
        init: Option<&str>,
    ) -> RawHtml {
        let el = RawHtml::new(template, signal, init);
        self.append(el.get_element());
        el
    }

    /// Returns a reactive static that injects sanitized HTML in the page.
    ///
    /// > Data Display
    ///
    /// Internally it wraps a `<div>` tag that wraps around the injected HTML.
    /// It takes a [`Sanitize`] struct to specify the sanification level.
    ///
    /// <div class="warning">This element requires the following feature to be activted: <b>sanitizehtml</b></div>
    ///
    /// # Example
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(main)]
    /// fn main() {
    ///     let dapp = Dapp::new();
    ///     # #[cfg(any(feature = "sanitizehtml", doc, test))]
    ///     let html = dapp.sanitized_html_static(
    ///         "Example of sanitized HTML which removes also <a href='#'>links</a>.",
    ///         Sanitize::Restricted
    ///     );
    /// }
    /// ```
    #[cfg(any(feature = "sanitizehtml", doc, test))]
    pub fn sanitized_html_static(&self, raw_html: &str, sanitize: Sanitize) -> RawHtmlStatic {
        let el = RawHtmlStatic::sanitized(raw_html, sanitize);
        self.append(el.get_element());
        el
    }

    /// Returns a reactive element that injects sanitized HTML in the page.
    ///
    /// > Data Display
    ///
    /// Internally it wraps a `<div>` tag that wraps around the injected HTML.
    /// Optionally, it can take an initial value.
    /// If present, the text will be initialized to that initial value,
    /// otherwise the text will be rendered only when the Signal is first dispatched.
    /// It takes a [`Sanitize`] struct to specify the sanification level.
    ///
    /// <div class="warning">This element requires the following feature to be activted: <b>sanitizehtml</b></div>
    ///
    /// # Example
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(main)]
    /// fn main() {
    ///     let dapp = Dapp::new();
    ///     let html_input = dapp.input("Html to inject");
    ///     # #[cfg(any(feature = "sanitizehtml", doc, test))]
    ///     let html = dapp.sanitized_html(
    ///         "{}", html_input.text(),
    ///         Some("Injected code goes here!"),
    ///         Sanitize::Basic
    ///     );
    /// }
    /// ```
    #[cfg(any(feature = "sanitizehtml", doc, test))]
    pub fn sanitized_html<T: Display + Clone + 'static>(
        &self,
        template: &str,
        signal: Signal<T>,
        init: Option<&str>,
        sanitize: Sanitize,
    ) -> RawHtml {
        let el = RawHtml::sanitized(template, signal, init, sanitize);
        self.append(el.get_element());
        el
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

/// text! macro: prints a text to the page.
///
/// The `text!` maro iutputs a text to the page. It accepts various paraeters,
/// and it can handle both static and responsive texts.
///
/// # Examples
///
/// Text without specifiers:
/// ```no_run
/// use dappr::prelude::*;
/// use wasm_bindgen::prelude::*;
///
/// #[wasm_bindgen(main)]
/// pub fn main() {
///     dapp!(dapp, {
///         text!("Welcome to dappr!"); // Static text
///         let input = dapp.input("What's your name?");
///         text!("Hello, {}!", input.text());  // Responsive text, not initialized
///                                             // The text appears only when the input is initialized
///         // The following is initialized text
///         text!(
///             "Text in input: {}", // This appears only when the input is updated
///             input.text(),
///             "This text will be updated when you type your name" // Initial text
///         );
///     });
/// }
/// ```
///
/// Above you can see the three main kinds of `text!`:
/// - *Static text*: This is always on the page.
/// - *Responsive, un-initialized text*: This text appears when the signal it contains gets dispatched.
/// - *Responsive, initialized text*: This text has two parts,
/// one that is displayed up until the signal it contains gets dispatched, and another one that appears after.
///
/// *Notice* that the texts that appears after the Signal is dispatched doesn't need to appear inside the
///
/// ```no_run
/// use dappr::prelude::*;
/// use wasm_bindgen::prelude::*;
///
/// #[wasm_bindgen(main)]
/// pub fn main() {
///     dapp!(dapp, {
///         let input = dapp.input("What's your name?");
///         text!(
///             "Finally, you wrote something!", // The template does not carry the Signal
///             input.text(),
///             "This text will be updated when you type your name" // Initial text
///         );
///     });
/// }
/// ```
///
/// ### Specifiers
///
/// An example with specifiers, they can be static, responsive un-initialized, and responsive initialized:
/// ```no_run
/// use dappr::prelude::*;
/// use wasm_bindgen::prelude::*;
///
/// #[wasm_bindgen(main)]
/// pub fn main() {
///     dapp!(dapp, {
///         text!("<b>Welcome to dappr!<b>", _html); // Static raw HTML, injected into the page
///         let input = dapp.input("Enter some HTML code");
///         // The following two can be very dangerous, but we will wrap them in `<pre>`
///         //    to mitigate a little the effects,although `<pre>` can easily be hijacked.
///         text!("<pre>{}</pre>", input.text());  // Responsive raw HTML, not initialized
///                                             // The text appears only when the input is initialized
///         // The following is initialized text, with SANITIZED HTML
///         // For this to compile, there is need of the `sanitizehtml` feature
///         text!(
///             "Sanitized HTML: {}",
///             input.text(),
///             "The HTML code injected here will be totally stripped off." // Initial text
///         );
///     });
/// }
/// ```
/// ### Specifiers list
/// > Remeber the underscore `_` for the specifiers!
///
/// **HTML-related**
/// - `_h1`, `_h2`, `_h3`, `_h4`, `_h5`
/// - `_div`, `_p`
///
/// **Semantic**
/// - `_title`, `_part`, `_chapter`, `_paragraph`, `_subparagraph`: these roughly correspond to h1..h5.
/// - `_subtitle`: can be placed under any semantic title above.
/// - `_date`: styles a date.
///
/// **Data Display**
/// - `_html`: injects HTML on the page. If followed by a [`Sanitize`] specifier, it sanitize the HTML before injection.
/// - `_md`: renders the text as Markdown (see [`Dapp::markdown`]). Works with a template and a signal too.
/// - `_latex`: renders the text as a LaTeX equation (see [`Dapp::latex`]). Works with a template and a signal too.
#[macro_export]
macro_rules! text {
    ($text:expr) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.text_static($text);
        });
    };
    ($text:expr, _h1) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h1_static($text);
        });
    };
    ($text:expr, _h2) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h2_static($text);
        });
    };
    ($text:expr, _h3) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h3_static($text);
        });
    };
    ($text:expr, _h4) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h4_static($text);
        });
    };
    ($text:expr, _h5) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h5_static($text);
        });
    };
    ($text:expr, _p) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.p_static($text);
        });
    };
    ($text:expr, _div) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.div_static($text);
        });
    };
    ($text:expr, _title) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.title_static($text);
        });
    };
    ($text:expr, _subtitle) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.subtitle_static($text);
        });
    };
    ($text:expr, _date) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.date_static($text);
        });
    };
    ($text:expr, _part) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.part_static($text);
        });
    };
    ($text:expr, _chapter) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.chapter_static($text);
        });
    };
    ($text:expr, _paragraph) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.paragraph_static($text);
        });
    };
    ($text:expr, _subparagraph) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.subparagraph_static($text);
        });
    };
    ($text:expr, _md) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.markdown($text);
        });
    };
    ($text:expr, _latex) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.latex($text);
        });
    };
    ($text:expr, _html) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.html_static($text);
        });
    };
    //#[cfg(any(feature = "sanitizehtml", doc, test))]
    ($text:expr, _html, $sanitize:expr) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.sanitized_html_static($text, $sanitize);
        });
    };
    ($template:expr, $signal:expr) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.text($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _h1) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h1($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _h2) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h2($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _h3) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h3($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _h4) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h4($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _h5) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h5($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _p) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.p($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _div) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.div($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _title) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.title($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _subtitle) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.subtitle($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _date) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.date($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _part) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.part($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _chapter) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.chapter($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _paragraph) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.paragraph($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _subparagraph) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.subparagraph($template, $signal, None);
        });
    };
    ($template:expr, $signal:expr, _md) => {
        $crate::app::with_current(|dapp_instance| {
            let template = ::std::string::String::from($template);
            dapp_instance
                .markdown(($signal).map(move |value| template.replace("{}", &value.to_string())));
        });
    };
    ($template:expr, $signal:expr, _latex) => {
        $crate::app::with_current(|dapp_instance| {
            let template = ::std::string::String::from($template);
            dapp_instance
                .latex(($signal).map(move |value| template.replace("{}", &value.to_string())));
        });
    };
    ($template:expr, $signal:expr, _html) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.html($template, $signal, None);
        });
    };
    //#[cfg(any(feature = "sanitizehtml", doc, test))]
    ($template:expr, $signal:expr, _html, $sanitize:expr) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.sanitized_html($template, $signal, None, $sanitize);
        });
    };
    ($template:expr, $signal:expr, $init:expr) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.text($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _h1) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h1($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _h2) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h2($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _h3) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h3($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _h4) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h4($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _h5) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.h5($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _p) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.p($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _div) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.div($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _title) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.title($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _subtitle) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.subtitle($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _date) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.date($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _part) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.part($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _chapter) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.chapter($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _paragraph) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.paragraph($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _subparagraph) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.subparagraph($template, $signal, Some($init));
        });
    };
    ($template:expr, $signal:expr, $init:expr, _html) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.html($template, $signal, Some($init));
        });
    };
    //#[cfg(any(feature = "sanitizehtml", doc, test))]
    ($template:expr, $signal:expr, $init:expr, _html, $sanitize:expr) => {
        $crate::app::with_current(|dapp_instance| {
            dapp_instance.sanitized_html($template, $signal, Some($init), $sanitize);
        });
    };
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

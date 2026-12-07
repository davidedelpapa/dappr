//! Raw HTML on the page: [`RawHtml`], which can follow a Signal, and
//! [`RawHtmlStatic`].
use crate::communication::signals::Signal;
use crate::framework::dom;
use crate::framework::traits::Component;
#[cfg(feature = "sanitizehtml")]
use sanitize_html::rules::predefined::{BASIC, DEFAULT, RELAXED, RESTRICTED, UNTRUSTED};
#[cfg(feature = "sanitizehtml")]
use sanitize_html::sanitize_str;
use std::fmt::Display;
use web_sys::HtmlElement;

/// Sanitize level
///
/// This enum allows for various levels of sanitizing the [`RawHtml`] and
/// [`RawHtmlStatic`] components when the HTML is passed by the user.
pub enum Sanitize {
    /// Default no sanitizing
    None,
    /// Basic allows a variety of markup including formatting elements, links, and lists.
    #[cfg(any(feature = "sanitizehtml", doc))]
    Basic,
    /// Relaxed allows an even wider variety of markup, including images and tables.
    #[cfg(any(feature = "sanitizehtml", doc))]
    Relaxed,
    /// Restricted allows only very simple inline markup. No links, images, or block elements.
    #[cfg(any(feature = "sanitizehtml", doc))]
    Restricted,
    /// Untrusted removes all tags but text emphasizing and links
    #[cfg(any(feature = "sanitizehtml", doc))]
    Untrusted,
    /// RemoveAll removes all tags, leaving just the text (*de facto* it removes all html)
    #[cfg(any(feature = "sanitizehtml", doc))]
    RemoveAll,
}

impl Sanitize {
    /// `html` with what this level does not allow taken out.
    fn apply(&self, html: String) -> String {
        match self {
            Sanitize::None => html,
            #[cfg(feature = "sanitizehtml")]
            Sanitize::RemoveAll => {
                sanitize_str(&DEFAULT, &html).expect("Failed Sanitize::RemoveAll")
            }
            #[cfg(feature = "sanitizehtml")]
            Sanitize::Basic => sanitize_str(&BASIC, &html).expect("Failed Sanitize::Basic"),
            #[cfg(feature = "sanitizehtml")]
            Sanitize::Relaxed => sanitize_str(&RELAXED, &html).expect("Failed Sanitize::Relaxed"),
            #[cfg(feature = "sanitizehtml")]
            Sanitize::Restricted => {
                sanitize_str(&RESTRICTED, &html).expect("Failed Sanitize::Restricted")
            }
            #[cfg(feature = "sanitizehtml")]
            Sanitize::Untrusted => {
                sanitize_str(&UNTRUSTED, &html).expect("Failed Sanitize::Untrusted")
            }
        }
    }
}

/// The RawHtml component
/// ## Description
/// The `RawHtml` component outputs raw HTML code inside the app
///
/// ## Usage
///
/// ```no_run
/// # use dappr::prelude::*;
/// RawHtml::new("<h1>This is an example of Raw HTML with substitution: {}</h1>", Signal::new(0usize), None);
/// ```
pub struct RawHtml {
    el: HtmlElement,
}

impl RawHtml {
    /// ## Sanitized Html
    /// Using the feature `sanitizehtml` we have access to the RawHtml::sanitized constructor which takes
    /// a raw Html *&str* and a *Sanitize* enum that specifies the level of sanitization.
    /// This is useful to parse the input from the user or untrusted sources.
    ///
    /// This component uses the crate [sanitize_html](https://crates.io/crates/sanitize_html) under the hood.
    ///
    /// With the feature on, calling `sanitized` adds about 550 KiB gzipped to
    /// the app's wasm, even with `Sanitize::None`: the sanitizer is a full HTML
    /// parser. HTML that is part of your app needs no sanitizing; `new` shows
    /// it as it is.
    ///
    /// ### Usage
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// RawHtml::sanitized(
    ///     "<h1>This is an example of sanitized HTML with substitution: {}</h1>",
    ///     Signal::new(String::new()),
    ///     Some("Initial render"),
    ///     Sanitize::None, // Does not apply Sanitize
    /// );
    /// ```
    /// Check [Sanitize] for more options.
    pub fn sanitized<T: Display + Clone + 'static>(
        template: &str,
        signal: Signal<T>,
        initial_render: Option<&str>,
        sanitize: Sanitize,
    ) -> RawHtml {
        Self::showing(template, signal, initial_render, move |html| {
            sanitize.apply(html)
        })
    }
    pub fn new<T: Display + Clone + 'static>(
        template: &str,
        signal: Signal<T>,
        initial_render: Option<&str>,
    ) -> RawHtml {
        // Not through `sanitized`, even with `Sanitize::None`: that would link
        // in the whole sanitizer, about 550 KiB gzipped, though nothing here
        // sanitizes.
        Self::showing(template, signal, initial_render, |html| html)
    }

    /// The HTML of `template`, with the signal's value in place of `{}`,
    /// passed through `prepare` each time before it is shown.
    fn showing<T: Display + Clone + 'static>(
        template: &str,
        signal: Signal<T>,
        initial_render: Option<&str>,
        prepare: impl Fn(String) -> String + 'static,
    ) -> RawHtml {
        let div_element = dom::create_element("div");
        if let Some(initial_content) = initial_render {
            div_element.set_inner_html(&prepare(initial_content.to_string()));
        }

        let template_owned = template.to_string();
        let div_element_cloned = div_element.clone();
        // The link to the signal lasts while the element is on the page.
        dom::bind(
            &div_element,
            signal.subscribe(move |new_value| {
                let content = template_owned.replace("{}", &new_value.to_string());
                div_element_cloned.set_inner_html(&prepare(content));
            }),
        );
        RawHtml { el: div_element }
    }
}

impl Component for RawHtml {
    fn get_element(&self) -> &HtmlElement {
        &self.el
    }
}

/// The RawHtmlStatic component
/// ## Description
/// The `RawHtmlStatic` component outputs raw HTML code inside the app.
/// This is the non-reactive version of RawHtml.
///
/// ## Usage
///
/// ```no_run
/// # use dappr::prelude::*;
/// RawHtmlStatic::new("<h1>This is an example of Raw HTML</h1>");
/// ```
pub struct RawHtmlStatic {
    el: HtmlElement,
}

impl RawHtmlStatic {
    /// ## Sanitized Html
    /// Using the feature `sanitizehtml` we have access to the RawHtmlStatic::sanitized constructor which takes
    /// a raw Html *&str* and a *Sanitize* enum that specifies the level of sanitization.
    /// This is useful to parse the input from the user or untrusted sources.
    ///
    /// This component uses the crate [sanitize_html](https://crates.io/crates/sanitize_html) under the hood.
    ///
    /// With the feature on, calling `sanitized` adds about 550 KiB gzipped to
    /// the app's wasm, even with `Sanitize::None`: the sanitizer is a full HTML
    /// parser. HTML that is part of your app needs no sanitizing; `new` shows
    /// it as it is.
    ///
    /// ### Usage
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// RawHtmlStatic::sanitized(
    ///     "<h1>This is an example of sanitized HTML</h1>",
    ///     Sanitize::None, // Does not apply Sanitize
    /// );
    /// ```
    /// Check [Sanitize] for more options.
    pub fn sanitized(raw_html: &str, sanitize: Sanitize) -> RawHtmlStatic {
        Self::new(&sanitize.apply(raw_html.to_string()))
    }
    pub fn new(raw_html: &str) -> RawHtmlStatic {
        // Not through `sanitized`: see `RawHtml::new`.
        let div_element = dom::create_element("div");
        div_element.set_inner_html(raw_html);
        RawHtmlStatic { el: div_element }
    }
}

impl Component for RawHtmlStatic {
    fn get_element(&self) -> &HtmlElement {
        &self.el
    }
}

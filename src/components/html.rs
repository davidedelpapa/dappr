//! Raw HTML on the page: [`RawHtml`], showing a fixed string or following
//! a Signal.
use crate::communication::IntoSignal;
use crate::framework::dom;
use crate::framework::traits::Component;
#[cfg(feature = "sanitize")]
use sanitize_html::rules::predefined::{BASIC, DEFAULT, RELAXED, RESTRICTED, UNTRUSTED};
#[cfg(feature = "sanitize")]
use sanitize_html::sanitize_str;
use web_sys::HtmlElement;

/// How much of the HTML given to
/// [`sanitized_html`](crate::app::Dapp::sanitized_html) to keep: the
/// levels other than `None` need the `sanitize` feature.
///
/// More levels may be added in a minor release, so a `match` on it needs a
/// `_` arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Sanitize {
    /// Default no sanitizing
    None,
    /// Basic allows a variety of markup including formatting elements, links, and lists.
    #[cfg(any(feature = "sanitize", doc))]
    Basic,
    /// Relaxed allows an even wider variety of markup, including images and tables.
    #[cfg(any(feature = "sanitize", doc))]
    Relaxed,
    /// Restricted allows only very simple inline markup. No links, images, or block elements.
    #[cfg(any(feature = "sanitize", doc))]
    Restricted,
    /// Untrusted removes all tags but text emphasizing and links
    #[cfg(any(feature = "sanitize", doc))]
    Untrusted,
    /// RemoveAll removes all tags, leaving just the text (*de facto* it removes all html)
    #[cfg(any(feature = "sanitize", doc))]
    RemoveAll,
}

impl Sanitize {
    /// `html` with what this level does not allow taken out.
    fn apply(&self, html: String) -> String {
        match self {
            Sanitize::None => html,
            #[cfg(feature = "sanitize")]
            Sanitize::RemoveAll => {
                sanitize_str(&DEFAULT, &html).expect("Failed Sanitize::RemoveAll")
            }
            #[cfg(feature = "sanitize")]
            Sanitize::Basic => sanitize_str(&BASIC, &html).expect("Failed Sanitize::Basic"),
            #[cfg(feature = "sanitize")]
            Sanitize::Relaxed => sanitize_str(&RELAXED, &html).expect("Failed Sanitize::Relaxed"),
            #[cfg(feature = "sanitize")]
            Sanitize::Restricted => {
                sanitize_str(&RESTRICTED, &html).expect("Failed Sanitize::Restricted")
            }
            #[cfg(feature = "sanitize")]
            Sanitize::Untrusted => {
                sanitize_str(&UNTRUSTED, &html).expect("Failed Sanitize::Untrusted")
            }
        }
    }
}

/// Raw HTML on the page, inserted as it is (or sanitized first, with
/// [`sanitized_html`](crate::app::Dapp::sanitized_html)). It shows a fixed
/// string, or follows a Signal: the current value from the start, and
/// each new one as it comes.
///
/// [`html`](crate::app::Dapp::html) makes one and puts it on the page.
///
/// ```no_run
/// # use dappr::prelude::*;
/// let clicks = Signal::new(0usize);
/// let heading = RawHtml::new(live!("<h1>Clicked <em>{}</em> times</h1>", clicks));
/// ```
#[derive(Clone)]
pub struct RawHtml {
    el: HtmlElement,
}

impl RawHtml {
    /// A `<div>` holding `html`, sanitized with `sanitize` first.
    #[doc(hidden)]
    pub fn sanitized(html: impl IntoSignal<String>, sanitize: Sanitize) -> RawHtml {
        Self::showing(html, move |html| sanitize.apply(html.to_string()))
    }

    /// A `<div>` holding `html`, inserted as it is.
    #[doc(hidden)]
    pub fn new(html: impl IntoSignal<String>) -> RawHtml {
        // Not through `sanitized`, even with `Sanitize::None`: that would link
        // in the whole sanitizer, about 550 KiB gzipped, though nothing here
        // sanitizes.
        Self::showing(html, |html| html.to_string())
    }

    fn showing(
        html: impl IntoSignal<String>,
        prepare: impl Fn(&str) -> String + 'static,
    ) -> RawHtml {
        let el = dom::create_element("div");
        let target = el.clone();
        dom::follow(&el, "html", html.into_signal(), move |html| {
            target.set_inner_html(&prepare(html))
        });
        RawHtml { el }
    }
}

crate::framework::traits::debug_as_component!(RawHtml);

impl Component for RawHtml {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

//! The [`Link`]: a line of text that opens an address.
use crate::communication::IntoSignal;
use crate::framework::dom;
use crate::framework::traits::Component;
use web_sys::HtmlElement;

/// A link on a line of its own: what [`Dapp::link`](crate::app::Dapp::link)
/// returns.
#[derive(Clone)]
pub struct Link {
    el: HtmlElement,
}

impl Link {
    /// A link to `href` that reads `label`.
    pub(crate) fn new(label: impl IntoSignal<String>, href: impl IntoSignal<String>) -> Self {
        let el = dom::create_element("a");
        el.set_class_name(crate::DAPPR_STYLE::dappr_link);
        let target = el.clone();
        dom::follow(&el, "text", label.into_signal(), move |label| {
            target.set_text_content(Some(label))
        });
        let target = el.clone();
        dom::follow(&el, "href", href.into_signal(), move |href| {
            // The address may come from the data, so it is checked. Without
            // one, an <a> is plain text: no click, no stop for the keyboard.
            let _ = if safe_href(href) {
                target.set_attribute("href", href.trim())
            } else {
                target.remove_attribute("href")
            };
        });
        Link { el }
    }
}

crate::framework::traits::debug_as_component!(Link);

impl Component for Link {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

/// Whether an address from the data is safe to link to: `http:`, `https:`,
/// `mailto:`, or one on the same site. Anything else, such as
/// `javascript:`, could run code on the page.
pub(crate) fn safe_href(href: &str) -> bool {
    let href = href.trim();
    if href.is_empty() {
        return false;
    }
    match href.find([':', '/', '?', '#']) {
        Some(at) if href[at..].starts_with(':') => matches!(
            href[..at].to_ascii_lowercase().as_str(),
            "http" | "https" | "mailto"
        ),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_safe_addresses_become_links() {
        for good in [
            "https://crates.io/crates/serde",
            "http://example.com",
            "  HTTPS://example.com ",
            "mailto:someone@example.com",
            "/crates/serde",
            "crates/serde?tab=versions",
            "#top",
            "//example.com/x",
            "?crate=serde",
        ] {
            assert!(safe_href(good), "{good}");
        }
        for bad in [
            "javascript:alert(1)",
            " JavaScript:alert(1)",
            "java\tscript:alert(1)",
            "\u{1}javascript:alert(1)",
            "data:text/html,<script>alert(1)</script>",
            "vbscript:msgbox",
            "file:///etc/passwd",
            "",
            "   ",
        ] {
            assert!(!safe_href(bad), "{bad:?}");
        }
    }
}

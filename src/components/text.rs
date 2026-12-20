//! [`Text`]: a title, heading, paragraph or caption showing a fixed text or
//! following a Signal.
use crate::communication::IntoSignal;
use crate::framework::dom;
use crate::framework::traits::Component;
use web_sys::HtmlElement;

/// Text on the page: what [`title`](crate::app::Dapp::title),
/// [`header`](crate::app::Dapp::header), [`text`](crate::app::Dapp::text)
/// and the other text methods (and their macros) return.
///
/// It shows a fixed text, or follows a Signal: the current value from the
/// start, and each new one as it comes.
#[derive(Clone)]
pub struct Text {
    el: HtmlElement,
}

impl Text {
    /// A `<tag>` (with `class`, if any) showing `text`.
    pub(crate) fn new(tag: &str, class: Option<&str>, text: impl IntoSignal<String>) -> Self {
        let el = dom::create_element(tag);
        if let Some(class) = class {
            el.set_class_name(class);
        }
        let target = el.clone();
        dom::follow(&el, "text", text.into_signal(), move |text| {
            target.set_text_content(Some(text))
        });
        Text { el }
    }
}

crate::framework::traits::debug_as_component!(Text);

impl Component for Text {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

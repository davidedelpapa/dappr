//! [`Notice`]: a coloured box that tells the user something went wrong, needs
//! care, is worth knowing, or went well.
use crate::communication::IntoSignal;
use crate::framework::dom;
use crate::framework::traits::Component;
use web_sys::HtmlElement;

/// A notice on the page: what [`error`](crate::app::Dapp::error),
/// [`warning`](crate::app::Dapp::warning), [`info`](crate::app::Dapp::info)
/// and [`success`](crate::app::Dapp::success) return.
///
/// It shows a fixed text, or follows a Signal, as [`Text`](super::text::Text)
/// does. Line breaks in the text are kept.
#[derive(Clone)]
pub struct Notice {
    el: HtmlElement,
}

/// The four kinds of notice. Each has its own colour and icon, and the
/// matching role for screen readers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoticeKind {
    Error,
    Warning,
    Info,
    Success,
}

impl Notice {
    pub(crate) fn new(kind: NoticeKind, text: impl IntoSignal<String>) -> Self {
        use crate::DAPPR_STYLE as css;
        let (class, role) = match kind {
            // An error is announced at once; the others when the reader is idle.
            NoticeKind::Error => (css::dappr_notice_error, "alert"),
            NoticeKind::Warning => (css::dappr_notice_warning, "status"),
            NoticeKind::Info => (css::dappr_notice_info, "status"),
            NoticeKind::Success => (css::dappr_notice_success, "status"),
        };
        let el = dom::create_element("div");
        el.set_class_name(&format!("{} {class}", css::dappr_notice));
        el.set_attribute("role", role)
            .expect("Failed to build the notice");
        let target = el.clone();
        dom::follow(&el, "text", text.into_signal(), move |text| {
            target.set_text_content(Some(text))
        });
        Notice { el }
    }
}

crate::framework::traits::debug_as_component!(Notice);

impl Component for Notice {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

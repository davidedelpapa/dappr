//! Text on the page: titles, headers, paragraphs, captions and raw HTML,
//! and the macros that write them.
//!
//! Every method takes a fixed text or a Signal to follow:
//!
//! | Method | Macro | Shows |
//! |---|---|---|
//! | [`title`](Dapp::title) | [`title!`](crate::title) | the page's title (`<h1>`) |
//! | [`subtitle`](Dapp::subtitle) | [`subtitle!`](crate::subtitle) | a muted line under the title |
//! | [`header`](Dapp::header) | [`header!`](crate::header) | a section heading (`<h2>`) |
//! | [`subheader`](Dapp::subheader) | [`subheader!`](crate::subheader) | a smaller heading (`<h3>`) |
//! | [`text`](Dapp::text) | [`text!`](crate::text) | a paragraph |
//! | [`caption`](Dapp::caption) | [`caption!`](crate::caption) | small muted text, under a chart or a table |
//! | [`link`](Dapp::link) | — | a link on a line of its own |
//! | `markdown` | `markdown!` | Markdown (the `markdown` feature) |
//! | `latex` | `latex!` | an equation (the `latex` feature) |
//! | [`html`](Dapp::html) | — | raw HTML, as it is |
//! | [`sanitized_html`](Dapp::sanitized_html) | — | HTML, sanitized first |
//!
//! Notices (`error`, `warning`, `info`, `success`) are text too, in a
//! coloured box: see [`notices`](crate::app::notices).
//!
//! A macro writes to the current container: the one being filled by
//! [`with`](Dapp::with), otherwise the page. `header!(x)` is
//! `<current container>.header(x)`. A string literal is a template, as in
//! `println!`: `{name}` fills in a variable, and each `{}` the next Signal
//! after it, followed from then on (see [`live!`](crate::live)).
use crate::app::Dapp;
use crate::communication::IntoSignal;
use crate::components::html::RawHtml;
#[cfg(any(feature = "sanitize", doc, test))]
use crate::components::html::Sanitize;
use crate::components::link::Link;
use crate::components::text::Text;
use crate::framework::traits::Component;

/// Text
impl Dapp {
    fn add_text(&self, tag: &str, class: Option<&str>, text: impl IntoSignal<String>) -> Text {
        let el = Text::new(tag, class, text);
        self.append(el.element());
        el
    }

    /// The page's title (an `<h1>`): fixed text, or a Signal to follow.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.title("Orders explorer");
    /// ```
    pub fn title(&self, text: impl IntoSignal<String>) -> Text {
        self.add_text("h1", None, text)
    }

    /// A muted line under the title, saying what the page is for.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.title("Orders explorer");
    /// dapp.subtitle("Sixty orders from the spring, by region and product");
    /// ```
    pub fn subtitle(&self, text: impl IntoSignal<String>) -> Text {
        self.add_text("p", Some(crate::DAPPR_STYLE::dappr_subtitle), text)
    }

    /// A section heading (an `<h2>`).
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let region = dapp.select("Region", &["North", "South"]).value();
    /// dapp.header(region.map(|r| format!("Sales in the {r}")));
    /// ```
    pub fn header(&self, text: impl IntoSignal<String>) -> Text {
        self.add_text("h2", None, text)
    }

    /// A smaller heading (an `<h3>`), within a section or a sidebar.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.sidebar().subheader("Filters");
    /// ```
    pub fn subheader(&self, text: impl IntoSignal<String>) -> Text {
        self.add_text("h3", None, text)
    }

    /// A paragraph of text: fixed, or a Signal to follow. Numbers and
    /// Signals of numbers are written as `format!("{}")` writes them.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let name = dapp.text_input("Name").with_value("Ada");
    /// dapp.text("Type a name above.");
    /// dapp.text(name.value().map(|n| format!("Hello, {n}!")));
    /// dapp.text(live!("Hello, {}!", name.value())); // the same
    /// ```
    pub fn text(&self, text: impl IntoSignal<String>) -> Text {
        self.add_text("p", None, text)
    }

    /// Small muted text: what a chart or a table shows, where the data
    /// comes from.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.caption("Source: the 2026 orders export.");
    /// ```
    pub fn caption(&self, text: impl IntoSignal<String>) -> Text {
        self.add_text("p", Some(crate::DAPPR_STYLE::dappr_caption), text)
    }

    /// A link on a line of its own, which reads `label` and opens `href`:
    /// fixed texts, or Signals to follow.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.link("Dappr on GitHub", "https://github.com/davidedelpapa/dappr");
    ///
    /// let name = dapp.text_input("Crate").with_value("serde").value();
    /// dapp.link(
    ///     live!("{} on crates.io", name),
    ///     name.map(|name| format!("https://crates.io/crates/{name}")),
    /// );
    /// ```
    ///
    /// The address may come from the data: `http:`, `https:` and `mailto:`
    /// ones become links, and so do those on the same site (`report.html`,
    /// `?tab=versions`, `#top`). Without an address, or with any other, such
    /// as `javascript:`, only the label shows, as plain text.
    ///
    /// The page opens in the app's place, as links do. For a new tab, chain
    /// `.set_attribute("target", "_blank")`. For links within a text, use
    /// `markdown`; for the cells of a table,
    /// [`Table::link`](crate::components::table::Table::link).
    pub fn link(&self, label: impl IntoSignal<String>, href: impl IntoSignal<String>) -> Link {
        let el = Link::new(label, href);
        self.append(el.element());
        el
    }

    /// Raw HTML, inserted as it is: a fixed string or a Signal to follow.
    ///
    /// The browser runs whatever it contains, so never pass it text that
    /// came from a user or from the network: for that, use
    /// [`sanitized_html`](Dapp::sanitized_html), or `markdown`, which never
    /// lets markup through.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// dapp.html("<p>Made with <strong>Dappr</strong></p>");
    /// ```
    pub fn html(&self, html: impl IntoSignal<String>) -> RawHtml {
        let el = RawHtml::new(html);
        self.append(el.element());
        el
    }

    /// Raw HTML, sanitized first: `sanitize` says how much markup to keep.
    /// Needs the `sanitize` feature.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let comment = dapp.text_input("Comment");
    /// dapp.sanitized_html(comment.value(), Sanitize::Untrusted);
    /// ```
    #[cfg(any(feature = "sanitize", doc, test))]
    pub fn sanitized_html(&self, html: impl IntoSignal<String>, sanitize: Sanitize) -> RawHtml {
        let el = RawHtml::sanitized(html, sanitize);
        self.append(el.element());
        el
    }
}

/// Adds the page's title to the current container: the one being filled by
/// [`with`](crate::app::Dapp::with), otherwise the page. It is
/// [`title`](crate::app::Dapp::title) without naming the container, and
/// returns what that returns.
///
/// - `title!(text)`: fixed text, or a Signal to follow.
/// - `title!("template", signals..)`: a template as in `println!`, whose
///   `{}`s are filled in by the Signals that follow it, kept up to date (see
///   [`live!`](crate::live)). `{name}` fills in a variable, once; a lone
///   literal is a template too.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let region = Signal::new("North".to_string());
/// # let count = Signal::new(3);
/// # let user = "Ada";
/// title!("Orders explorer");
/// title!("Orders in the {}", region);
/// ```
#[macro_export]
macro_rules! title {
    ($fmt:literal $(, $signal:expr)* $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.title($crate::live!($fmt $(, $signal)*)))
    };
    ($text:expr $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.title($text))
    };
}

/// Adds a muted line under the title to the current container: the one
/// being filled by [`with`](crate::app::Dapp::with), otherwise the page. It
/// is [`subtitle`](crate::app::Dapp::subtitle) without naming the container,
/// and returns what that returns.
///
/// - `subtitle!(text)`: fixed text, or a Signal to follow.
/// - `subtitle!("template", signals..)`: a template as in `println!`, whose
///   `{}`s are filled in by the Signals that follow it, kept up to date (see
///   [`live!`](crate::live)). `{name}` fills in a variable, once; a lone
///   literal is a template too.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let region = Signal::new("North".to_string());
/// # let count = Signal::new(3);
/// # let user = "Ada";
/// subtitle!("Sixty orders from the spring");
/// subtitle!("{} orders shown", count);
/// ```
#[macro_export]
macro_rules! subtitle {
    ($fmt:literal $(, $signal:expr)* $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.subtitle($crate::live!($fmt $(, $signal)*)))
    };
    ($text:expr $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.subtitle($text))
    };
}

/// Adds a section heading to the current container: the one being filled by
/// [`with`](crate::app::Dapp::with), otherwise the page. It is
/// [`header`](crate::app::Dapp::header) without naming the container, and
/// returns what that returns.
///
/// - `header!(text)`: fixed text, or a Signal to follow.
/// - `header!("template", signals..)`: a template as in `println!`, whose
///   `{}`s are filled in by the Signals that follow it, kept up to date (see
///   [`live!`](crate::live)). `{name}` fills in a variable, once; a lone
///   literal is a template too.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let region = Signal::new("North".to_string());
/// # let count = Signal::new(3);
/// # let user = "Ada";
/// header!("Sales");
/// header!("Sales in the {}", region);
/// ```
#[macro_export]
macro_rules! header {
    ($fmt:literal $(, $signal:expr)* $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.header($crate::live!($fmt $(, $signal)*)))
    };
    ($text:expr $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.header($text))
    };
}

/// Adds a smaller heading to the current container: the one being filled by
/// [`with`](crate::app::Dapp::with), otherwise the page. It is
/// [`subheader`](crate::app::Dapp::subheader) without naming the container,
/// and returns what that returns.
///
/// - `subheader!(text)`: fixed text, or a Signal to follow.
/// - `subheader!("template", signals..)`: a template as in `println!`, whose
///   `{}`s are filled in by the Signals that follow it, kept up to date (see
///   [`live!`](crate::live)). `{name}` fills in a variable, once; a lone
///   literal is a template too.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let region = Signal::new("North".to_string());
/// # let count = Signal::new(3);
/// # let user = "Ada";
/// subheader!("By product");
/// subheader!("Top {} products", count);
/// ```
#[macro_export]
macro_rules! subheader {
    ($fmt:literal $(, $signal:expr)* $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.subheader($crate::live!($fmt $(, $signal)*)))
    };
    ($text:expr $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.subheader($text))
    };
}

/// Adds a paragraph to the current container: the one being filled by
/// [`with`](crate::app::Dapp::with), otherwise the page. It is
/// [`text`](crate::app::Dapp::text) without naming the container, and
/// returns what that returns.
///
/// - `text!(text)`: fixed text, or a Signal to follow.
/// - `text!("template", signals..)`: a template as in `println!`, whose
///   `{}`s are filled in by the Signals that follow it, kept up to date (see
///   [`live!`](crate::live)). `{name}` fills in a variable, once; a lone
///   literal is a template too.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let region = Signal::new("North".to_string());
/// # let count = Signal::new(3);
/// # let user = "Ada";
/// text!("Pick a region on the left.");
/// text!("Hello, {user}!"); // a variable, written once
/// text!("{} orders in the {}", count, region); // two Signals, followed
/// ```
#[macro_export]
macro_rules! text {
    ($fmt:literal $(, $signal:expr)* $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.text($crate::live!($fmt $(, $signal)*)))
    };
    ($text:expr $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.text($text))
    };
}

/// Adds small muted text to the current container: the one being filled by
/// [`with`](crate::app::Dapp::with), otherwise the page. It is
/// [`caption`](crate::app::Dapp::caption) without naming the container, and
/// returns what that returns.
///
/// - `caption!(text)`: fixed text, or a Signal to follow.
/// - `caption!("template", signals..)`: a template as in `println!`, whose
///   `{}`s are filled in by the Signals that follow it, kept up to date (see
///   [`live!`](crate::live)). `{name}` fills in a variable, once; a lone
///   literal is a template too.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let region = Signal::new("North".to_string());
/// # let count = Signal::new(3);
/// # let user = "Ada";
/// caption!("Source: the 2026 orders export.");
/// caption!("Updated {} times", count);
/// ```
#[macro_export]
macro_rules! caption {
    ($fmt:literal $(, $signal:expr)* $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.caption($crate::live!($fmt $(, $signal)*)))
    };
    ($text:expr $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.caption($text))
    };
}

/// Adds Markdown to the current container: the one being filled by
/// [`with`](crate::app::Dapp::with), otherwise the page. It is
/// [`markdown`](crate::app::Dapp::markdown) without naming the container.
/// Needs the `markdown` feature.
///
/// - `markdown!(source)`: fixed source, or a Signal to follow. A lone literal
///   is shown as it is, braces and all.
/// - `markdown!("template", signals..)`: a template as in `println!`, whose
///   `{}`s are filled in by the Signals that follow it, kept up to date (see
///   [`live!`](crate::live)). Literal braces are then written `{{` and `}}`.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let total = Signal::new(28.5);
/// markdown!("**Bold**, *italic* and a [link](https://example.com).");
/// markdown!("Total: **{}**", total);
/// ```
#[cfg(feature = "markdown")]
#[macro_export]
macro_rules! markdown {
    ($fmt:literal, $($signal:expr),+ $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.markdown($crate::live!($fmt, $($signal),+)))
    };
    ($source:expr $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.markdown($source))
    };
}

/// Adds an equation in LaTeX to the current container: the one being filled
/// by [`with`](crate::app::Dapp::with), otherwise the page. It is
/// [`latex`](crate::app::Dapp::latex) without naming the container. Needs the
/// `latex` feature.
///
/// - `latex!(source)`: fixed source, or a Signal to follow. A lone literal
///   is shown as it is, braces and all.
/// - `latex!("template", signals..)`: a template as in `println!`, whose
///   `{}`s are filled in by the Signals that follow it, kept up to date (see
///   [`live!`](crate::live)). Literal braces are then written `{{` and `}}`.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// # let total = Signal::new(28.5);
/// latex!(r"A = P \left(1 + \frac{r}{n}\right)^{nt}");
/// latex!(r"x = {}", total); // with a Signal: a template, so write braces as {{ }}
/// ```
#[cfg(feature = "latex")]
#[macro_export]
macro_rules! latex {
    ($fmt:literal, $($signal:expr),+ $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.latex($crate::live!($fmt, $($signal),+)))
    };
    ($source:expr $(,)?) => {
        $crate::app::with_current(|__dapp| __dapp.latex($source))
    };
}

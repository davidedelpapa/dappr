//! Dappr: Data Apps in Rust, made easy
//!
//! Dappr is a Rust wasm framework that aims to simplify the creation of data-centric apps.
//!
//! # Examples
//! The following is a hello-world example:
//! ```no_run
//! use dappr::prelude::*;
//!
//! #[dappr::main]
//! fn app(dapp: &Dapp) {
//!     title!("Hello Dappr!");
//!     subtitle!("Data apps in Rust made easy.");
//!     let input = dapp.text_input("What's your name?");
//!     text!("Hello, {}!", input.value());
//! }
//! ```
//! [`#[dappr::main]`](macro@main) makes the function the app: the browser
//! runs it when the page loads. The crate must be a library
//! (`crate-type = ["cdylib", "rlib"]` in *Cargo.toml*), and needs no
//! dependency but `dappr`.
//! To run it, add the following to your *index.html*:
//! ```html
//! <!doctype html>
//! <html lang="en">
//!     <head>
//!         <meta charset="UTF-8" />
//!         <meta name="viewport" content="width=device-width, initial-scale=1.0" />
//!         <title>Hello Dappr</title>
//!         <link data-trunk rel="rust" />
//!     </head>
//!     <body>
//!         <main id="dapp" class="container"></main>
//!     </body>
//! </html>
//! ```
//! Run it with `trunk serve`. There is no stylesheet to link and no build
//! script to write: Dappr's baseline style ([Pico CSS](https://picocss.com))
//! ships inside the crate and is added to the page when the app starts.
//!
//! # Where to go next
//!
//! - [The Dappr book](https://github.com/davidedelpapa/dappr/blob/main/book/src/introduction.md):
//!   a guide with an example for every component, from the first app to a
//!   complete one.
//! - [Thirteen example apps](https://github.com/davidedelpapa/dappr/tree/main/examples),
//!   each a single file, with screenshots.
//! - Here: [`Dapp`](crate::app::Dapp), the page and everything it can add,
//!   and the [`prelude`], which an app imports whole.
//!
//! # Cargo features
//!
//! `csv`, `json`, `markdown` and `latex` are on by default; `ndarray` and
//! `sanitize` are off. Items that need a feature say so.
//!
//! # Versions
//!
//! An app that builds with 0.1.0 builds with every later 0.1.x: new things
//! come, nothing documented here goes or changes its type. The book's
//! [What stays the same](https://github.com/davidedelpapa/dappr/blob/main/book/src/versions.md)
//! has the details.
#![cfg_attr(docsrs, feature(doc_cfg))]
pub use dappr_macros::*;

/// The `web-sys` crate Dappr is built on, for code that works with what
/// Dappr hands out: the drawing context of a
/// [`Canvas`](crate::components::drawing::Canvas), an
/// [`Event`](crate::framework::event::Event)'s raw event, a field's
/// control. Using this one keeps the versions in step.
///
/// It has the browser APIs Dappr itself uses turned on. For others, add
/// `web-sys` to your own dependencies, at the same version, with the
/// features you need.
pub use web_sys;

/// The main Dappr app, the entry point for all the components: the
/// [`Dapp`](crate::app::Dapp) page and its methods, grouped by topic.
pub mod app;

pub mod charts;

pub mod communication;

pub mod components;

pub mod data;

pub mod framework;

pub mod reactive;

/// What `#[dappr::main]` expands to refers to these, so that an app needs no
/// `wasm-bindgen` dependency of its own.
#[doc(hidden)]
pub mod __private {
    pub use crate::app::start;
    pub use wasm_bindgen;
}

/// Prelude: all the needed imports to run a data app
pub mod prelude {
    #[doc(hidden)]
    pub use crate::app::DAPP_INSTANCE;
    pub use crate::app::Dapp;
    pub use crate::app::layout::{Container, PageWidth};
    pub use crate::app::tabs::Tab;
    pub use crate::app::theme::Theme;
    pub use crate::clone;
    pub use crate::computed;
    pub use crate::dapp;
    #[cfg(feature = "latex")]
    pub use crate::latex;
    pub use crate::live;
    #[cfg(feature = "markdown")]
    pub use crate::markdown;
    pub use crate::when_ready;
    pub use crate::{caption, header, subheader, subtitle, text, title};

    pub use crate::charts::{format_compact, format_value, parse_date, parse_date_with};
    pub use crate::communication::IntoSignal;
    pub use crate::communication::dispatcher::Dispatcher;
    pub use crate::communication::signals::{Signal, WeakSignal};
    pub use crate::communication::subscription::Subscription;
    pub use crate::components::button::*;
    pub use crate::components::chart::Chart;
    pub use crate::components::drawing::{Canvas, Svg};
    pub use crate::components::field::{Field, UploadedFile};
    pub use crate::components::html::*;
    pub use crate::components::link::Link;
    #[cfg(feature = "latex")]
    pub use crate::components::markdown::Latex;
    #[cfg(feature = "markdown")]
    pub use crate::components::markdown::Markdown;
    pub use crate::components::metric::Metric;
    pub use crate::components::multiselect::MultiSelect;
    pub use crate::components::nav::{Nav, NavDropdown};
    pub use crate::components::notice::Notice;
    pub use crate::components::status::LoadStatus;
    pub use crate::components::table::{Format, Table};
    pub use crate::components::text::*;
    pub use crate::data::DataError;
    #[cfg(feature = "csv")]
    pub use crate::data::csv::CsvOptions;
    pub use crate::data::fetch::{fetch_table, fetch_tables, fetch_text, fetch_texts};
    pub use crate::data::group::{Agg, GroupBy};
    pub use crate::data::load::{Loadable, parse_table};
    pub use crate::data::request::Request;
    pub use crate::data::table::{Cell, DColumn, DTable, Row};
    pub use crate::data::time::Period;
    pub use crate::data::window::Window;
    pub use crate::framework::event::{Event, MouseButton};
    pub use crate::framework::traits::*;
    pub use dappr_macros::{style, style_file};
    #[doc(hidden)]
    pub use std::cell::RefCell;
    #[doc(hidden)]
    pub use std::rc::Rc;
}
// Default style: Pico CSS v2.0.6 (https://picocss.com), vendored in
// dappr-macros/src/assets/vendor/ (see pico.license there).
// Generates `PICO_STYLE::CSS` (the stylesheet, injected by `Dapp::new`) and
// one constant per Pico class, e.g. `PICO_STYLE::container == "container"`.
sys_style_file!("PICO_STYLE", "pico.css");
// Dappr's own layout rules (columns, sidebar), from
// dappr-macros/src/assets/dappr.css. Same shape: `DAPPR_STYLE::CSS` plus one
// constant per class, e.g. `DAPPR_STYLE::dappr_columns == "dappr-columns"`.
sys_style_file!("DAPPR_STYLE", "dappr.css");

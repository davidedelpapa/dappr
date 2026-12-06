//! Dappr: Data Apps in Rust, made easy
//!
//! Dappr is a Rust wasm framework that aims to simplify the creation of data-centric apps.
//!
//! # Examples
//! The following is a hello-world example:
//! ```ignore
//! use dappr::prelude::*;
//! use wasm_bindgen::prelude::*;
//!
//! #[wasm_bindgen(start)]
//! pub fn run() {
//!     dapp!(dapp, {
//!         text!("Hello Dappr!", _title);
//!         text!("Data apps in Rust made easy.", _subtitle);
//!         let input = dapp.input("What's your name?");
//!         text!("Hello, {}!", input.text());
//!     });
//! }
//! ```
//! The cratemust be a library (`crate-type = ["cdylib", "rlib"]`) inside *Cargo.toml*.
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
//! More examples in the [examples](../examples/) directory
//!
//! # Info
//! For more information and lots of examples, start with:
//! - [`Dapp`](crate::app::Dapp) struct
//! - [`text!`](crate::text) macro
pub use dappr_macros::*;

/// The main Dappr app, the entry point for all the components: the
/// [`Dapp`](crate::app::Dapp) page and its methods, grouped by topic.
pub mod app;

/// Charts drawn from a `DTable`: the renderer behind the chart components
pub mod charts;

/// Signals, dispatchers and subscriptions: how values change and who is told
pub mod communication;

/// The components that make up a page: text, inputs, tables, charts, ...
pub mod components;

/// Tabular data: `DTable`, and loading it from CSV, JSON, files and URLs
pub mod data;

/// The DOM helpers and the `Component` trait every component implements
pub mod framework;

/// Values computed from several signals: the `computed!` macro
pub mod reactive;

/// Prelude: all the needed imports to run a data app
pub mod prelude {
    pub use crate::app::layout::Container;
    pub use crate::app::Dapp;
    #[doc(hidden)]
    pub use crate::app::DAPP_INSTANCE;
    pub use crate::computed;
    pub use crate::dapp;
    pub use crate::text;

    pub use crate::charts::{
        format_compact, format_value, parse_date, parse_date_with, ChartKind, ChartSpec,
    };
    pub use crate::communication::dispatcher::Dispatcher;
    pub use crate::communication::signals::{Signal, WeakSignal};
    pub use crate::communication::subscription::Subscription;
    pub use crate::components::button::*;
    pub use crate::components::chart::Chart;
    pub use crate::components::drawing::{Canvas, Svg};
    pub use crate::components::field::{Field, UploadedFile};
    pub use crate::components::html::*;
    pub use crate::components::input::*;
    #[cfg(feature = "latex")]
    pub use crate::components::markdown::Latex;
    #[cfg(feature = "markdown")]
    pub use crate::components::markdown::Markdown;
    pub use crate::components::metric::Metric;
    pub use crate::components::status::LoadStatus;
    pub use crate::components::table::{Table, TableSource};
    pub use crate::components::text::*;
    #[cfg(feature = "csv")]
    pub use crate::data::csv::CsvOptions;
    pub use crate::data::fetch::{fetch_table, fetch_text, UrlSource};
    pub use crate::data::load::{parse_table, Loadable};
    pub use crate::data::table::{Cell, DColumn, DTable, Row};
    pub use crate::data::DataError;
    pub use crate::framework::traits::*;
    pub use dappr_macros::*;
    #[doc(hidden)]
    pub use std::cell::RefCell;
    #[doc(hidden)]
    pub use std::rc::Rc;
}
// Default style: Pico CSS v2.0.6 (https://picocss.com), vendored in
// dappr-styles/src/assets/vendor/ (see pico.license there).
// Generates `PICO_STYLE::CSS` (the stylesheet, injected by `Dapp::new`) and
// one constant per Pico class, e.g. `PICO_STYLE::container == "container"`.
sys_style_file!("PICO_STYLE", "pico.css");
// Dappr's own layout rules (columns, sidebar), from
// dappr-styles/src/assets/dappr.css. Same shape: `DAPPR_STYLE::CSS` plus one
// constant per class, e.g. `DAPPR_STYLE::dappr_columns == "dappr-columns"`.
sys_style_file!("DAPPR_STYLE", "dappr.css");

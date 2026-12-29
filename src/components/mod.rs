//! The components that make up a page: text, inputs, tables, charts, ...

/// The button component
pub mod button;
pub mod chart;
pub(crate) mod copy;
pub mod drawing;
pub mod field;
pub mod html;
pub mod link;
#[cfg(any(feature = "markdown", feature = "latex"))]
pub mod markdown;
pub mod metric;
pub mod multiselect;
pub mod nav;
pub mod notice;
pub mod status;
pub(crate) mod suggest;
pub mod table;
pub mod text;

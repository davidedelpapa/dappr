//! The components that make up a page: text, inputs, tables, charts, ...

/// The button component
pub mod button;
pub mod chart;
pub mod drawing;
pub mod field;
pub mod html;
pub mod input;
#[cfg(any(feature = "markdown", feature = "latex"))]
pub mod markdown;
pub mod metric;
pub mod status;
pub mod table;
pub mod text;

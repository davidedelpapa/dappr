//! Tabular data: the [`DTable`](table::DTable) structure, loading it from
//! CSV, JSON, files and URLs, and working with it: grouping
//! ([`group`]), dates ([`time`]), joins ([`join`]), reshaping ([`shape`])
//! and running values ([`window`]).

#[cfg(feature = "csv")]
pub mod csv;
pub mod fetch;
pub mod group;
pub mod join;
#[cfg(feature = "json")]
pub mod json;
pub mod load;
pub mod request;
pub mod shape;
pub mod table;
pub mod time;
pub mod window;

use std::fmt;

/// What can go wrong when loading data.
///
/// More kinds may be added in a minor release, so a `match` on it needs a
/// `_` arm.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum DataError {
    /// The text is not valid CSV (for the options in use).
    Csv(String),
    /// The text is not valid JSON.
    Json(String),
    /// The JSON is valid, but not a shape that can become a table.
    Shape(String),
    /// The format needs a Cargo feature that is turned off.
    Unsupported(String),
    /// A request failed: the site could not be reached, the browser refused
    /// it, or the answer had an error status such as `404 Not Found`. The
    /// text says which.
    Fetch(String),
}

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DataError::Csv(message) => write!(f, "invalid CSV: {message}"),
            DataError::Json(message) => write!(f, "invalid JSON: {message}"),
            DataError::Shape(message) => write!(f, "cannot build a table: {message}"),
            DataError::Unsupported(message) | DataError::Fetch(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for DataError {}

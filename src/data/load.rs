//! Data that arrives later: [`Loadable`], the state of something being
//! loaded, and [`parse_table`], which picks the right parser for a file.
use super::DataError;
use super::table::DTable;
use std::fmt;

/// The state of something that is loaded at runtime -- fetched from a URL,
/// or read from a file the user picked.
///
/// Loading takes time and can fail, so instead of a value you get a
/// `Signal<Loadable<T>>` that moves through these states.
#[derive(Debug, Clone, PartialEq)]
pub enum Loadable<T> {
    /// Nothing has been asked for yet (no file picked, empty URL).
    Idle,
    /// In progress.
    Loading,
    /// Done: here is the value.
    Ready(T),
    /// It failed; the text says why.
    Failed(String),
}

impl<T> Loadable<T> {
    /// The value, if it has arrived.
    pub fn ready(&self) -> Option<&T> {
        match self {
            Loadable::Ready(value) => Some(value),
            _ => None,
        }
    }

    /// Whether loading is in progress.
    pub fn is_loading(&self) -> bool {
        matches!(self, Loadable::Loading)
    }

    /// Why it failed, if it did.
    pub fn error(&self) -> Option<&str> {
        match self {
            Loadable::Failed(message) => Some(message),
            _ => None,
        }
    }

    /// Applies `f` to the value if it has arrived, keeping the other states.
    pub fn map<U>(&self, f: impl FnOnce(&T) -> U) -> Loadable<U> {
        match self {
            Loadable::Idle => Loadable::Idle,
            Loadable::Loading => Loadable::Loading,
            Loadable::Ready(value) => Loadable::Ready(f(value)),
            Loadable::Failed(message) => Loadable::Failed(message.clone()),
        }
    }

    /// Like [`map`](Loadable::map), for a step that can itself fail (such
    /// as parsing): an `Err` becomes [`Failed`](Loadable::Failed).
    pub fn and_then<U, E: fmt::Display>(&self, f: impl FnOnce(&T) -> Result<U, E>) -> Loadable<U> {
        match self.map(f) {
            Loadable::Ready(Ok(value)) => Loadable::Ready(value),
            Loadable::Ready(Err(error)) => Loadable::Failed(error.to_string()),
            Loadable::Idle => Loadable::Idle,
            Loadable::Loading => Loadable::Loading,
            Loadable::Failed(message) => Loadable::Failed(message),
        }
    }
}

impl<T: Clone> Loadable<T> {
    /// Both values once both have arrived. Until then: failed as soon as
    /// either has failed (with the first one's reason), loading while
    /// either is loading, and idle while either has not been asked for.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let names = Loadable::Ready("serde");
    /// assert_eq!(names.zip(&Loadable::Ready(42)), Loadable::Ready(("serde", 42)));
    /// assert_eq!(names.zip(&Loadable::<i32>::Loading), Loadable::Loading);
    /// ```
    ///
    /// To wait for several Signals of `Loadable`s, use
    /// [`when_ready!`](crate::when_ready).
    pub fn zip<U: Clone>(&self, other: &Loadable<U>) -> Loadable<(T, U)> {
        match (self, other) {
            (Loadable::Ready(a), Loadable::Ready(b)) => Loadable::Ready((a.clone(), b.clone())),
            _ => __not_ready(&[self.map(|_| ()), other.map(|_| ())]).unwrap_or(Loadable::Idle),
        }
    }

    /// Every value, once all of them have arrived. Until then: failed as
    /// soon as any has failed (with the first one's reason), loading while
    /// any is loading, and idle while any has not been asked for. With
    /// nothing to wait for, an empty list is ready at once.
    ///
    /// For the answers of [`fetch_tables`](crate::prelude::fetch_tables):
    /// `answers.map(|answers| Loadable::all(answers))`.
    ///
    /// ```
    /// # use dappr::prelude::*;
    /// let mut parts = vec![Loadable::Ready(1), Loadable::Loading];
    /// assert_eq!(Loadable::all(&parts), Loadable::Loading);
    /// parts[1] = Loadable::Ready(2);
    /// assert_eq!(Loadable::all(&parts), Loadable::Ready(vec![1, 2]));
    /// ```
    pub fn all(loads: &[Loadable<T>]) -> Loadable<Vec<T>> {
        let states: Vec<Loadable<()>> = loads.iter().map(|load| load.map(|_| ())).collect();
        __not_ready(&states).unwrap_or_else(|| {
            Loadable::Ready(loads.iter().filter_map(Self::ready).cloned().collect())
        })
    }
}

/// The state of several loads together, unless all are ready: failed if
/// any failed (the first one's reason), loading if any is loading, else
/// idle. `None` when all are ready. For [`when_ready!`](crate::when_ready),
/// [`Loadable::zip`] and [`Loadable::all`].
#[doc(hidden)]
pub fn __not_ready<U>(states: &[Loadable<()>]) -> Option<Loadable<U>> {
    if let Some(reason) = states.iter().find_map(Loadable::error) {
        return Some(Loadable::Failed(reason.to_string()));
    }
    if states.iter().any(Loadable::is_loading) {
        return Some(Loadable::Loading);
    }
    if states.iter().any(|state| matches!(state, Loadable::Idle)) {
        return Some(Loadable::Idle);
    }
    None
}

impl<T: Clone + Default> Loadable<T> {
    /// The value if it has arrived, otherwise an empty one (an empty table,
    /// an empty string). Convenient to keep showing *something* while
    /// loading.
    pub fn ready_or_default(&self) -> T {
        self.ready().cloned().unwrap_or_default()
    }
}

impl<T, E: fmt::Display> From<Result<T, E>> for Loadable<T> {
    fn from(result: Result<T, E>) -> Self {
        match result {
            Ok(value) => Loadable::Ready(value),
            Err(error) => Loadable::Failed(error.to_string()),
        }
    }
}

/// Reads `text` as a table, choosing the format from the file name (or URL)
/// and, when there is one, the MIME type:
///
/// - JSON if the type mentions `json` or the name ends in `.json`;
/// - tab-separated if the name ends in `.tsv` / `.tab` or the type says so;
/// - comma-separated otherwise.
#[cfg_attr(not(any(feature = "csv", feature = "json")), allow(unused_variables))]
pub fn parse_table(name: &str, mime: &str, text: &str) -> Result<DTable, DataError> {
    // A URL's query string and fragment are not part of the file name.
    let path = name.split(['?', '#']).next().unwrap_or(name).to_lowercase();
    let mime = mime.to_lowercase();

    if mime.contains("json") || path.ends_with(".json") {
        #[cfg(feature = "json")]
        return DTable::from_json(text);
        #[cfg(not(feature = "json"))]
        return Err(unsupported("json"));
    }
    #[cfg(feature = "csv")]
    {
        if mime.contains("tab-separated") || path.ends_with(".tsv") || path.ends_with(".tab") {
            DTable::from_tsv(text)
        } else {
            DTable::from_csv(text)
        }
    }
    #[cfg(not(feature = "csv"))]
    Err(unsupported("csv"))
}

#[allow(dead_code)]
fn unsupported(feature: &str) -> DataError {
    DataError::Unsupported(format!(
        "reading this file needs dappr's \"{feature}\" feature, which is turned off"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loadable_accessors() {
        let ready: Loadable<i32> = Loadable::Ready(2);
        assert_eq!(ready.ready(), Some(&2));
        assert_eq!(ready.map(|n| n * 10), Loadable::Ready(20));
        assert_eq!(Loadable::<i32>::Loading.map(|n| n * 10), Loadable::Loading);
        assert!(Loadable::<i32>::Loading.is_loading());
        assert_eq!(Loadable::<i32>::Failed("x".into()).error(), Some("x"));
        assert_eq!(Loadable::<String>::Idle.ready_or_default(), "");
        assert_eq!(ready.ready_or_default(), 2);
    }

    #[test]
    fn all_waits_for_every_one_and_fails_with_the_first_reason() {
        let ready = Loadable::Ready;
        let failed = |why: &str| Loadable::<i32>::Failed(why.into());
        assert_eq!(Loadable::<i32>::all(&[]), Loadable::Ready(vec![]));
        assert_eq!(
            Loadable::all(&[ready(1), ready(2)]),
            Loadable::Ready(vec![1, 2])
        );
        assert_eq!(
            Loadable::all(&[ready(1), Loadable::Idle, Loadable::Loading]),
            Loadable::Loading
        );
        assert_eq!(Loadable::all(&[ready(1), Loadable::Idle]), Loadable::Idle);
        assert_eq!(
            Loadable::all(&[Loadable::Loading, failed("first"), failed("second")]),
            Loadable::Failed("first".into())
        );
    }

    #[test]
    fn and_then_turns_errors_into_failed() {
        let text: Loadable<String> = Loadable::Ready("12".into());
        assert_eq!(text.and_then(|t| t.parse::<i32>()), Loadable::Ready(12));
        let bad: Loadable<String> = Loadable::Ready("x".into());
        assert!(bad.and_then(|t| t.parse::<i32>()).error().is_some());
        assert_eq!(
            Loadable::<String>::Idle.and_then(|t| t.parse::<i32>()),
            Loadable::Idle
        );
    }

    #[cfg(all(feature = "csv", feature = "json"))]
    #[test]
    fn parse_table_picks_the_format() {
        let csv = parse_table("data.csv", "", "a,b\n1,2").unwrap();
        assert_eq!(csv.headers(), vec!["a", "b"]);
        let tsv = parse_table("DATA.TSV", "", "a\tb\n1\t2").unwrap();
        assert_eq!(tsv.headers(), vec!["a", "b"]);
        let json = parse_table(
            "https://x.test/api/rows.json?page=2#top",
            "",
            r#"[{"a": 1}]"#,
        );
        assert_eq!(json.unwrap().headers(), vec!["a"]);
        // The MIME type wins when the name says nothing.
        let api = parse_table(
            "https://x.test/api/rows",
            "application/json; charset=utf-8",
            "[]",
        );
        assert!(api.is_ok());
        // Unknown names are read as CSV.
        assert_eq!(
            parse_table("notes.txt", "text/plain", "a\n1")
                .unwrap()
                .n_rows(),
            1
        );
        assert!(parse_table("x.json", "", "a,b").is_err());
    }
}

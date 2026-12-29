//! [`IntoSignal`]: a fixed value, or a Signal to follow.
use crate::communication::signals::Signal;
use crate::data::load::Loadable;
use crate::data::table::DTable;
use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;

/// What a component can show: a fixed value, or a [`Signal`] to follow.
///
/// Arguments that can follow a Signal take `impl IntoSignal<T>`, so the
/// same method takes either:
///
/// | You pass | The component |
/// |---|---|
/// | `T` or `&T` | shows that value |
/// | `Signal<T>` or `&Signal<T>` | follows that Signal (the same one, not a copy) |
///
/// A few types are converted on the way:
///
/// - **Text** (`IntoSignal<String>`) also takes `&str` (and `&&str`, what a
///   loop over `&["a", "b"]` gives), and numbers, `bool` and `char` (or
///   Signals of them), written as `format!("{}")` would write them. For a
///   fixed number of decimals or a shorter form, format the value yourself:
///   `total.map(|t| format!("{t:.2}"))`, or
///   [`format_compact`](crate::charts::format_compact). A Signal of your
///   own type becomes text with [`display`](Signal::display).
/// - **Numbers** (`IntoSignal<f64>`) also take whole numbers and `f32`,
///   or Signals of them.
/// - **Tables** (`IntoSignal<DTable>`) also take a `Signal<Loadable<DTable>>`,
///   from [`fetch_table`](crate::data::fetch::fetch_table) or an upload. It
///   shows as an empty table until the data is ready; pair it with a
///   [`load_status`](crate::app::Dapp::load_status) to say what is going on.
///
/// ```no_run
/// use dappr::prelude::*;
///
/// let dapp = Dapp::new();
/// let mut data = DTable::with_columns(&["region", "sales"]);
/// data.push_row(("North", 120));
/// data.push_row(("South", 80));
/// let limit = dapp.slider("Smallest sale", 0.0, 200.0, 0.0);
///
/// dapp.table(&data); // fixed
/// let shown = limit.value().map(move |limit| {
///     data.filter(|row| row.number("sales").is_some_and(|sales| sales >= *limit))
/// });
/// dapp.table(&shown); // follows the slider
///
/// dapp.metric("Rows", shown.map(|t| t.n_rows())) // a Signal<usize> is text
///     .delta(12, "% vs last week"); // a whole number is an f64
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be shown as a `{T}`",
    label = "expected a `{T}` or a `Signal<{T}>`",
    note = "to show a Signal of another type as text, use `.display()`, or `.map(..)` to format it"
)]
pub trait IntoSignal<T> {
    /// The value as a Signal: the Signal itself, when given one.
    fn into_signal(self) -> Signal<T>;
}

// ---- The value itself, or a Signal of it -------------------------------------

impl<T: Clone + 'static> IntoSignal<T> for T {
    fn into_signal(self) -> Signal<T> {
        Signal::new(self)
    }
}

impl<T: Clone + 'static> IntoSignal<T> for &T {
    fn into_signal(self) -> Signal<T> {
        Signal::new(self.clone())
    }
}

impl<T: Clone + 'static> IntoSignal<T> for Signal<T> {
    fn into_signal(self) -> Signal<T> {
        self
    }
}

impl<T: Clone + 'static> IntoSignal<T> for &Signal<T> {
    fn into_signal(self) -> Signal<T> {
        self.clone()
    }
}

// ---- A list, given as a slice or an array -----------------------------------
//
// So that a list of options can be written as `&["a", "b"]` or `&names[..]`
// as well as `&names` (a `&Vec`, above) or a Signal of one. Arrays go by
// reference only, as for `select`, so that `&["a", "b"]` is the one way.

impl<T: Clone + 'static> IntoSignal<Vec<T>> for &[T] {
    fn into_signal(self) -> Signal<Vec<T>> {
        Signal::new(self.to_vec())
    }
}

impl<T: Clone + 'static, const N: usize> IntoSignal<Vec<T>> for &[T; N] {
    fn into_signal(self) -> Signal<Vec<T>> {
        Signal::new(self.to_vec())
    }
}

// ---- Conversions ---------------------------------------------------------------
//
// A blanket "any `Display` Signal is text" cannot be added: it would overlap
// with `Signal<String>` above. Hence a list, and `Signal::display` for the
// rest.

impl IntoSignal<String> for &str {
    fn into_signal(self) -> Signal<String> {
        Signal::new(self.to_string())
    }
}

/// Text borrowed in other ways: `&&str`, from a loop over `&["a", "b"]`, and
/// the shared or borrowed strings that a data library may hand out.
macro_rules! borrowed_text {
    ($($t:ty),*) => {$(
        impl IntoSignal<String> for $t {
            fn into_signal(self) -> Signal<String> {
                Signal::new(self.to_string())
            }
        }
    )*};
}
borrowed_text!(&&str, &Cow<'_, str>, &Rc<str>, &Arc<str>, &Box<str>);

/// A select over string slices has a `Signal<&'static str>`.
impl IntoSignal<String> for Signal<&'static str> {
    fn into_signal(self) -> Signal<String> {
        self.display()
    }
}

impl IntoSignal<String> for &Signal<&'static str> {
    fn into_signal(self) -> Signal<String> {
        self.display()
    }
}

/// `$t`, and Signals of it, as text.
macro_rules! as_text {
    ($($t:ty),*) => {$(
        impl IntoSignal<String> for $t {
            fn into_signal(self) -> Signal<String> {
                Signal::new(self.to_string())
            }
        }
        impl IntoSignal<String> for Signal<$t> {
            fn into_signal(self) -> Signal<String> {
                self.display()
            }
        }
        impl IntoSignal<String> for &Signal<$t> {
            fn into_signal(self) -> Signal<String> {
                self.display()
            }
        }
    )*};
}
as_text!(
    f64, f32, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, bool, char
);

/// `$t`, and Signals of it, as an `f64`. Whole numbers past 2^53 are rounded
/// to the nearest `f64`.
macro_rules! as_number {
    ($($t:ty),*) => {$(
        impl IntoSignal<f64> for $t {
            fn into_signal(self) -> Signal<f64> {
                Signal::new(self as f64)
            }
        }
        impl IntoSignal<f64> for Signal<$t> {
            fn into_signal(self) -> Signal<f64> {
                self.map(|value| *value as f64)
            }
        }
        impl IntoSignal<f64> for &Signal<$t> {
            fn into_signal(self) -> Signal<f64> {
                self.map(|value| *value as f64)
            }
        }
    )*};
}
as_number!(f32, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl IntoSignal<DTable> for Signal<Loadable<DTable>> {
    fn into_signal(self) -> Signal<DTable> {
        self.map(Loadable::ready_or_default)
    }
}

impl IntoSignal<DTable> for &Signal<Loadable<DTable>> {
    fn into_signal(self) -> Signal<DTable> {
        self.map(Loadable::ready_or_default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(source: impl IntoSignal<String>) -> Signal<String> {
        source.into_signal()
    }
    fn number(source: impl IntoSignal<f64>) -> Signal<f64> {
        source.into_signal()
    }
    fn flag(source: impl IntoSignal<bool>) -> Signal<bool> {
        source.into_signal()
    }
    fn table(source: impl IntoSignal<DTable>) -> Signal<DTable> {
        source.into_signal()
    }

    #[test]
    fn a_signal_is_followed_not_copied() {
        let name = Signal::new(String::from("Ada"));
        let by_ref = text(&name);
        let by_value = text(name.clone());
        name.set("Grace".to_string());
        assert_eq!(by_ref.get(), "Grace");
        assert_eq!(by_value.get(), "Grace");
        // The very same Signal: setting through one is seen by the other.
        by_ref.set("Linus".to_string());
        assert_eq!(name.get(), "Linus");
    }

    #[test]
    fn fixed_values_of_every_kind() {
        assert_eq!(text("Title").get(), "Title");
        let owned = String::from("Owned");
        assert_eq!(text(&owned).get(), "Owned");
        assert_eq!(text(owned).get(), "Owned");
        assert!(flag(true).get());
        assert_eq!(number(2.5).get(), 2.5);
        let data = DTable::with_columns(&["a"]);
        assert_eq!(table(&data).get().n_cols(), 1);
        assert_eq!(table(data).get().n_cols(), 1);
    }

    #[test]
    fn text_borrowed_in_other_ways() {
        // What a loop over a list of names gives.
        let mut names = Vec::new();
        for name in &["north", "south"] {
            names.push(text(name).get());
        }
        assert_eq!(names, ["north", "south"]);

        let shared: Rc<str> = Rc::from("shared");
        assert_eq!(text(&shared).get(), "shared");
        assert_eq!(text(&Arc::<str>::from("across")).get(), "across");
        assert_eq!(text(&Cow::Borrowed("borrowed")).get(), "borrowed");
        assert_eq!(text(&Box::<str>::from("boxed")).get(), "boxed");
    }

    #[test]
    fn numbers_become_text_as_format_writes_them() {
        assert_eq!(text(42).get(), "42");
        assert_eq!(text(2.5).get(), "2.5");
        assert_eq!(text(30.0).get(), "30");
        assert_eq!(text(-7i64).get(), "-7");
        assert_eq!(text(false).get(), "false");
        assert_eq!(text('x').get(), "x");

        let total = Signal::new(28.5);
        let shown = text(&total);
        total.set(1234.0);
        assert_eq!(shown.get(), "1234");

        let rows: Signal<usize> = Signal::new(3);
        let shown = text(rows.clone());
        rows.set(4);
        assert_eq!(shown.get(), "4");

        // A select over string slices.
        let region: Signal<&'static str> = Signal::new("North");
        let shown = text(&region);
        region.set("South");
        assert_eq!(shown.get(), "South");
    }

    #[test]
    fn whole_numbers_become_numbers() {
        assert_eq!(number(12).get(), 12.0);
        assert_eq!(number(3u32).get(), 3.0);
        assert_eq!(number(1.5f32).get(), 1.5);
        let count: Signal<i64> = Signal::new(2);
        let followed = number(&count);
        count.set(-5);
        assert_eq!(followed.get(), -5.0);
    }

    #[test]
    fn data_still_loading_is_an_empty_table() {
        let state: Signal<Loadable<DTable>> = Signal::new(Loadable::Loading);
        let shown = table(&state);
        assert_eq!(shown.get().n_rows(), 0);
        let mut ready = DTable::with_columns(&["a"]);
        ready.push_row([1]);
        state.set(Loadable::Ready(ready));
        assert_eq!(shown.get().n_rows(), 1);
    }

    #[test]
    fn display_turns_any_signal_into_text() {
        #[derive(Clone)]
        struct Size(u8);
        impl std::fmt::Display for Size {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "size {}", self.0)
            }
        }
        let size = Signal::new(Size(1));
        let shown = text(size.display());
        size.set(Size(3));
        assert_eq!(shown.get(), "size 3");
    }
}

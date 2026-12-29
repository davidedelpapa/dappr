//! Typed inputs: number, slider, checkbox, switch, select, radio,
//! multi-select, text, file.
//!
//! Each method adds a labelled control and returns a [`Field<T>`] whose
//! [`value()`](Field::value) is a [`Signal<T>`](crate::prelude::Signal) of the
//! right type: no parsing strings yourself.
//!
//! | Method | Control | Value |
//! |---|---|---|
//! | [`text_input`](Dapp::text_input) | single-line text | `String` |
//! | [`textarea`](Dapp::textarea) | multi-line text | `String` |
//! | [`number`](Dapp::number) | number box | `f64` |
//! | [`slider`](Dapp::slider) | slider | `f64` |
//! | [`checkbox`](Dapp::checkbox) | checkbox | `bool` |
//! | [`switch`](Dapp::switch) | on/off toggle | `bool` |
//! | [`select`](Dapp::select) | dropdown | the chosen option |
//! | [`radio`](Dapp::radio) | radio buttons | the chosen option |
//! | [`multiselect`](Dapp::multiselect) | chips and a search box | `Vec` of the chosen options |
//! | [`file_upload`](Dapp::file_upload) | file picker | `Option<UploadedFile>` |
//!
//! ```no_run
//! use dappr::prelude::*;
//!
//! #[dappr::main]
//! fn app(dapp: &Dapp) {
//!     let price = dapp.number("Price", 9.5).min(0.0).step(0.5);
//!     let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0);
//!     let total = price.value().zip(&quantity.value()).map(|(p, q)| p * q);
//!     text!("Total: {}", total);
//! }
//! ```
use crate::app::Dapp;
use crate::communication::IntoSignal;
use crate::components::button::Button;
use crate::components::copy::copy_button;
use crate::components::field::{Field, UploadedFile};
use crate::components::multiselect::MultiSelect;
use crate::framework::traits::Component;
use std::fmt::Display;

/// Typed inputs
impl Dapp {
    fn add_field<T>(&self, field: Field<T>) -> Field<T> {
        self.append(field.element());
        field
    }

    /// A single-line text input. Chain `.placeholder("...")` for a hint.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let name = dapp.text_input("Name").placeholder("Ada Lovelace");
    /// dapp.text(live!("Hello, {}!", name.value()));
    /// ```
    pub fn text_input(&self, label: &str) -> Field<String> {
        self.add_field(Field::text(label))
    }

    /// A multi-line text input. Chain `.rows(n)` to set its height.
    pub fn textarea(&self, label: &str) -> Field<String> {
        self.add_field(Field::textarea(label))
    }

    /// A number input starting at `initial`. Its value is an `f64`; the
    /// numbers given to it may be whole (`30` works as well as `30.0`).
    /// Chain `.min()`, `.max()` and `.step()` to constrain it.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let price = dapp.number("Price", 9.5).min(0).step(0.01);
    /// dapp.text(live!("Price: {}", price.value()));
    /// ```
    pub fn number(&self, label: &str, initial: impl Into<f64>) -> Field<f64> {
        self.add_field(Field::number(label, initial.into()))
    }

    /// A slider from `min` to `max`, starting at `initial`, with the current
    /// value shown beside the label. Its value is an `f64`; the numbers given
    /// to it may be whole. Chain `.step()` for steps other than 1.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let opacity = dapp.slider("Opacity", 0, 1, 0.8).step(0.05);
    /// let celsius = dapp.slider("Celsius", -20, 40, 20);
    /// ```
    pub fn slider(
        &self,
        label: &str,
        min: impl Into<f64>,
        max: impl Into<f64>,
        initial: impl Into<f64>,
    ) -> Field<f64> {
        self.add_field(Field::slider(label, min.into(), max.into(), initial.into()))
    }

    /// A number input for whole numbers, starting at `initial`. Its value is
    /// an `i64`. Chain `.min()`, `.max()` and `.step()` to constrain it.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let copies = dapp.integer("Copies", 1).min(1).max(99);
    /// dapp.text(live!("Printing {} copies", copies.value()));
    /// ```
    pub fn integer(&self, label: &str, initial: impl Into<i64>) -> Field<i64> {
        self.add_field(Field::integer(label, initial.into()))
    }

    /// A slider over the whole numbers from `min` to `max`, starting at
    /// `initial`, with the current value shown beside the label. Its value
    /// is an `i64`. Chain `.step()` for steps other than 1.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let rooms = dapp.integer_slider("Rooms", 1, 10, 2);
    /// let price = rooms.value().map(|rooms| 80.0 * *rooms as f64);
    /// ```
    pub fn integer_slider(
        &self,
        label: &str,
        min: impl Into<i64>,
        max: impl Into<i64>,
        initial: impl Into<i64>,
    ) -> Field<i64> {
        self.add_field(Field::integer_slider(
            label,
            min.into(),
            max.into(),
            initial.into(),
        ))
    }

    /// A checkbox.
    pub fn checkbox(&self, label: &str, initial: bool) -> Field<bool> {
        self.add_field(Field::checkbox(label, initial))
    }

    /// An on/off switch.
    pub fn switch(&self, label: &str, initial: bool) -> Field<bool> {
        self.add_field(Field::switch(label, initial))
    }

    /// A dropdown to pick one of `options`, starting on the first.
    ///
    /// The value is the option itself, so the options can be strings,
    /// numbers, or your own type.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let unit = dapp.select("Unit", &["km", "miles"]);
    /// let year = dapp.select("Year", &[2024, 2025, 2026]); // a Field<i32>
    /// ```
    ///
    /// # Panics
    /// If `options` is empty.
    pub fn select<T>(&self, label: &str, options: &[T]) -> Field<T>
    where
        T: Display + Clone + PartialEq + 'static,
    {
        self.add_field(Field::select(label, options))
    }

    /// Radio buttons to pick one of `options`, starting on the first.
    /// Best for a handful of options; use [`select`](Dapp::select) for more.
    ///
    /// # Panics
    /// If `options` is empty.
    pub fn radio<T>(&self, label: &str, options: &[T]) -> Field<T>
    where
        T: Display + Clone + PartialEq + 'static,
    {
        self.add_field(Field::radio(label, options))
    }

    /// Picks several of `options`, from a handful to hundreds of thousands:
    /// the values picked show as chips, and a box under them suggests more
    /// as the viewer types. Nothing is picked at the start.
    ///
    /// `options` can be a `Vec`, a slice or an array, or a
    /// [`Signal`](crate::prelude::Signal) of a `Vec` for options that load
    /// later. The value is a `Vec` of the options picked, in the order they
    /// were picked.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let picked = dapp
    ///     .multiselect("Compare", &["serde", "tokio", "rand", "syn"])
    ///     .placeholder("Add a crate…");
    /// text!("Comparing {}", picked.value().map(|names| names.join(" and ")));
    /// ```
    ///
    /// See [`MultiSelect`] for how it behaves, and
    /// [`in_address`](MultiSelect::in_address) to keep the values in the
    /// page's address.
    pub fn multiselect<T>(&self, label: &str, options: impl IntoSignal<Vec<T>>) -> MultiSelect<T>
    where
        T: Display + Clone + PartialEq + 'static,
    {
        let multiselect = MultiSelect::new(label, options);
        self.append(multiselect.element());
        multiselect
    }

    /// A file picker, to let the user bring their own data. Chain
    /// `.accept(".csv,.json")` to suggest file types.
    ///
    /// The file is read in the browser and never leaves it. Use `.table()`
    /// on the field to get it as a table:
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let upload = dapp.file_upload("Your data").accept(".csv,.tsv,.json");
    /// let data = upload.table();
    /// dapp.load_status(&data); // says why, if the file cannot be read
    /// dapp.table(&data);
    /// ```
    pub fn file_upload(&self, label: &str) -> Field<Option<UploadedFile>> {
        self.add_field(Field::file(label))
    }
}

/// Buttons
impl Dapp {
    /// Adds a button showing `label`. [`pressed`](Button::pressed) runs a
    /// callback on each press; [`clicks`](Button::clicks) counts them.
    ///
    /// ```no_run
    /// use dappr::prelude::*;
    ///
    /// #[dappr::main]
    /// fn app(dapp: &Dapp) {
    ///     let button = dapp.button("Press me!");
    ///     text!("Pressed {} times", button.clicks());
    ///     button.pressed(|| {
    ///         text!("Button pressed"); // a new line on every press
    ///     });
    /// }
    /// ```
    ///
    /// `label` is a fixed text, or a Signal to follow:
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let running = Signal::new(false);
    /// let toggle = dapp.button(running.map(|on| if *on { "Stop" } else { "Start" }));
    /// toggle.pressed(move || running.update(|on| *on = !*on));
    /// ```
    pub fn button(&self, label: impl IntoSignal<String>) -> Button {
        let el = Button::new(label);
        self.append(el.element());
        el
    }

    /// A button that puts `text` on the clipboard, and says "Copied!" for
    /// two seconds in place of its label.
    ///
    /// Both are fixed texts, or Signals to follow: a press copies `text` as
    /// it is at that moment.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let name = dapp.text_input("Crate").with_value("serde");
    /// let command = name.value().map(|name| format!("cargo add {name}"));
    /// dapp.text(&command);
    /// dapp.copy_button("Copy", &command);
    /// ```
    ///
    /// It is a [`Button`] like any other: [`pressed`](Button::pressed) runs
    /// code of your own on each press, too. If the browser refuses, it says
    /// "Couldn't copy" instead.
    pub fn copy_button(
        &self,
        label: impl IntoSignal<String>,
        text: impl IntoSignal<String>,
    ) -> Button {
        let el = copy_button(&label.into_signal(), text.into_signal());
        self.append(el.element());
        el
    }
}

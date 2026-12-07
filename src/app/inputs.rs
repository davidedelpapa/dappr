//! Typed inputs: number, slider, checkbox, switch, select, radio, text,
//! file.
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
//! | [`file_upload`](Dapp::file_upload) | file picker | `Option<UploadedFile>` |
//!
//! ```no_run
//! use dappr::prelude::*;
//! use wasm_bindgen::prelude::*;
//!
//! #[wasm_bindgen(main)]
//! pub fn main() {
//!     dapp!(dapp, {
//!         let price = dapp.number("Price", 9.5).min(0.0).step(0.5);
//!         let quantity = dapp.slider("Quantity", 1.0, 20.0, 3.0);
//!         let total = price.value().zip(&quantity.value()).map(|(p, q)| p * q);
//!         text!("Total: {}", total);
//!     });
//! }
//! ```
use crate::app::Dapp;
use crate::components::button::Button;
use crate::components::field::{Field, UploadedFile};
use crate::components::input::SimpleInput;
use crate::framework::traits::Component;
use std::fmt::Display;

/// Typed inputs
impl Dapp {
    fn add_field<T>(&self, field: Field<T>) -> Field<T> {
        self.append(field.get_element());
        field
    }

    /// A single-line text input. Chain `.placeholder("...")` for a hint.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let name = dapp.text_input("Name").placeholder("Ada Lovelace");
    /// dapp.text("Hello, {}!", name.value(), None);
    /// ```
    pub fn text_input(&self, label: &str) -> Field<String> {
        self.add_field(Field::text(label))
    }

    /// A multi-line text input. Chain `.rows(n)` to set its height.
    pub fn textarea(&self, label: &str) -> Field<String> {
        self.add_field(Field::textarea(label))
    }

    /// A number input starting at `initial`. Chain `.min()`, `.max()` and
    /// `.step()` to constrain it.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let age = dapp.number("Age", 30.0).min(0.0).max(120.0).step(1.0);
    /// dapp.text("Age: {}", age.value(), None);
    /// ```
    pub fn number(&self, label: &str, initial: f64) -> Field<f64> {
        self.add_field(Field::number(label, initial))
    }

    /// A slider from `min` to `max`, starting at `initial`, with the current
    /// value shown beside the label. Chain `.step()` for steps other than 1.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let opacity = dapp.slider("Opacity", 0.0, 1.0, 0.8).step(0.05);
    /// ```
    pub fn slider(&self, label: &str, min: f64, max: f64, initial: f64) -> Field<f64> {
        self.add_field(Field::slider(label, min, max, initial))
    }

    /// A number input for whole numbers, starting at `initial`. Its value is
    /// an `i64`. Chain `.min()`, `.max()` and `.step()` to constrain it.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let copies = dapp.integer("Copies", 1).min(1).max(99);
    /// dapp.text("Printing {} copies", copies.value(), None);
    /// ```
    pub fn integer(&self, label: &str, initial: i64) -> Field<i64> {
        self.add_field(Field::integer(label, initial))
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
    pub fn integer_slider(&self, label: &str, min: i64, max: i64, initial: i64) -> Field<i64> {
        self.add_field(Field::integer_slider(label, min, max, initial))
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

/// Buttons, and the plain text box that came before typed inputs
impl Dapp {
    /// Returns an input field
    ///
    /// # Example
    ///
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(main)]
    /// fn main() {
    ///     let dapp = Dapp::new();
    ///     let input = dapp.input("What is your name?");
    ///     text!("Hello, {}!", input.text());
    /// }
    /// ```
    pub fn input(&self, placeholder: &str) -> SimpleInput {
        let el = SimpleInput::new(placeholder);
        self.append(el.get_element());
        el
    }

    /// Returns a button
    ///
    /// # Example
    ///
    /// ```no_run
    /// use dappr::prelude::*;
    /// use wasm_bindgen::prelude::*;
    ///
    /// #[wasm_bindgen(main)]
    /// fn main() {
    ///     let dapp = Dapp::new();
    ///     let button = dapp.button("Press me!");
    ///     button.pressed(move || {
    ///         text!("Button pressed");
    ///     });
    /// }
    /// ```
    pub fn button(&self, label: &str) -> Button {
        let el = Button::new(label);
        self.append(el.get_element());
        el
    }
}

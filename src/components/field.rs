//! ## Field: typed, labelled inputs
//!
//! A [`Field<T>`] is a form control together with its label and a
//! [`Signal<T>`] holding its current value, already converted to the right
//! type: `f64` for numbers and sliders, `i64` for their whole-number forms,
//! `bool` for checkboxes and switches, `String` for text, and your own type
//! for selects and radios.
//!
//! The binding goes both ways: when the user changes the control the Signal
//! is set, and when your code sets the Signal the control shows the new value.
use crate::communication::IntoSignal;
use crate::communication::signals::Signal;
use crate::components::suggest::{self, Suggestions};
use crate::data::DataError;
use crate::data::load::{Loadable, parse_table};
use crate::data::table::DTable;
use crate::framework::dom;
use crate::framework::traits::Component;
use std::cell::Cell;
use std::collections::HashSet;
use std::fmt::Display;
use std::rc::Rc;
use std::str::FromStr;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement};

thread_local! {
    /// Source of unique `name`s, so each radio group is its own group.
    static NEXT_GROUP: Cell<u32> = const { Cell::new(0) };
}

/// Calls `on_event` every time `event` fires on `el`, for as long as `el`
/// is on the page.
fn listen(el: &HtmlElement, event: &str, mut on_event: impl FnMut() + 'static) {
    dom::bind(el, dom::on(el, event, move |_| on_event()));
}

fn input_el(input_type: &str) -> HtmlInputElement {
    let input: HtmlInputElement = dom::create_element("input").unchecked_into();
    input.set_type(input_type);
    input
}

/// `<label><span>text</span>control</label>`, or with the control first for
/// checkboxes and switches, where the text goes to the right of the box.
fn labelled(label: &str, control: &HtmlElement, control_first: bool) -> (HtmlElement, HtmlElement) {
    let wrapper = dom::create_element("label");
    let text = dom::create_element("span");
    text.set_text_content(Some(label));
    let (first, second) = if control_first {
        (control, &text)
    } else {
        (&text, control)
    };
    wrapper.append_child(first).expect("Failed to build field");
    wrapper.append_child(second).expect("Failed to build field");
    (wrapper, text)
}

/// A labelled form control bound to a [`Signal<T>`].
///
/// # Example
/// ```ignore
/// use dappr::prelude::*;
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) {
///     let age = dapp.number("Age", 30.0).min(0.0).max(120.0);
///     text!("In ten years you will be {}", age.value().map(|a| a + 10.0));
/// }
/// ```
pub struct Field<T> {
    el: HtmlElement,
    control: HtmlElement,
    signal: Signal<T>,
    /// Which values the control can show: a select's or radio group's
    /// options. `None` takes any value.
    accepts: Option<Accepts<T>>,
    /// The list under a text input that has [`suggest`](Field::suggest).
    suggestions: Option<Suggestions>,
}

/// A check of whether a field's control can show a value.
type Accepts<T> = Rc<dyn Fn(&T) -> bool>;

// By hand, not derived: a derive would ask for `T: Clone`, and another
// handle to the field needs no copy of its value.
impl<T> Clone for Field<T> {
    fn clone(&self) -> Self {
        Field {
            el: self.el.clone(),
            control: self.control.clone(),
            signal: self.signal.clone(),
            accepts: self.accepts.clone(),
            suggestions: self.suggestions.clone(),
        }
    }
}

impl<T> Field<T> {
    /// A field from its parts, for inputs built elsewhere in the crate,
    /// such as [`MultiSelect`](crate::components::multiselect::MultiSelect).
    pub(crate) fn from_parts(el: HtmlElement, control: HtmlElement, signal: Signal<T>) -> Self {
        Field {
            el,
            control,
            signal,
            accepts: None,
            suggestions: None,
        }
    }
}

impl<T: Clone + 'static> Field<T> {
    /// The reactive value of the field. Pass it to `text!`, `map` it, or
    /// `subscribe` to it.
    pub fn value(&self) -> Signal<T> {
        self.signal.clone()
    }

    /// The current value.
    pub fn get(&self) -> T {
        self.signal.get()
    }

    /// Sets the value. The control on the page updates to match.
    pub fn set(&self, value: impl Into<T>) {
        self.signal.set(value.into());
    }

    /// Changes the value in place, as [`Signal::update`] does. The control
    /// on the page updates to match:
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let quantity = dapp.integer("Quantity", 3);
    /// dapp.button("Double").pressed(clone!(quantity => move || {
    ///     quantity.update(|q| *q *= 2)
    /// }));
    /// ```
    pub fn update(&self, change: impl FnOnce(&mut T)) {
        self.signal.update(change);
    }

    /// Chainable form of [`set`](Field::set), to give a field its starting
    /// value: `dapp.text_input("Name").with_value("Ada")`.
    pub fn with_value(self, value: impl Into<T>) -> Self {
        self.set(value);
        self
    }

    /// Disables the control while `disabled` is `true`, and enables it
    /// while it is `false`. Give a Signal of `bool` to follow it. Chainable.
    ///
    /// Calling it (or [`set_disabled`](Field::set_disabled)) again replaces
    /// the previous condition.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let custom = dapp.checkbox("Custom amount", false);
    /// let amount = dapp.number("Amount", 10.0).disabled(custom.value().map(|on| !on));
    /// ```
    pub fn disabled(self, disabled: impl IntoSignal<bool>) -> Self {
        self.set_disabled(disabled);
        self
    }

    /// Disables or enables the control, e.g. from a callback: the same as
    /// [`disabled`](Field::disabled), without taking the field.
    pub fn set_disabled(&self, disabled: impl IntoSignal<bool>) {
        // On a radio group the control is the <fieldset>, which disables
        // every radio inside it.
        let control = self.control.clone();
        dom::follow(&self.el, "disabled", disabled.into_signal(), move |off| {
            dom::toggle_attribute(&control, "disabled", *off)
        });
    }

    /// The control itself (`<input>`, `<select>`, `<textarea>`, or the
    /// `<fieldset>` of a radio group), as opposed to
    /// [`element`](Component::element), which is the whole field
    /// including its label.
    pub fn control(&self) -> &HtmlElement {
        &self.control
    }

    fn control_attribute(self, name: &str, value: &str) -> Self {
        self.control
            .set_attribute(name, value)
            .unwrap_or_else(|_| panic!("Cannot set the attribute: {} = {}", name, value));
        self
    }
}

/// Shows the value and the element: `Field { value: 42.0, element: <label> }`.
impl<T: std::fmt::Debug> std::fmt::Debug for Field<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Field")
            .field("value", &self.signal)
            .field(
                "element",
                &crate::framework::traits::ElementSummary(&self.el),
            )
            .finish()
    }
}

impl<T> Component for Field<T> {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

// ---- Text -----------------------------------------------------------------

impl Field<String> {
    /// A single-line text input.
    #[doc(hidden)]
    pub fn text(label: &str) -> Self {
        let input = input_el("text");
        let signal = Signal::new(String::new());

        let (input_in, signal_in) = (input.clone(), signal.clone());
        listen(&input, "input", move || signal_in.set(input_in.value()));
        let input_out = input.clone();
        crate::framework::dom::bind(
            &input,
            signal.subscribe(move |value| {
                // Only touch the control when it differs, so typing does not
                // move the cursor.
                if input_out.value() != *value {
                    input_out.set_value(value);
                }
            }),
        );

        let (el, _) = labelled(label, &input, false);
        Field {
            el,
            control: input.into(),
            signal,
            accepts: None,
            suggestions: None,
        }
    }

    /// A multi-line text input.
    #[doc(hidden)]
    pub fn textarea(label: &str) -> Self {
        let area: HtmlTextAreaElement = dom::create_element("textarea").unchecked_into();
        let signal = Signal::new(String::new());

        let (area_in, signal_in) = (area.clone(), signal.clone());
        listen(&area, "input", move || signal_in.set(area_in.value()));
        let area_out = area.clone();
        crate::framework::dom::bind(
            &area,
            signal.subscribe(move |value| {
                if area_out.value() != *value {
                    area_out.set_value(value);
                }
            }),
        );

        let (el, _) = labelled(label, &area, false);
        Field {
            el,
            control: area.into(),
            signal,
            accepts: None,
            suggestions: None,
        }
    }

    /// Greyed-out hint shown while the field is empty. Chainable.
    pub fn placeholder(self, placeholder: &str) -> Self {
        self.control_attribute("placeholder", placeholder)
    }

    /// Suggests values from `options` as the viewer types: the best matches
    /// show in a list under the box, to pick with a click, or with the
    /// arrow keys and Enter. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// let names = vec!["serde".to_string(), "serde_json".to_string(), "tokio".to_string()];
    /// let name = dapp.text_input("Crate").suggest(&names);
    ///
    /// // Options that load later: a Signal, which the list follows.
    /// let loaded: Signal<Vec<String>> = Signal::new(Vec::new());
    /// let other = dapp.text_input("Another crate").suggest(&loaded);
    /// ```
    ///
    /// - Options that start with what is typed come first, shortest first,
    ///   so `serde` comes before `serde_json`; then options that contain it
    ///   elsewhere, in their own order. Case does not matter.
    /// - The list shows ten at a time and says how many more match, so it
    ///   stays quick with hundreds of thousands of options.
    /// - The value is still the text in the box: a suggestion fills it in,
    ///   and typing a value that is not among the options is fine. It works
    ///   with [`in_address`](Field::in_address) as any text input does.
    /// - `options` can be anything `Display`: a `Vec`, a slice or an array
    ///   of it, or a [`Signal`] of a `Vec`. Call it once per input.
    ///
    /// # Panics
    /// On a [`textarea`](crate::app::Dapp::textarea): suggestions are for one line.
    pub fn suggest<S: Display + Clone + 'static>(
        mut self,
        options: impl IntoSignal<Vec<S>>,
    ) -> Self {
        let input: HtmlInputElement =
            self.control.clone().dyn_into().unwrap_or_else(|_| {
                panic!("Field::suggest works on a text input, not a text area")
            });
        // The <span> with the label's text: the box's name, without the
        // list that is also inside the <label>.
        let label = self
            .el
            .first_element_child()
            .expect("A text input has its label");
        let texts = options.into_signal().map(|options: &Vec<S>| {
            options
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<String>>()
        });
        let signal = self.signal.clone();
        self.suggestions = Some(suggest::attach(
            &self.el,
            &label,
            &input,
            texts,
            suggest::Behaviour {
                skip: Box::new(HashSet::new),
                stay_open: false,
                pick: Box::new(move |_, text| signal.set(text.to_string())),
            },
        ));
        self
    }

    /// Matches the suggestions as `prepare` writes them: a function applied
    /// to every option and to what is typed before the two are compared. For
    /// spellings that mean the same, such as `-` and `_` in the names of
    /// crates, or letters with and without accents. Chainable, after
    /// [`suggest`](Field::suggest).
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// // Typing "wasm_b" suggests "wasm-bindgen".
    /// let name = dapp
    ///     .text_input("Crate")
    ///     .suggest(&["wasm-bindgen", "serde_json"])
    ///     .match_as(|text| text.replace('_', "-"));
    /// ```
    ///
    /// `prepare` gets the text in lower case, as case never matters. Only the
    /// matching changes: the list shows the options as they are, with the
    /// part that matched in bold, and the value is still the text typed or
    /// picked.
    ///
    /// # Panics
    /// On a field without suggestions.
    pub fn match_as(self, prepare: impl Fn(&str) -> String + 'static) -> Self {
        self.suggestions
            .as_ref()
            .expect("Field::match_as goes after Field::suggest")
            .match_as(prepare);
        self
    }

    /// Number of visible text lines, for a [`textarea`](crate::app::Dapp::textarea).
    /// Chainable.
    pub fn rows(self, rows: u32) -> Self {
        self.control_attribute("rows", &rows.to_string())
    }
}

// ---- Numbers --------------------------------------------------------------

impl Field<f64> {
    /// Shared by `number` and `slider`: an `<input>` whose value is a number.
    fn numeric(input: &HtmlInputElement, initial: f64) -> Signal<f64> {
        input.set_value_as_number(initial);
        let signal = Signal::new(initial);

        let (input_in, signal_in) = (input.clone(), signal.clone());
        listen(input, "input", move || {
            let value = input_in.value_as_number();
            // Empty or half-typed ("-", "1e") reads as NaN: keep the last
            // good value until the text is a number again.
            if !value.is_nan() {
                signal_in.set(value);
            }
        });
        let input_out = input.clone();
        crate::framework::dom::bind(
            input,
            signal.subscribe(move |value| {
                if input_out.value_as_number() != *value {
                    input_out.set_value_as_number(*value);
                }
            }),
        );
        signal
    }

    /// A number input. Accepts decimals; use [`step`](Field::step) to change
    /// what the arrows add, and [`min`](Field::min) / [`max`](Field::max) for
    /// the allowed range.
    ///
    /// While the box is empty or not a number, the value stays what it last was.
    #[doc(hidden)]
    pub fn number(label: &str, initial: f64) -> Self {
        let input = input_el("number");
        // Without this, browsers flag any decimal as invalid.
        input.set_step("any");
        let signal = Self::numeric(&input, initial);
        let (el, _) = labelled(label, &input, false);
        Field {
            el,
            control: input.into(),
            signal,
            accepts: None,
            suggestions: None,
        }
    }

    /// A slider from `min` to `max`. The current value is shown next to the
    /// label. Between whole numbers it moves in steps of 1; otherwise it
    /// moves freely. Use [`step`](Field::step) to choose the step yourself.
    #[doc(hidden)]
    pub fn slider(label: &str, min: f64, max: f64, initial: f64) -> Self {
        let input = input_el("range");
        // Range before value: the browser clamps the value to the range it
        // knows about at the time.
        input.set_min(&min.to_string());
        input.set_max(&max.to_string());
        // A slider steps by 1 by default, which would silently move a
        // starting value such as 0.8 (on 0..1) to a whole number. When the
        // range or the start is not whole, allow any value until `.step()`
        // says otherwise.
        if [min, max, initial].iter().any(|v| v.fract() != 0.0) {
            input.set_step("any");
        }
        let signal = Self::numeric(&input, initial);

        let (el, text) = labelled(label, &input, false);
        // A <span>, not an <output>: <output> is a labelable element, and
        // coming first it would become what the <label> labels, instead of
        // the slider.
        let output = dom::create_element("span");
        output.set_class_name("dappr-field-value");
        output.set_text_content(Some(&initial.to_string()));
        text.after_with_node_1(&output)
            .expect("Failed to build slider");
        crate::framework::dom::bind(
            &input,
            signal.subscribe(move |value| output.set_text_content(Some(&value.to_string()))),
        );

        Field {
            el,
            control: input.into(),
            signal,
            accepts: None,
            suggestions: None,
        }
    }

    /// Sets a range attribute, then makes the control and the value agree
    /// again: the browser snaps a slider to its range and step, so the value
    /// is re-applied under the new rule, and whatever the control then shows
    /// becomes the value.
    fn range_attribute(self, name: &str, value: f64) -> Self {
        let field = self.control_attribute(name, &value.to_string());
        let input: &HtmlInputElement = field.control.unchecked_ref();
        let wanted = field.signal.get();
        input.set_value_as_number(wanted);
        let shown = input.value_as_number();
        if !shown.is_nan() && shown != wanted {
            field.signal.set(shown);
        }
        field
    }

    /// Smallest allowed value. Chainable.
    pub fn min(self, min: impl Into<f64>) -> Self {
        self.range_attribute("min", min.into())
    }

    /// Largest allowed value. Chainable.
    pub fn max(self, max: impl Into<f64>) -> Self {
        self.range_attribute("max", max.into())
    }

    /// Distance between allowed values: `1` for whole numbers, `0.01` for
    /// cents. Chainable.
    pub fn step(self, step: impl Into<f64>) -> Self {
        self.range_attribute("step", step.into())
    }
}

// ---- Whole numbers ----------------------------------------------------------

/// Largest whole number a browser number holds exactly (2^53 - 1).
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// `value` as a whole number, if it is one a browser can hold exactly.
fn whole(value: f64) -> Option<i64> {
    (value.fract() == 0.0 && value.abs() <= MAX_SAFE_INTEGER).then_some(value as i64)
}

impl Field<i64> {
    /// Shared by `integer` and `integer_slider`: an `<input>` whose value is
    /// a whole number.
    fn whole_number(input: &HtmlInputElement, initial: i64) -> Signal<i64> {
        input.set_value_as_number(initial as f64);
        let signal = Signal::new(initial);

        let (input_in, signal_in) = (input.clone(), signal.clone());
        listen(input, "input", move || {
            // Empty, half-typed ("-") or not whole ("2.5"): keep the last
            // good value until the text is a whole number again. (NaN is
            // not whole either.)
            if let Some(value) = whole(input_in.value_as_number()) {
                signal_in.set(value);
            }
        });
        let input_out = input.clone();
        crate::framework::dom::bind(
            input,
            signal.subscribe(move |value| {
                if input_out.value_as_number() != *value as f64 {
                    input_out.set_value_as_number(*value as f64);
                }
            }),
        );
        signal
    }

    /// A number input for whole numbers. The arrows add 1; use
    /// [`step`](Field::step) to change that, and [`min`](Field::min) /
    /// [`max`](Field::max) for the allowed range.
    ///
    /// While the box is empty, or holds something that is not a whole
    /// number, the value stays what it last was.
    #[doc(hidden)]
    pub fn integer(label: &str, initial: i64) -> Self {
        let input = input_el("number");
        input.set_step("1");
        // Phones show a keypad of digits.
        input
            .set_attribute("inputmode", "numeric")
            .expect("Failed to build field");
        let signal = Self::whole_number(&input, initial);
        let (el, _) = labelled(label, &input, false);
        Field {
            el,
            control: input.into(),
            signal,
            accepts: None,
            suggestions: None,
        }
    }

    /// A slider over the whole numbers from `min` to `max`. The current value
    /// is shown next to the label. It moves in steps of 1; use
    /// [`step`](Field::step) for others.
    #[doc(hidden)]
    pub fn integer_slider(label: &str, min: i64, max: i64, initial: i64) -> Self {
        let input = input_el("range");
        // Range before value: the browser clamps the value to the range it
        // knows about at the time.
        input.set_min(&min.to_string());
        input.set_max(&max.to_string());
        input.set_step("1");
        let signal = Self::whole_number(&input, initial);

        let (el, text) = labelled(label, &input, false);
        // A <span>, not an <output>: see `slider`.
        let output = dom::create_element("span");
        output.set_class_name("dappr-field-value");
        output.set_text_content(Some(&initial.to_string()));
        text.after_with_node_1(&output)
            .expect("Failed to build slider");
        crate::framework::dom::bind(
            &input,
            signal.subscribe(move |value| output.set_text_content(Some(&value.to_string()))),
        );

        Field {
            el,
            control: input.into(),
            signal,
            accepts: None,
            suggestions: None,
        }
    }

    /// Sets a range attribute, then makes the control and the value agree
    /// again, as for numbers.
    fn range_attribute(self, name: &str, value: i64) -> Self {
        let field = self.control_attribute(name, &value.to_string());
        let input: &HtmlInputElement = field.control.unchecked_ref();
        let wanted = field.signal.get();
        input.set_value_as_number(wanted as f64);
        if let Some(shown) = whole(input.value_as_number()) {
            if shown != wanted {
                field.signal.set(shown);
            }
        }
        field
    }

    /// Smallest allowed value. Chainable.
    pub fn min(self, min: impl Into<i64>) -> Self {
        self.range_attribute("min", min.into())
    }

    /// Largest allowed value. Chainable.
    pub fn max(self, max: impl Into<i64>) -> Self {
        self.range_attribute("max", max.into())
    }

    /// Distance between allowed values: `5` to count in fives. Chainable.
    pub fn step(self, step: impl Into<i64>) -> Self {
        self.range_attribute("step", step.into())
    }
}

// ---- Booleans -------------------------------------------------------------

impl Field<bool> {
    fn boolean(label: &str, initial: bool, switch: bool) -> Self {
        let input = input_el("checkbox");
        if switch {
            input
                .set_attribute("role", "switch")
                .expect("Failed to build switch");
        }
        input.set_checked(initial);
        let signal = Signal::new(initial);

        let (input_in, signal_in) = (input.clone(), signal.clone());
        listen(&input, "change", move || signal_in.set(input_in.checked()));
        let input_out = input.clone();
        crate::framework::dom::bind(
            &input,
            signal.subscribe(move |value| input_out.set_checked(*value)),
        );

        let (el, _) = labelled(label, &input, true);
        // Pico spaces text-like controls but not a lone checkbox; this class
        // gives it the same room below (see dappr.css).
        el.set_class_name("dappr-field-check");
        Field {
            el,
            control: input.into(),
            signal,
            accepts: None,
            suggestions: None,
        }
    }

    /// A checkbox.
    #[doc(hidden)]
    pub fn checkbox(label: &str, initial: bool) -> Self {
        Self::boolean(label, initial, false)
    }

    /// An on/off switch: a checkbox drawn as a toggle.
    #[doc(hidden)]
    pub fn switch(label: &str, initial: bool) -> Self {
        Self::boolean(label, initial, true)
    }
}

// ---- Files ---------------------------------------------------------------

/// A file the user picked with a [`file_upload`](crate::app::Dapp::file_upload)
/// field, already read into memory.
#[derive(Debug, Clone, PartialEq)]
pub struct UploadedFile {
    name: String,
    mime: String,
    bytes: Rc<Vec<u8>>,
}

impl UploadedFile {
    /// A file from its parts. The browser builds these for you; this is for
    /// tests and for data that comes from somewhere else.
    pub fn new(name: &str, mime: &str, bytes: Vec<u8>) -> Self {
        UploadedFile {
            name: name.to_string(),
            mime: mime.to_string(),
            bytes: Rc::new(bytes),
        }
    }

    /// The file's name, without any path.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The MIME type the browser reports (`text/csv`, ...); may be empty.
    pub fn mime(&self) -> &str {
        &self.mime
    }

    /// The file's content.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Size in bytes.
    pub fn size(&self) -> usize {
        self.bytes.len()
    }

    /// The content as text. Bytes that are not valid UTF-8 are replaced
    /// with the "unknown character" mark rather than causing an error.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }

    /// The content as a table: JSON for `.json` files, tab-separated for
    /// `.tsv`, comma-separated otherwise (see [`parse_table`]).
    pub fn table(&self) -> Result<DTable, DataError> {
        parse_table(&self.name, &self.mime, &self.text())
    }
}

impl Field<Option<UploadedFile>> {
    /// A file picker. The value is `None` until the user picks a file, then
    /// the file, read into memory. The file stays in the browser: nothing
    /// is sent anywhere.
    ///
    /// Setting the value to `None` clears the picker.
    #[doc(hidden)]
    pub fn file(label: &str) -> Self {
        let input = input_el("file");
        let signal: Signal<Option<UploadedFile>> = Signal::new(None);
        // Reading is asynchronous. If the user picks again before a read
        // finishes, only the newest pick may set the value.
        let latest = Rc::new(Cell::new(0u64));

        let (input_in, signal_in) = (input.clone(), signal.clone());
        listen(&input, "change", move || {
            let pick = latest.get() + 1;
            latest.set(pick);
            let Some(file) = input_in.files().and_then(|files| files.get(0)) else {
                signal_in.set(None);
                return;
            };
            let (signal, latest) = (signal_in.clone(), Rc::clone(&latest));
            spawn_local(async move {
                let Ok(buffer) = JsFuture::from(file.array_buffer()).await else {
                    return;
                };
                if latest.get() != pick {
                    return;
                }
                let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
                signal.set(Some(UploadedFile::new(&file.name(), &file.type_(), bytes)));
            });
        });
        let input_out = input.clone();
        crate::framework::dom::bind(
            &input,
            signal.subscribe(move |value| {
                if value.is_none() {
                    input_out.set_value("");
                }
            }),
        );

        let (el, _) = labelled(label, &input, false);
        Field {
            el,
            control: input.into(),
            signal,
            accepts: None,
            suggestions: None,
        }
    }

    /// Which files the picker offers: extensions and/or MIME types,
    /// comma-separated, e.g. `".csv,.tsv,.json"`. Chainable.
    ///
    /// This is a convenience for the user, not a check: they can still pick
    /// any file.
    pub fn accept(self, accept: &str) -> Self {
        self.control_attribute("accept", accept)
    }

    /// The picked file as a table: [`Idle`](Loadable::Idle) until a file is
    /// picked, then [`Ready`](Loadable::Ready) with the table, or
    /// [`Failed`](Loadable::Failed) if the file cannot be read as one.
    ///
    /// ```ignore
    /// let upload = dapp.file_upload("Your data").accept(".csv,.json");
    /// let data = upload.table();
    /// dapp.load_status(&data);
    /// dapp.table(&data);
    /// ```
    pub fn table(&self) -> Signal<Loadable<DTable>> {
        self.signal.map(|file| match file {
            None => Loadable::Idle,
            Some(file) => file.table().into(),
        })
    }
}

// ---- In the address ---------------------------------------------------------

impl<T: Clone + PartialEq + Display + FromStr + 'static> Field<T> {
    /// Keeps the field's value in the page's address, as `?name=value`, so
    /// a link to the page opens it with that value. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// // Opened as /app/?crate=tokio, the input starts on "tokio"; typing
    /// // "serde" makes the address /app/?crate=serde.
    /// let name = dapp.text_input("Crate").in_address("crate");
    ///
    /// // Any input whose value reads back from its text: numbers,
    /// // switches, selects and radios.
    /// let year = dapp.select("Year", &[2024, 2025, 2026]).in_address("year");
    /// ```
    ///
    /// - The address wins at the start: the field opens on its value.
    /// - A value that does not read as the field's type, or is not one of a
    ///   select's or radio's options, is left out, and the field keeps its
    ///   own.
    /// - At the value the field started with, the parameter is left out of
    ///   the address, so an app nobody has touched keeps a plain address.
    /// - The address changes in place: no reload, and no entry in the
    ///   browser's history for each change. Back and Forward still move the
    ///   field when they change the address.
    ///
    /// The parameter is the same Signal as
    /// [`Dapp::query_param`](crate::app::Dapp::query_param)`(name)`.
    pub fn in_address(self, name: &str) -> Self {
        let param = crate::app::address::param(name);
        let start = self.get();
        let accepts = self.accepts.clone();
        let read = move |text: &str| -> Option<T> {
            let value = text.parse::<T>().ok()?;
            accepts
                .as_ref()
                .is_none_or(|accepts| accepts(&value))
                .then_some(value)
        };

        // From the address: at the start, then after Back and Forward or
        // code that sets the parameter. No parameter means the start value.
        let from_address = {
            let (field, start) = (self.signal.clone(), start.clone());
            move |text: &String| {
                let value = if text.is_empty() {
                    start.clone()
                } else {
                    match read(text) {
                        Some(value) => value,
                        None => return,
                    }
                };
                if field.get() != value {
                    field.set(value);
                }
            }
        };
        // To the address: the field's value, or nothing at its start value.
        let to_address = {
            let param = param.clone();
            move |value: &T| {
                let text = if *value == start {
                    String::new()
                } else {
                    value.to_string()
                };
                if param.get() != text {
                    param.set(text);
                }
            }
        };

        from_address(&param.get());
        // What the address says now: the field's value, which also drops a
        // parameter the field could not use.
        to_address(&self.get());
        dom::bind(&self.el, self.signal.subscribe(to_address));
        dom::bind(&self.el, param.subscribe(from_address));
        self
    }
}

// ---- Choices --------------------------------------------------------------

/// A check that a value is one of `options`.
fn one_of<T: Clone + PartialEq + 'static>(options: &[T]) -> Accepts<T> {
    let options = options.to_vec();
    Rc::new(move |value| options.contains(value))
}

impl<T: Display + Clone + PartialEq + 'static> Field<T> {
    fn require_options(kind: &str, options: &[T]) {
        assert!(
            !options.is_empty(),
            "Field::{kind} needs at least one option to choose from"
        );
    }

    /// A dropdown to pick one of `options`. Starts on the first one.
    ///
    /// The value is the option itself, not its text, so `options` can be
    /// numbers, strings, or any type of yours that is `Display + Clone +
    /// PartialEq`. Setting the value to something that is not one of the
    /// options leaves the dropdown where it was.
    ///
    /// # Panics
    /// If `options` is empty.
    #[doc(hidden)]
    pub fn select(label: &str, options: &[T]) -> Self {
        Self::require_options("select", options);
        let select: HtmlSelectElement = dom::create_element("select").unchecked_into();
        for option in options {
            let el = dom::create_element("option");
            el.set_text_content(Some(&option.to_string()));
            select.append_child(&el).expect("Failed to build select");
        }
        let signal = Signal::new(options[0].clone());

        let (select_in, signal_in, options_in) = (select.clone(), signal.clone(), options.to_vec());
        listen(&select, "change", move || {
            if let Some(option) = options_in.get(select_in.selected_index() as usize) {
                signal_in.set(option.clone());
            }
        });
        let (select_out, options_out) = (select.clone(), options.to_vec());
        crate::framework::dom::bind(
            &select,
            signal.subscribe(move |value| {
                if let Some(index) = options_out.iter().position(|option| option == value) {
                    select_out.set_selected_index(index as i32);
                }
            }),
        );

        let (el, _) = labelled(label, &select, false);
        Field {
            el,
            control: select.into(),
            signal,
            accepts: Some(one_of(options)),
            suggestions: None,
        }
    }

    /// Radio buttons to pick one of `options`. Starts on the first one.
    ///
    /// Like [`select`](Field::select), the value is the option itself.
    ///
    /// # Panics
    /// If `options` is empty.
    #[doc(hidden)]
    pub fn radio(label: &str, options: &[T]) -> Self {
        Self::require_options("radio", options);
        let group = NEXT_GROUP.with(|next| {
            let id = next.get();
            next.set(id + 1);
            format!("dappr-radio-{id}")
        });
        let fieldset = dom::create_element("fieldset");
        let legend = dom::create_element("legend");
        legend.set_text_content(Some(label));
        fieldset
            .append_child(&legend)
            .expect("Failed to build radio group");

        let signal = Signal::new(options[0].clone());
        let mut inputs = Vec::with_capacity(options.len());
        for (index, option) in options.iter().enumerate() {
            let input = input_el("radio");
            input.set_name(&group);
            input.set_checked(index == 0);

            let (input_in, signal_in, option_in) = (input.clone(), signal.clone(), option.clone());
            listen(&input, "change", move || {
                if input_in.checked() {
                    signal_in.set(option_in.clone());
                }
            });

            let (row, _) = labelled(&option.to_string(), &input, true);
            fieldset
                .append_child(&row)
                .expect("Failed to build radio group");
            inputs.push(input);
        }

        let options_out = options.to_vec();
        crate::framework::dom::bind(
            &fieldset,
            signal.subscribe(move |value| {
                if let Some(index) = options_out.iter().position(|option| option == value) {
                    inputs[index].set_checked(true);
                }
            }),
        );

        Field {
            el: fieldset.clone(),
            control: fieldset,
            signal,
            accepts: Some(one_of(options)),
            suggestions: None,
        }
    }
}

//! ## MultiSelect: several values from a list
//!
//! A [`MultiSelect<T>`] picks any number of values from a list of options,
//! however long: the values picked show as chips, and a box under them
//! finds more, with the same suggestions as
//! [`Field::suggest`](crate::components::field::Field::suggest). Its value
//! is a `Vec<T>` of the options picked, in the order they were picked.
use crate::communication::IntoSignal;
use crate::communication::signals::Signal;
use crate::components::field::Field;
use crate::components::suggest::{self, Behaviour, Suggestions};
use crate::framework::dom;
use crate::framework::traits::Component;
use std::cell::Cell;
use std::collections::HashSet;
use std::fmt::Display;
use std::ops::Deref;
use std::str::FromStr;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent};

thread_local! {
    /// Numbers each multi-select, for the id that names its box.
    static NEXT_MULTISELECT: Cell<u32> = const { Cell::new(0) };
}

/// Picks several values from a list of options. Made by
/// [`Dapp::multiselect`](crate::app::Dapp::multiselect).
///
/// It is a [`Field<Vec<T>>`](Field) for everything but how it is built:
/// [`value`](Field::value), [`get`](Field::get), [`set`](Field::set),
/// [`update`](Field::update) and [`set_disabled`](Field::set_disabled) work
/// as on any field.
///
/// ```no_run
/// use dappr::prelude::*;
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) {
///     let picked = dapp.multiselect("Compare", &["serde", "tokio", "rand", "syn"]);
///     text!("{} picked", picked.value().map(|names| names.len()));
/// }
/// ```
///
/// - A click on a chip, or Enter or Space on it, takes that value out.
///   Backspace in the empty box takes out the last one.
/// - The list leaves out the values already picked, and stays open after a
///   pick, for the next one.
/// - The value can hold only options: typing a value that is not among them
///   picks nothing.
pub struct MultiSelect<T> {
    field: Field<Vec<T>>,
    options: Signal<Vec<T>>,
    input: HtmlInputElement,
    suggestions: Suggestions,
}

// By hand, not derived: a derive would ask for `T: Clone`.
impl<T> Clone for MultiSelect<T> {
    fn clone(&self) -> Self {
        MultiSelect {
            field: self.field.clone(),
            options: self.options.clone(),
            input: self.input.clone(),
            suggestions: self.suggestions.clone(),
        }
    }
}

impl<T> Deref for MultiSelect<T> {
    type Target = Field<Vec<T>>;

    fn deref(&self) -> &Field<Vec<T>> {
        &self.field
    }
}

/// Shows the values picked and the element.
impl<T: std::fmt::Debug> std::fmt::Debug for MultiSelect<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The field shows the values picked and the element.
        let field: &dyn std::fmt::Debug = &self.field;
        f.debug_tuple("MultiSelect").field(field).finish()
    }
}

impl<T> Component for MultiSelect<T> {
    fn element(&self) -> &HtmlElement {
        self.field.element()
    }
}

impl<T: Display + Clone + PartialEq + 'static> MultiSelect<T> {
    /// A multi-select labelled `label`, over `options`: a `Vec`, a slice or
    /// an array of them, or a [`Signal`] of a `Vec` for options that load
    /// later. Nothing is picked at the start.
    #[doc(hidden)]
    pub fn new(label: &str, options: impl IntoSignal<Vec<T>>) -> Self {
        let id = NEXT_MULTISELECT.with(|next| {
            let id = next.get();
            next.set(id + 1);
            id
        });
        let options = options.into_signal();
        let signal: Signal<Vec<T>> = Signal::new(Vec::new());

        // <fieldset class="dappr-multiselect">
        //   <legend>label</legend>
        //   <div class="dappr-chips"><button class="dappr-chip">...</div>
        //   <input>
        // </fieldset>
        let fieldset = dom::create_element("fieldset");
        fieldset.set_class_name(crate::DAPPR_STYLE::dappr_multiselect);
        let legend = dom::create_element("legend");
        legend.set_id(&format!("dappr-multiselect-{id}"));
        legend.set_text_content(Some(label));
        let chips = dom::create_element("div");
        chips.set_class_name(crate::DAPPR_STYLE::dappr_chips);
        let input: HtmlInputElement = dom::create_element("input").unchecked_into();
        input.set_type("text");
        for part in [&legend, &chips, input.as_ref()] {
            fieldset
                .append_child(part)
                .expect("Failed to build the multi-select");
        }

        let texts = options.map(|options: &Vec<T>| {
            options
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<String>>()
        });
        let picked = signal.clone();
        let (options_in, signal_in, input_in) = (options.clone(), signal.clone(), input.clone());
        let suggestions = suggest::attach(
            &fieldset,
            &legend,
            &input,
            texts,
            Behaviour {
                skip: Box::new(move || {
                    picked.with(|values| {
                        values
                            .iter()
                            .map(ToString::to_string)
                            .collect::<HashSet<_>>()
                    })
                }),
                stay_open: true,
                pick: Box::new(move |index, _| {
                    let Some(option) = options_in.with(|options| options.get(index).cloned())
                    else {
                        return;
                    };
                    input_in.set_value("");
                    signal_in.update(|values| {
                        if !values.contains(&option) {
                            values.push(option);
                        }
                    });
                }),
            },
        );

        // The chips: drawn again whenever the value changes.
        let draw = {
            let (chips, suggestions) = (chips.clone(), suggestions.clone());
            move |values: &Vec<T>| {
                chips.set_inner_html("");
                for (at, value) in values.iter().enumerate() {
                    let text = value.to_string();
                    let chip = dom::create_element("button");
                    chip.set_class_name(crate::DAPPR_STYLE::dappr_chip);
                    let _ = chip.set_attribute("type", "button");
                    let _ = chip.set_attribute("aria-label", &format!("Remove {text}"));
                    let _ = chip.set_attribute("data-at", &at.to_string());
                    let cross = dom::create_element("span");
                    let _ = cross.set_attribute("aria-hidden", "true");
                    cross.set_text_content(Some("×"));
                    let _ = chip.append_with_str_1(&text);
                    let _ = chip.append_with_node_1(&cross);
                    chips
                        .append_child(&chip)
                        .expect("Failed to build the multi-select");
                }
                suggestions.refresh();
            }
        };
        dom::bind(&fieldset, signal.subscribe(draw));

        // A chip takes its value out, then the box has the focus, as the
        // chip is gone.
        let (signal_out, input_out) = (signal.clone(), input.clone());
        dom::bind(
            &fieldset,
            dom::on(&chips, "click", move |event| {
                let at = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .and_then(|target| target.closest("[data-at]").ok().flatten())
                    .and_then(|chip| chip.get_attribute("data-at"))
                    .and_then(|at| at.parse::<usize>().ok());
                if let Some(at) = at {
                    signal_out.update(|values| {
                        if at < values.len() {
                            values.remove(at);
                        }
                    });
                    let _ = input_out.focus();
                }
            }),
        );

        // Backspace in the empty box takes out the last value.
        let (signal_back, input_back) = (signal.clone(), input.clone());
        dom::bind(
            &fieldset,
            dom::on(&input, "keydown", move |event| {
                let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                    return;
                };
                if key.key() == "Backspace"
                    && input_back.value().is_empty()
                    && !(key.ctrl_key() || key.meta_key() || key.alt_key())
                    && !signal_back.with(Vec::is_empty)
                {
                    signal_back.update(|values| {
                        values.pop();
                    });
                    event.prevent_default();
                }
            }),
        );

        MultiSelect {
            // The <fieldset> is also the control: disabling it disables the
            // box and every chip.
            field: Field::from_parts(fieldset.clone(), fieldset, signal),
            options,
            input,
            suggestions,
        }
    }

    /// Starts with some values picked: anything that lists them, such as
    /// `["serde", "tokio"]` or a `Vec`. Chainable.
    pub fn with_value<V: Into<T>>(self, values: impl IntoIterator<Item = V>) -> Self {
        self.field
            .set(values.into_iter().map(Into::into).collect::<Vec<T>>());
        self
    }

    /// Matches the options as `prepare` writes them: a function applied to
    /// every option and to what is typed before the two are compared, for
    /// spellings that mean the same. Only the matching changes. Chainable; see
    /// [`Field::match_as`].
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// // Typing "wasm_b" finds "wasm-bindgen".
    /// let picked = dapp
    ///     .multiselect("Compare", &["wasm-bindgen", "serde_json"])
    ///     .match_as(|text| text.replace('_', "-"));
    /// ```
    pub fn match_as(self, prepare: impl Fn(&str) -> String + 'static) -> Self {
        self.suggestions.match_as(prepare);
        self
    }

    /// Disables the multi-select while `disabled` is `true`: the box and
    /// every chip. Give a Signal of `bool` to follow it. Chainable.
    pub fn disabled(self, disabled: impl IntoSignal<bool>) -> Self {
        self.field.set_disabled(disabled);
        self
    }

    /// Greyed-out hint in the box while it is empty, such as
    /// `"Add a crate…"`. Chainable.
    pub fn placeholder(self, placeholder: &str) -> Self {
        self.input.set_placeholder(placeholder);
        self
    }
}

impl<T: Display + Clone + PartialEq + FromStr + 'static> MultiSelect<T> {
    /// Keeps the values picked in the page's address, as
    /// `?name=serde,tokio`, so a link to the page opens with them picked.
    /// Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// // Opened as /app/?crates=serde,tokio, both start picked.
    /// let picked = dapp
    ///     .multiselect("Compare", &["serde", "tokio", "rand"].map(String::from))
    ///     .in_address("crates");
    /// ```
    ///
    /// It works as [`Field::in_address`] does, with the values joined by
    /// commas:
    /// - A value in the address that does not read as the type, or is not
    ///   one of the options, is left out. While the options are still empty
    ///   (still loading), any value that reads is taken.
    /// - A value with a comma in its text cannot go in the address, and is
    ///   left out of it; it stays picked on the page.
    /// - At the values it started with, the parameter is left out of the
    ///   address.
    pub fn in_address(self, name: &str) -> Self {
        let param = crate::app::address::param(name);
        let start = self.field.get();
        let options = self.options.clone();
        let read = move |text: &str| -> Vec<T> {
            let mut values: Vec<T> = Vec::new();
            for part in text
                .split(',')
                .map(str::trim)
                .filter(|part| !part.is_empty())
            {
                let Ok(value) = part.parse::<T>() else {
                    continue;
                };
                let known = options.with(|options| options.is_empty() || options.contains(&value));
                if known && !values.contains(&value) {
                    values.push(value);
                }
            }
            values
        };

        let signal = self.field.value();
        let from_address = {
            let (signal, start) = (signal.clone(), start.clone());
            move |text: &String| {
                // What the values would write already: nothing to take, and
                // values the address cannot hold stay picked.
                if !text.is_empty() && signal.with(|current| address_text(current) == *text) {
                    return;
                }
                let values = if text.is_empty() {
                    start.clone()
                } else {
                    read(text)
                };
                if signal.with(|current| *current != values) {
                    signal.set(values);
                }
            }
        };
        let to_address = {
            let param = param.clone();
            move |values: &Vec<T>| {
                let text = if *values == start {
                    String::new()
                } else {
                    address_text(values)
                };
                if param.with(|current| *current != text) {
                    param.set(text);
                }
            }
        };

        from_address(&param.get());
        to_address(&signal.get());
        let el = self.field.element().clone();
        dom::bind(&el, signal.subscribe(to_address));
        dom::bind(&el, param.subscribe(from_address));
        self
    }
}

/// The values as the address holds them: their texts, joined by commas,
/// leaving out any text that has a comma of its own.
fn address_text<T: Display>(values: &[T]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .filter(|text| !text.contains(','))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_values_join_with_commas_leaving_out_those_with_one() {
        assert_eq!(address_text(&["serde", "tokio"]), "serde,tokio");
        assert_eq!(address_text(&["a,b", "c"]), "c");
        assert_eq!(address_text::<u32>(&[]), "");
        assert_eq!(address_text(&[1.5, 2.0]), "1.5,2");
    }
}

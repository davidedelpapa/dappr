//! Suggestions under a text box: the best matches for what is typed, in a
//! list the viewer picks from with the mouse or the keyboard. The engine
//! behind [`Field::suggest`](crate::components::field::Field::suggest) and
//! [`MultiSelect`](crate::components::multiselect::MultiSelect).
//!
//! It follows the WAI-ARIA combobox pattern: the box is a `combobox` that
//! controls a `listbox`, and the option the arrow keys are on is its
//! `aria-activedescendant`, so the focus never leaves the box.
use crate::communication::signals::Signal;
use crate::framework::dom;
use std::cell::{Cell, RefCell};
use std::collections::{BinaryHeap, HashSet};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent};

/// How many suggestions the list shows at once.
pub(crate) const SHOWN: usize = 10;

thread_local! {
    /// Numbers each list, for the ids that tie the box to its options.
    static NEXT_LIST: Cell<u32> = const { Cell::new(0) };
}

/// A choice the viewer made: the option's index, and its text.
type Pick = Box<dyn Fn(usize, &str)>;

/// What the list does for the input it serves.
pub(crate) struct Behaviour {
    /// The options to leave out, by their text: those already picked.
    pub(crate) skip: Box<dyn Fn() -> HashSet<String>>,
    /// After a pick, the list stays open on what is left, for several picks
    /// in a row.
    pub(crate) stay_open: bool,
    /// The viewer picked the option at `index` in the options, whose text is
    /// the second argument.
    pub(crate) pick: Pick,
}

/// A handle on a list made by [`attach`].
#[derive(Clone)]
pub(crate) struct Suggestions {
    view: Rc<View>,
}

impl Suggestions {
    /// Draws the list again if it is open, after what it leaves out changed.
    pub(crate) fn refresh(&self) {
        if self.view.state.borrow().open {
            self.view.show();
        }
    }
}

struct View {
    input: HtmlInputElement,
    popup: HtmlElement,
    listbox: HtmlElement,
    note: HtmlElement,
    list_id: String,
    behaviour: Behaviour,
    state: RefCell<State>,
}

#[derive(Default)]
struct State {
    /// The options' texts, and the same in lower case, for matching.
    texts: Vec<String>,
    lower: Vec<String>,
    /// The options listed, by their index in `texts`.
    shown: Vec<usize>,
    /// Which of `shown` the arrow keys are on.
    active: Option<usize>,
    open: bool,
}

/// Gives `input` a list of suggestions from `options`, which may change (as
/// when they finish loading). Everything it sets up is tied to `owner`, and
/// ends when `owner` leaves the page. `label` names the box.
///
/// The input is moved into a new `<span class="dappr-combobox">` in its
/// place, which also holds the list.
pub(crate) fn attach(
    owner: &HtmlElement,
    label: &Element,
    input: &HtmlInputElement,
    options: Signal<Vec<String>>,
    behaviour: Behaviour,
) -> Suggestions {
    let id = NEXT_LIST.with(|next| {
        let id = next.get();
        next.set(id + 1);
        id
    });
    let list_id = format!("dappr-suggestions-{id}");

    let wrapper = dom::create_element("span");
    wrapper.set_class_name(crate::DAPPR_STYLE::dappr_combobox);
    if let Some(parent) = input.parent_node() {
        let _ = parent.replace_child(&wrapper, input);
    }
    wrapper
        .append_child(input)
        .expect("Failed to build the suggestions");

    let popup = dom::create_element("span");
    popup.set_class_name(crate::DAPPR_STYLE::dappr_suggestions);
    dom::toggle_attribute(&popup, "hidden", true);
    let listbox = dom::create_element("span");
    listbox.set_id(&list_id);
    set(&listbox, "role", "listbox");
    let note = dom::create_element("span");
    note.set_class_name(crate::DAPPR_STYLE::dappr_suggestions_note);
    popup
        .append_child(&listbox)
        .expect("Failed to build the suggestions");
    popup
        .append_child(&note)
        .expect("Failed to build the suggestions");
    wrapper
        .append_child(&popup)
        .expect("Failed to build the suggestions");

    // Named by its label alone: inside a <label>, the options' text would
    // otherwise join the box's name.
    if label.id().is_empty() {
        label.set_id(&format!("{list_id}-label"));
    }
    set(input, "aria-labelledby", &label.id());
    set(input, "role", "combobox");
    set(input, "aria-autocomplete", "list");
    set(input, "aria-expanded", "false");
    set(input, "aria-controls", &list_id);
    // The browser's own suggestions would cover the list.
    set(input, "autocomplete", "off");

    let view = Rc::new(View {
        input: input.clone(),
        popup,
        listbox,
        note,
        list_id,
        behaviour,
        state: RefCell::new(State::default()),
    });

    // The options: kept with a lower-case copy, made once per change.
    let options_in = view.clone();
    let take = move |texts: &Vec<String>| {
        {
            let mut state = options_in.state.borrow_mut();
            state.lower = texts.iter().map(|text| text.to_lowercase()).collect();
            state.texts = texts.clone();
        }
        options_in.refresh_if_open();
    };
    options.with(|texts| take(texts));
    dom::bind(owner, options.subscribe(take));

    listen(&view, owner);
    Suggestions { view }
}

fn listen(view: &Rc<View>, owner: &HtmlElement) {
    let input: &HtmlElement = view.input.as_ref();

    // Typing: the best matches, or nothing for an empty box.
    let on_input = view.clone();
    dom::bind(
        owner,
        dom::on(input, "input", move |_| {
            if on_input.input.value().is_empty() {
                on_input.close();
            } else {
                on_input.show();
            }
        }),
    );

    // A click in the box opens the list, from the first options if empty.
    let on_click = view.clone();
    dom::bind(
        owner,
        dom::on(input, "click", move |_| {
            if !on_click.state.borrow().open {
                on_click.show();
            }
        }),
    );

    // Leaving the box closes the list. A click on an option keeps the focus
    // in the box (below), so it is not a way out.
    let on_blur = view.clone();
    dom::bind(owner, dom::on(input, "blur", move |_| on_blur.close()));

    let on_key = view.clone();
    dom::bind(
        owner,
        dom::on(input, "keydown", move |event| {
            let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                return;
            };
            if key.ctrl_key() || key.meta_key() {
                return;
            }
            let open = on_key.state.borrow().open;
            match key.key().as_str() {
                "ArrowDown" if !open => on_key.show(),
                "ArrowDown" => on_key.step(1),
                "ArrowUp" if open => on_key.step(-1),
                "Enter" if open => {
                    let active = on_key.state.borrow().active;
                    match active {
                        Some(at) => on_key.pick(at),
                        None => return,
                    }
                }
                "Escape" if open => on_key.close(),
                _ => return,
            }
            event.prevent_default();
        }),
    );

    // The list: a press keeps the focus in the box; a click picks.
    dom::bind(
        owner,
        dom::on(&view.popup, "mousedown", move |event| {
            event.prevent_default()
        }),
    );
    let on_pick = view.clone();
    dom::bind(
        owner,
        dom::on(&view.listbox, "click", move |event| {
            // Inside a <label>, a click would also go on to the box.
            event.prevent_default();
            let Some(option) = event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
                .and_then(|target| target.closest("[role=option]").ok().flatten())
            else {
                return;
            };
            let at = option
                .get_attribute("data-at")
                .and_then(|at| at.parse::<usize>().ok());
            if let Some(at) = at {
                on_pick.pick(at);
            }
        }),
    );
}

impl View {
    fn refresh_if_open(&self) {
        if self.state.borrow().open {
            self.show();
        }
    }

    /// Opens the list on the best matches for what is in the box.
    fn show(&self) {
        let query = self.input.value().to_lowercase();
        let skip = (self.behaviour.skip)();
        let total = {
            let mut state = self.state.borrow_mut();
            let State {
                texts,
                lower,
                shown,
                active,
                open,
            } = &mut *state;
            let (best, total) = best_matches(lower, query.trim(), SHOWN, |index| {
                !skip.is_empty() && skip.contains(&texts[index])
            });
            *shown = best;
            *active = None;
            *open = true;
            total
        };
        self.draw(query.trim(), total);
    }

    fn draw(&self, query: &str, total: usize) {
        let state = self.state.borrow();
        self.listbox.set_inner_html("");
        for (at, &index) in state.shown.iter().enumerate() {
            let option = dom::create_element("span");
            option.set_id(&format!("{}-{at}", self.list_id));
            set(&option, "role", "option");
            set(&option, "aria-selected", "false");
            set(&option, "data-at", &at.to_string());
            write_with_match(&option, &state.texts[index], &state.lower[index], query);
            self.listbox
                .append_child(&option)
                .expect("Failed to build the suggestions");
        }
        // Nothing to say for an empty box, or before there are options.
        let quiet = query.is_empty() || state.texts.is_empty();
        let note = note_text(state.shown.len(), total, quiet);
        self.note.set_text_content(Some(&note));
        // Open with something in it: options, or the note that says why not.
        let has_content = !state.shown.is_empty() || !note.is_empty();
        dom::toggle_attribute(&self.popup, "hidden", !has_content);
        set(
            &self.input,
            "aria-expanded",
            if state.shown.is_empty() {
                "false"
            } else {
                "true"
            },
        );
        let _ = self.input.remove_attribute("aria-activedescendant");
    }

    fn close(&self) {
        {
            let mut state = self.state.borrow_mut();
            if !state.open {
                return;
            }
            state.open = false;
            state.active = None;
        }
        dom::toggle_attribute(&self.popup, "hidden", true);
        set(&self.input, "aria-expanded", "false");
        let _ = self.input.remove_attribute("aria-activedescendant");
    }

    /// Moves the arrow keys' option by `by`, stopping at the ends; up from
    /// the first goes back to the box.
    fn step(&self, by: isize) {
        let (from, to) = {
            let mut state = self.state.borrow_mut();
            let count = state.shown.len();
            if count == 0 {
                return;
            }
            let from = state.active;
            let to = match (from, by > 0) {
                (None, true) => Some(0),
                (None, false) => None,
                (Some(at), true) => Some((at + 1).min(count - 1)),
                (Some(0), false) => None,
                (Some(at), false) => Some(at - 1),
            };
            state.active = to;
            (from, to)
        };
        let option = |at: usize| {
            self.listbox
                .query_selector(&format!("[data-at=\"{at}\"]"))
                .ok()
                .flatten()
        };
        if let Some(old) = from.and_then(option) {
            let _ = old.set_attribute("aria-selected", "false");
        }
        match to.and_then(option) {
            Some(new) => {
                let _ = new.set_attribute("aria-selected", "true");
                set(&self.input, "aria-activedescendant", &new.id());
            }
            None => {
                let _ = self.input.remove_attribute("aria-activedescendant");
            }
        }
    }

    /// The viewer picked the option at `at` in the list.
    fn pick(&self, at: usize) {
        let picked = {
            let state = self.state.borrow();
            state
                .shown
                .get(at)
                .map(|&index| (index, state.texts[index].clone()))
        };
        let Some((index, text)) = picked else {
            return;
        };
        (self.behaviour.pick)(index, &text);
        if self.behaviour.stay_open {
            self.show();
        } else {
            self.close();
        }
    }
}

fn set(el: &Element, name: &str, value: &str) {
    el.set_attribute(name, value)
        .unwrap_or_else(|_| panic!("Cannot set the attribute: {name} = {value}"));
}

/// Writes `text` into `el`, with the first match of `query` in bold. Only
/// where lower case keeps every letter's length, so that the match falls on
/// the same letters in `text` as in `lower`.
fn write_with_match(el: &Element, text: &str, lower: &str, query: &str) {
    let found = (!query.is_empty() && text.len() == lower.len())
        .then(|| lower.find(query))
        .flatten()
        .filter(|&at| text.is_char_boundary(at) && text.is_char_boundary(at + query.len()));
    let Some(at) = found else {
        el.set_text_content(Some(text));
        return;
    };
    let (before, rest) = text.split_at(at);
    let (matched, after) = rest.split_at(query.len());
    let bold = dom::create_element("strong");
    bold.set_text_content(Some(matched));
    let _ = el.append_with_str_1(before);
    let _ = el.append_with_node_1(&bold);
    let _ = el.append_with_str_1(after);
}

/// Under the list: how many more match, or that nothing does, unless
/// `quiet`.
fn note_text(shown: usize, total: usize, quiet: bool) -> String {
    if total == 0 && quiet {
        String::new()
    } else if total == 0 {
        "No match".to_string()
    } else if total > shown {
        let more = crate::charts::group_thousands(&(total - shown).to_string());
        format!("{more} more: keep typing to narrow them down")
    } else {
        String::new()
    }
}

/// The best `limit` options for `query` (already in lower case), by index,
/// and how many match in all.
///
/// Options that start with the query come first, shortest first, so that
/// `serde` comes before `serde_json`; then options that contain it
/// elsewhere, in their own order. An empty query matches every option, in
/// its own order. `skip` leaves options out. One pass, keeping only the best
/// `limit`, so a long list costs little more than reading it.
pub(crate) fn best_matches(
    lower: &[String],
    query: &str,
    limit: usize,
    skip: impl Fn(usize) -> bool,
) -> (Vec<usize>, usize) {
    if query.is_empty() {
        let mut every = (0..lower.len()).filter(|&index| !skip(index));
        let best: Vec<usize> = every.by_ref().take(limit).collect();
        let total = best.len() + every.count();
        return (best, total);
    }
    let mut starts: BinaryHeap<(usize, usize)> = BinaryHeap::new();
    let mut contains: Vec<usize> = Vec::new();
    let mut total = 0;
    for (index, option) in lower.iter().enumerate() {
        if skip(index) {
            continue;
        }
        if option.starts_with(query) {
            total += 1;
            starts.push((option.len(), index));
            if starts.len() > limit {
                starts.pop();
            }
        } else if option.contains(query) {
            total += 1;
            if contains.len() < limit {
                contains.push(index);
            }
        }
    }
    let mut best: Vec<usize> = starts
        .into_sorted_vec()
        .into_iter()
        .map(|(_, index)| index)
        .collect();
    best.extend(contains);
    best.truncate(limit);
    (best, total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lower(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_lowercase()).collect()
    }

    #[test]
    fn test_names_that_start_with_it_come_first_shortest_first() {
        let names = lower(&["serde_json", "my_serde", "serde", "Serde_derive", "tokio"]);
        let (best, total) = best_matches(&names, "serde", 10, |_| false);
        assert_eq!(best, [2, 0, 3, 1]);
        assert_eq!(total, 4);
    }

    #[test]
    fn test_only_the_best_are_kept_but_all_are_counted() {
        let names: Vec<String> = (0..1000).map(|n| format!("crate{n}")).collect();
        let (best, total) = best_matches(&names, "crate", 3, |_| false);
        // Shortest first, then in their own order.
        assert_eq!(best, [0, 1, 2]);
        assert_eq!(total, 1000);
        let (best, total) = best_matches(&names, "99", 3, |_| false);
        assert_eq!(best, [99, 199, 299]);
        // 99, 199 to 899 by hundreds, and 990 to 999.
        assert_eq!(total, 19);
    }

    #[test]
    fn test_an_empty_query_lists_options_in_their_order() {
        let names = lower(&["b", "a", "c"]);
        assert_eq!(best_matches(&names, "", 2, |_| false), (vec![0, 1], 3));
    }

    #[test]
    fn test_skipped_options_are_left_out() {
        let names = lower(&["serde", "serde_json", "tokio"]);
        let (best, total) = best_matches(&names, "", 10, |index| index == 0);
        assert_eq!(best, [1, 2]);
        assert_eq!(total, 2);
    }

    #[test]
    fn test_the_note_says_how_many_more() {
        assert_eq!(note_text(10, 10, false), "");
        assert_eq!(note_text(0, 0, false), "No match");
        assert_eq!(note_text(0, 0, true), "");
        assert_eq!(
            note_text(10, 12_345, false),
            "12,335 more: keep typing to narrow them down"
        );
    }
}

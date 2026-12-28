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
use std::ops::Range;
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

/// How the app prepares a text before it is matched: `replace('_', "-")`.
type Prepare = Rc<dyn Fn(&str) -> String>;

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
        self.view.refresh_if_open();
    }

    /// Matches what `prepare` makes of the options' texts and of what is
    /// typed, both given to it in lower case.
    pub(crate) fn match_as(&self, prepare: impl Fn(&str) -> String + 'static) {
        *self.view.prepare.borrow_mut() = Some(Rc::new(prepare));
        self.view.prepare_options();
        self.view.refresh_if_open();
    }
}

struct View {
    input: HtmlInputElement,
    popup: HtmlElement,
    listbox: HtmlElement,
    note: HtmlElement,
    list_id: String,
    behaviour: Behaviour,
    prepare: RefCell<Option<Prepare>>,
    state: RefCell<State>,
}

#[derive(Default)]
struct State {
    /// The options' texts, and the same as they are matched: in lower case,
    /// and prepared as the app says.
    texts: Vec<String>,
    matched: Vec<String>,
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
        prepare: RefCell::new(None),
        state: RefCell::new(State::default()),
    });

    // The options: kept with a copy to match, made once per change.
    let options_in = view.clone();
    let take = move |texts: &Vec<String>| {
        options_in.state.borrow_mut().texts = texts.clone();
        options_in.prepare_options();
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
    /// `text` as it is matched.
    fn as_matched(&self, text: &str) -> String {
        let lower = text.to_lowercase();
        let prepare = self.prepare.borrow().clone();
        match prepare {
            Some(prepare) => prepare(&lower),
            None => lower,
        }
    }

    /// Makes the copy of the options that is matched.
    fn prepare_options(&self) {
        let texts = std::mem::take(&mut self.state.borrow_mut().texts);
        let matched = texts.iter().map(|text| self.as_matched(text)).collect();
        let mut state = self.state.borrow_mut();
        state.texts = texts;
        state.matched = matched;
    }

    fn refresh_if_open(&self) {
        if self.state.borrow().open {
            self.show();
        }
    }

    /// Opens the list on the best matches for what is in the box.
    fn show(&self) {
        let query = self.as_matched(self.input.value().trim());
        let skip = (self.behaviour.skip)();
        let total = {
            let mut state = self.state.borrow_mut();
            let State {
                texts,
                matched,
                shown,
                active,
                open,
            } = &mut *state;
            let (best, total) = best_matches(matched, &query, SHOWN, |index| {
                !skip.is_empty() && skip.contains(&texts[index])
            });
            *shown = best;
            *active = None;
            *open = true;
            total
        };
        self.draw(&query, total);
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
            let text = &state.texts[index];
            let found = matched_part(text, query, |text| self.as_matched(text));
            write_with_match(&option, text, found);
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

/// The part of `text` that `query` matches first, in bytes, where
/// `as_matched` writes a text as it is matched.
///
/// The match is found in the text as matched, whose letters may be fewer or
/// more than those of `text`. How long each beginning of `text` becomes says
/// which of its letters they came from.
fn matched_part(
    text: &str,
    query: &str,
    as_matched: impl Fn(&str) -> String,
) -> Option<Range<usize>> {
    if query.is_empty() {
        return None;
    }
    let from = as_matched(text).find(query)?;
    let to = from + query.len();
    let mut start = None;
    for (at, letter) in text.char_indices() {
        let end = at + letter.len_utf8();
        let so_far = as_matched(&text[..end]).len();
        if start.is_none() && so_far > from {
            start = Some(at);
        }
        if so_far >= to {
            return start.map(|start| start..end);
        }
    }
    None
}

/// Writes `text` into `el`, with the part that matched in bold.
fn write_with_match(el: &Element, text: &str, matched: Option<Range<usize>>) {
    let Some(matched) = matched else {
        el.set_text_content(Some(text));
        return;
    };
    let bold = dom::create_element("strong");
    bold.set_text_content(Some(&text[matched.clone()]));
    let _ = el.append_with_str_1(&text[..matched.start]);
    let _ = el.append_with_node_1(&bold);
    let _ = el.append_with_str_1(&text[matched.end..]);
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

/// The best `limit` options for `query`, by index, and how many match in all.
/// Both are texts as they are matched: see `View::as_matched`.
///
/// Options that start with the query come first, shortest first, so that
/// `serde` comes before `serde_json`; then options that contain it
/// elsewhere, in their own order. An empty query matches every option, in
/// its own order. `skip` leaves options out. One pass, keeping only the best
/// `limit`, so a long list costs little more than reading it.
pub(crate) fn best_matches(
    options: &[String],
    query: &str,
    limit: usize,
    skip: impl Fn(usize) -> bool,
) -> (Vec<usize>, usize) {
    if query.is_empty() {
        let mut every = (0..options.len()).filter(|&index| !skip(index));
        let best: Vec<usize> = every.by_ref().take(limit).collect();
        let total = best.len() + every.count();
        return (best, total);
    }
    let mut starts: BinaryHeap<(usize, usize)> = BinaryHeap::new();
    let mut contains: Vec<usize> = Vec::new();
    let mut total = 0;
    for (index, option) in options.iter().enumerate() {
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
    fn test_the_part_that_matched_is_found_in_the_text_itself() {
        let part = |text: &'static str, query: &str, prepare: fn(&str) -> String| {
            matched_part(text, query, |text| prepare(&text.to_lowercase())).map(|at| &text[at])
        };
        let plain = |text: &str| text.to_string();
        assert_eq!(part("My_Serde", "serde", plain), Some("Serde"));
        assert_eq!(part("tokio", "serde", plain), None);
        assert_eq!(part("tokio", "", plain), None);
        // Lower case can take more letters: "\u{130}" becomes two.
        assert_eq!(part("\u{130}zmir", "zmir", plain), Some("zmir"));

        // One letter for another, letters left out, and accents.
        let dashes = |text: &str| text.replace('_', "-");
        assert_eq!(part("wasm_bindgen", "m-b", dashes), Some("m_b"));
        let letters = |text: &str| text.replace(['-', '_'], "");
        assert_eq!(part("wasm-bindgen", "wasmb", letters), Some("wasm-b"));
        assert_eq!(part("wasm-bindgen", "bind", letters), Some("bind"));
        let bare = |text: &str| text.replace('\u{e9}', "e").replace('\u{df}', "ss");
        assert_eq!(part("Caf\u{e9} Noir", "cafe", bare), Some("Caf\u{e9}"));
        assert_eq!(part("Gro\u{df}stadt", "sst", bare), Some("\u{df}st"));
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

//! Tabs: a row of labels above a set of panels, one panel shown at a time.
//!
//! ```no_run
//! use dappr::prelude::*;
//!
//! #[dappr::main]
//! fn app(dapp: &Dapp) {
//!     let [chart, data] = dapp.tabs(["Chart", "Data"]);
//!     chart.text("Shown first.");
//!     data.text("Shown once its label is clicked.");
//! }
//! ```
use crate::app::Dapp;
use crate::app::address;
use crate::app::layout::Container;
use crate::communication::signals::Signal;
use crate::framework::dom;
use crate::framework::traits::Component;
use std::cell::Cell;
use std::ops::Deref;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent};

thread_local! {
    /// Numbers each set of tabs, for the ids that tie a tab to its panel.
    static NEXT_GROUP: Cell<u32> = const { Cell::new(0) };
}

/// One tab of a set made by [`Dapp::tabs`]: the panel shown while its label
/// is picked.
///
/// It dereferences to [`Container`], so you fill the panel like the page,
/// with charts, tables, inputs or more layout.
///
/// ```no_run
/// # use dappr::prelude::*;
/// # let dapp = Dapp::new();
/// let [overview, versions] = dapp.tabs(["Overview", "Versions"]);
/// overview.text("Shown first.");
/// versions.text("Shown once its label is clicked.");
///
/// // Show a tab from code, or follow whether it is shown:
/// versions.select();
/// let on_versions = versions.shown(); // Signal<bool>
/// dapp.caption(on_versions.map(|on| {
///     if *on { "Newest first." } else { "" }.to_string()
/// }));
/// ```
///
/// A clone is another handle to the same tab.
#[derive(Clone)]
pub struct Tab {
    panel: Container,
    index: usize,
    selected: Signal<usize>,
}

impl std::fmt::Debug for Tab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tab")
            .field("index", &self.index)
            .field("selected", &self.selected)
            .field("panel", &self.panel)
            .finish()
    }
}

impl Tab {
    /// Shows this tab, as a click on its label would. For tabs made by
    /// [`tabs_in_address`](Dapp::tabs_in_address) the address follows, but
    /// without a new step in the browser's history: only the viewer's own
    /// picks are steps that Back undoes.
    pub fn select(&self) {
        if self.selected.get() != self.index {
            self.selected.set(self.index);
        }
    }

    /// Whether this tab is the one shown, as a Signal: `true` while it is.
    ///
    /// Use it to show something outside the tabs that belongs to one of them,
    /// or to start costly work only once its tab is opened.
    pub fn shown(&self) -> Signal<bool> {
        let index = self.index;
        self.selected.map(move |selected| *selected == index)
    }
}

impl Deref for Tab {
    type Target = Container;
    fn deref(&self) -> &Container {
        &self.panel
    }
}

/// Tabs
impl Dapp {
    /// Tabs: a row of labels, and under it one panel per label, of which
    /// one is shown at a time. Clicking a label shows its panel. You get one
    /// [`Tab`] per label, to fill like the page, so the number of tabs is the
    /// number of names you bind.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let sales = Signal::new(DTable::new());
    /// let [chart, data] = dapp.tabs(["Chart", "Data"]);
    /// chart.line_chart(&sales, "month", "revenue");
    /// data.table(&sales);
    /// ```
    ///
    /// The first tab is shown to begin with. A chart takes the width of its
    /// panel when its tab is shown. On the keyboard, the left and right
    /// arrows move between the labels, and Home and End go to the first and
    /// the last.
    ///
    /// To show a tab from code, or to follow which one is shown, use
    /// [`Tab::select`] and [`Tab::shown`]. With no labels, nothing is added.
    pub fn tabs<const N: usize>(&self, labels: [&str; N]) -> [Tab; N] {
        self.make_tabs(labels, None)
    }

    /// [`tabs`](Dapp::tabs) that keep the tab shown in the page's address,
    /// as the parameter `name`. `?tab=versions` opens the app on the tab
    /// labelled "Versions", and picking a tab changes the address, so a link
    /// copied from the page opens it on the same tab. Each tab the viewer
    /// picks is a step in the browser's history: Back returns to the tab
    /// before.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// // Opened as /app/?tab=release-notes
    /// let [overview, notes] = dapp.tabs_in_address("tab", ["Overview", "Release notes"]);
    /// notes.text("This tab is the one shown.");
    /// ```
    ///
    /// In the address, a tab is its label in lower case, with a dash for
    /// each run of spaces and punctuation: "Release notes" is
    /// `release-notes`. The first tab is no parameter at all. A value that
    /// names no tab is dropped from the address, and the first tab shown.
    pub fn tabs_in_address<const N: usize>(&self, name: &str, labels: [&str; N]) -> [Tab; N] {
        self.make_tabs(labels, Some(name))
    }

    fn make_tabs<const N: usize>(&self, labels: [&str; N], name: Option<&str>) -> [Tab; N] {
        if N == 0 {
            return std::array::from_fn(|_| unreachable!("there are no tabs to make"));
        }
        let group = NEXT_GROUP.with(|next| {
            let group = next.get();
            next.set(group + 1);
            group
        });
        let root = self.child_container("div");
        root.add_class(crate::DAPPR_STYLE::dappr_tabs);
        let list = dom::create_element("div");
        list.set_class_name(crate::DAPPR_STYLE::dappr_tablist);
        set(&list, "role", "tablist");
        root.append(&list);

        let selected = Signal::new(0usize);
        let mut buttons = Vec::with_capacity(N);
        let mut panels = Vec::with_capacity(N);
        let tabs: [Tab; N] = std::array::from_fn(|index| {
            let (tab_id, panel_id) = (
                format!("dappr-tabs-{group}-tab-{index}"),
                format!("dappr-tabs-{group}-panel-{index}"),
            );
            let button = dom::create_element("button");
            button.set_class_name(crate::DAPPR_STYLE::dappr_tab);
            button.set_id(&tab_id);
            button.set_text_content(Some(labels[index]));
            set(&button, "type", "button");
            set(&button, "role", "tab");
            set(&button, "aria-controls", &panel_id);
            list.append_child(&button).expect("Failed to add a tab");

            // The panel belongs to the tabs, which give it its id and hide
            // it; the app fills a plain container inside it, whose id and
            // visibility are the app's own.
            let outer = root.child_container("div");
            let el = outer.element();
            el.set_class_name(crate::DAPPR_STYLE::dappr_tabpanel);
            el.set_id(&panel_id);
            set(el, "role", "tabpanel");
            set(el, "aria-labelledby", &tab_id);
            set(el, "tabindex", "0");

            buttons.push(button);
            panels.push(el.clone());
            Tab {
                panel: outer.container(),
                index,
                selected: selected.clone(),
            }
        });
        let buttons = Rc::new(buttons);
        let root_el = root.element();

        // In the address: which tab to start on, and the link both ways.
        let address = name.map(|name| (name.to_string(), Rc::new(slugs(&labels))));
        if let Some((name, slugs)) = &address {
            let param = address::param(name);
            let start = param.get();
            let at = index_of(slugs, &start).unwrap_or(0);
            selected.set(at);
            // Drops a value that names no tab, or that names the first.
            let value = value_of(slugs, at);
            if value != start {
                param.set(value);
            }
            let (to_address, slugs_out) = (param.clone(), slugs.clone());
            dom::bind(
                root_el,
                selected.subscribe(move |at| {
                    let value = value_of(&slugs_out, *at);
                    if to_address.get() != value {
                        to_address.set(value);
                    }
                }),
            );
            let (from_address, slugs_in) = (selected.clone(), slugs.clone());
            dom::bind(
                root_el,
                param.subscribe(move |value| {
                    if let Some(at) = index_of(&slugs_in, value) {
                        if from_address.get() != at {
                            from_address.set(at);
                        }
                    }
                }),
            );
        }

        // What is shown follows the selected tab.
        let show = {
            let buttons = buttons.clone();
            move |at: &usize| {
                for (index, (button, panel)) in buttons.iter().zip(&panels).enumerate() {
                    let on = index == *at;
                    set(button, "aria-selected", if on { "true" } else { "false" });
                    button.set_tab_index(if on { 0 } else { -1 });
                    dom::toggle_attribute(panel, "hidden", !on);
                }
            }
        };
        show(&selected.get());
        dom::bind(root_el, selected.subscribe(show));

        // The viewer picks a tab: in the address, a step in the history.
        let pick = {
            let selected = selected.clone();
            Rc::new(move |at: usize| {
                if let Some((name, slugs)) = &address {
                    address::push(name, &value_of(slugs, at));
                }
                if selected.get() != at {
                    selected.set(at);
                }
            })
        };
        for (index, button) in buttons.iter().enumerate() {
            let pick = pick.clone();
            dom::bind(root_el, dom::on(button, "click", move |_| pick(index)));
        }
        dom::bind(
            root_el,
            dom::on(&list, "keydown", move |event| {
                let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                    return;
                };
                // Alt+Left is the browser's Back: leave such keys alone.
                if key.alt_key() || key.ctrl_key() || key.meta_key() {
                    return;
                }
                let Some(at) = event
                    .target()
                    .and_then(|target| target.dyn_into::<HtmlElement>().ok())
                    .and_then(|target| buttons.iter().position(|button| *button == target))
                else {
                    return;
                };
                let last = buttons.len() - 1;
                let to = match key.key().as_str() {
                    "ArrowRight" if at == last => 0,
                    "ArrowRight" => at + 1,
                    "ArrowLeft" if at == 0 => last,
                    "ArrowLeft" => at - 1,
                    "Home" => 0,
                    "End" => last,
                    _ => return,
                };
                event.prevent_default();
                pick(to);
                let _ = buttons[to].focus();
            }),
        );
        tabs
    }
}

fn set(el: &HtmlElement, name: &str, value: &str) {
    el.set_attribute(name, value)
        .unwrap_or_else(|_| panic!("Cannot set the attribute: {name} = {value}"));
}

/// The address value of each tab: its label in lower case, with one dash
/// for each run of other characters. A label with no letters or digits is
/// `tab-2` for the second tab, and a value already taken gets the tab's
/// number after it, so that every tab has its own.
fn slugs(labels: &[&str]) -> Vec<String> {
    let mut taken: Vec<String> = Vec::with_capacity(labels.len());
    for (index, label) in labels.iter().enumerate() {
        let mut slug = String::new();
        for c in label.chars().flat_map(char::to_lowercase) {
            if c.is_alphanumeric() {
                slug.push(c);
            } else if !slug.is_empty() && !slug.ends_with('-') {
                slug.push('-');
            }
        }
        while slug.ends_with('-') {
            slug.pop();
        }
        if slug.is_empty() {
            slug = format!("tab-{}", index + 1);
        }
        let mut unique = slug.clone();
        let mut n = index + 1;
        while taken.contains(&unique) {
            unique = format!("{slug}-{n}");
            n += 1;
        }
        taken.push(unique);
    }
    taken
}

/// The tab an address value names: the first tab for none.
fn index_of(slugs: &[String], value: &str) -> Option<usize> {
    if value.is_empty() {
        return Some(0);
    }
    slugs.iter().position(|slug| slug == value)
}

/// What the address says for tab `at`: nothing for the first.
fn value_of(slugs: &[String], at: usize) -> String {
    if at == 0 {
        String::new()
    } else {
        slugs[at].clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slugs_are_labels_in_lower_case_with_dashes() {
        assert_eq!(
            slugs(&["Overview", "Release notes", "  C++ / Rust!  ", "Données"]),
            ["overview", "release-notes", "c-rust", "données"]
        );
    }

    #[test]
    fn test_every_tab_gets_its_own_slug() {
        assert_eq!(
            slugs(&["Chart", "chart", "★", "Chart"]),
            ["chart", "chart-2", "tab-3", "chart-4"]
        );
        // A label that reads like a numbered slug does not collide either.
        assert_eq!(slugs(&["A", "a-2", "a"]), ["a", "a-2", "a-3"]);
    }

    #[test]
    fn test_the_first_tab_is_no_parameter() {
        let slugs = slugs(&["Overview", "Versions"]);
        assert_eq!(value_of(&slugs, 0), "");
        assert_eq!(value_of(&slugs, 1), "versions");
        assert_eq!(index_of(&slugs, ""), Some(0));
        assert_eq!(index_of(&slugs, "overview"), Some(0));
        assert_eq!(index_of(&slugs, "versions"), Some(1));
        assert_eq!(index_of(&slugs, "Versions"), None);
    }
}

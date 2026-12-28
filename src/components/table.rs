//! ## Table: a view of a [`DTable`]
//!
//! Shows a table of data on the page. Give it a `DTable` for a fixed table,
//! or a `Signal<DTable>` for one that redraws whenever the data changes --
//! for instance a table filtered by the app's inputs.
//!
//! Every table sorts by a column when its header is clicked. A table can
//! also have a search box ([`Table::search`]), pages ([`Table::page_size`]),
//! headers of its own ([`Table::label`]), number formats ([`Table::format`]
//! for a column, [`Table::format_numbers`] for all), links in a column's
//! cells ([`Table::link`]), and rows that can be clicked
//! ([`Table::row_clicked`], [`Table::selected`]).
//!
//! In debug builds, a label, format, link or sort for a column the data does
//! not have is reported in the browser's console, with the columns there are.
// The idea of a view component over a DTable comes from rustream's
// `<ViewTable>` / `<ViewCsv>` (src/components/dataview.rs). The rendering is
// new: every text and attribute in its HTML is escaped, so cell text is never
// read as HTML, and it no longer cuts text cells to 7 characters.
use crate::charts::{escape, format_compact, format_value, group_thousands};
use crate::communication::IntoSignal;
use crate::communication::signals::Signal;
use crate::data::table::{Cell, DTable, Row};
use crate::framework::dom;
use crate::framework::traits::Component;
use std::cell::{OnceCell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::fmt::Write as _;
use std::ops::Range;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{Element, FocusOptions, HtmlElement, HtmlInputElement, KeyboardEvent};

/// How many rows a [`Table`] shows unless told otherwise, with
/// [`Table::max_rows`] or [`Table::page_size`].
pub const DEFAULT_MAX_ROWS: usize = 1000;

/// How numbers are written, in a [`Table`] ([`Table::format`] and
/// [`Table::format_numbers`]) or a chart
/// ([`Chart::format`](crate::components::chart::Chart::format)). Only the
/// text changes: sorting still uses the numbers.
///
/// ```
/// # use dappr::prelude::*;
/// assert_eq!(Format::Compact.apply(312_000_000.0), "312M");
/// assert_eq!(Format::Decimals(2).apply(1234.5), "1,234.50");
/// assert_eq!(Format::Percent(1).apply(0.125), "12.5%");
/// assert_eq!(Format::with(|n| format!("€{n:.2}")).apply(9.5), "€9.50");
/// ```
#[derive(Clone)]
#[non_exhaustive]
pub enum Format {
    /// Large numbers shortened: `12.9K`, `4.2M`, `1.3B`, as
    /// [`format_compact`] writes them.
    Compact,
    /// This many decimals, with thousands separators: `Decimals(2)` writes
    /// `1234.5` as `1,234.50`, and `Decimals(0)` writes it as `1,235`.
    Decimals(usize),
    /// A fraction as a percentage with this many decimals: `Percent(1)`
    /// writes `0.125` as `12.5%`.
    Percent(usize),
    /// Your own way to write a number. Make it with [`Format::with`].
    Custom(Rc<dyn Fn(f64) -> String>),
}

impl Format {
    /// Your own way to write a column's numbers:
    /// `Format::with(|n| format!("€{n:.2}"))`.
    pub fn with(write: impl Fn(f64) -> String + 'static) -> Format {
        Format::Custom(Rc::new(write))
    }

    /// The number as this format writes it.
    pub fn apply(&self, value: f64) -> String {
        if !value.is_finite() {
            return value.to_string();
        }
        match self {
            Format::Compact => format_compact(value),
            Format::Decimals(decimals) => fixed(value, *decimals),
            Format::Percent(decimals) => format!("{}%", fixed(value * 100.0, *decimals)),
            Format::Custom(write) => write(value),
        }
    }
}

impl fmt::Debug for Format {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Format::Compact => write!(f, "Compact"),
            Format::Decimals(decimals) => write!(f, "Decimals({decimals})"),
            Format::Percent(decimals) => write!(f, "Percent({decimals})"),
            Format::Custom(_) => write!(f, "Custom(..)"),
        }
    }
}

/// `value` with `decimals` decimals and thousands separators, and no
/// "-0.0" for a small negative number rounded to zero.
fn fixed(value: f64, decimals: usize) -> String {
    // Halves round away from zero, as people expect (1,234.5 to 1,235),
    // where `format!` alone rounds them to even (1,234).
    let scale = 10f64.powi(decimals.min(15) as i32);
    let rounded = (value * scale).round() / scale;
    let value = if rounded.is_finite() { rounded } else { value };
    let text = format!("{value:.decimals$}");
    let text = match text.strip_prefix('-') {
        Some(rest) if rest.chars().all(|c| c == '0' || c == '.') => rest.to_string(),
        _ => text,
    };
    group_thousands(&text)
}

type RowCallback = Rc<dyn Fn(&Row)>;
type Href = Rc<dyn Fn(&Row) -> Option<String>>;

/// What the table is set to show, besides the data.
struct State {
    /// The most rows to show, over every page, if the app set it.
    max_rows: Option<usize>,
    /// How many rows a page has, if the table has pages.
    page_size: Option<usize>,
    /// The page shown, counted from 0.
    page: usize,
    /// The column sorted by, and whether it goes from largest or last.
    sort: Option<(String, bool)>,
    /// Whether there is a search box, and what is typed in it.
    searchable: bool,
    query: String,
    /// The headers shown in place of the columns' names.
    labels: HashMap<String, String>,
    formats: Formats,
    links: HashMap<String, Href>,
    /// Whether rows can be clicked: once `row_clicked` or `selected` is used.
    clickable: bool,
    row_clicked: Vec<RowCallback>,
    /// Each row's text as shown, in lower case, for search. Made on the
    /// first search after the data or the formats change.
    haystack: Option<Vec<String>>,
    /// Debug builds: the columns the app has named, each with the method it
    /// named it to, until there is data to check them against.
    #[cfg(debug_assertions)]
    unchecked: Vec<(&'static str, String)>,
}

/// How the table writes its numbers.
#[derive(Default)]
struct Formats {
    by_column: HashMap<String, Format>,
    /// For the columns with none of their own.
    others: Option<Format>,
}

impl Formats {
    /// How the numbers of `column` are written, if not plainly.
    fn of(&self, column: &str) -> Option<&Format> {
        self.by_column.get(column).or(self.others.as_ref())
    }
}

impl State {
    /// Notes that the app named `column` in a call to `method`, so that
    /// debug builds can say so when there is no such column.
    #[cfg_attr(not(debug_assertions), allow(unused_variables))]
    fn named(&mut self, method: &'static str, column: &str) {
        #[cfg(debug_assertions)]
        self.unchecked.push((method, column.to_string()));
    }
}

/// A table of data on the page.
///
/// Click a column's header to sort by it: numbers go largest first, text
/// from A to Z, and a second click turns the order around. A third click
/// brings back the data's own order. Missing values stay last either way.
///
/// # Example
/// ```no_run
/// use dappr::prelude::*;
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) -> Result<(), DataError> {
///     let people = DTable::from_csv("name,age\nAda,36\nAlan,41")?;
///     let min_age = dapp.slider("Minimum age", 0.0, 100.0, 0.0);
///
///     // Redrawn every time the slider moves.
///     let shown = min_age.value().map(move |min| {
///         people.filter(|row| row.number("age") >= Some(*min))
///     });
///     dapp.table(shown);
///     Ok(())
/// }
/// ```
#[derive(Clone)]
pub struct Table {
    el: HtmlElement,
    data: Signal<DTable>,
    selected: Signal<Option<usize>>,
    view: View,
}

/// The parts that are drawn again, and what they are drawn from.
#[derive(Clone)]
struct View {
    /// Scrolls sideways when the table is wider than the page, instead of
    /// stretching the page.
    scroller: HtmlElement,
    note: HtmlElement,
    /// The Previous and Next buttons, there once the table has pages.
    pager: Rc<OnceCell<Pager>>,
    state: Rc<RefCell<State>>,
}

/// The buttons that turn the pages, and the box they are in.
struct Pager {
    buttons: HtmlElement,
    previous: HtmlElement,
    next: HtmlElement,
}

impl Table {
    /// A table showing `source`: a `DTable`, a `Signal<DTable>` to follow,
    /// or a `Signal<Loadable<DTable>>` (empty until the data is ready). See
    /// [`IntoSignal`].
    #[doc(hidden)]
    pub fn new(source: impl IntoSignal<DTable>) -> Self {
        let data = source.into_signal();
        let el = dom::create_element("div");
        el.set_class_name("dappr-table");
        let scroller = child(&el, "div");
        scroller.set_class_name("overflow-auto");
        // Says when rows are left out or how many match a search; a screen
        // reader reads it out when it changes.
        let note = child(&el, "small");
        note.set_class_name("dappr-table-note");
        let _ = note.set_attribute("role", "status");

        let view = View {
            scroller,
            note,
            pager: Rc::new(OnceCell::new()),
            state: Rc::new(RefCell::new(State {
                max_rows: None,
                page_size: None,
                page: 0,
                sort: None,
                searchable: false,
                query: String::new(),
                labels: HashMap::new(),
                formats: Formats::default(),
                links: HashMap::new(),
                clickable: false,
                row_clicked: Vec::new(),
                haystack: None,
                #[cfg(debug_assertions)]
                unchecked: Vec::new(),
            })),
        };
        let selected = Signal::new(None);
        let table = Table {
            el,
            data,
            selected,
            view,
        };
        table.redraw();

        // New data: draw it from the first page, and forget the row picked in
        // the old data.
        let (view, selected) = (table.view.clone(), table.selected.clone());
        dom::bind(
            &table.el,
            table.data.subscribe(move |data| {
                {
                    let mut state = view.state.borrow_mut();
                    state.haystack = None;
                    state.page = 0;
                }
                view.draw(data, None);
                if selected.get().is_some() {
                    selected.set(None);
                }
            }),
        );
        // A row picked, here or by the app: mark it, on its page.
        let (data, view) = (table.data.clone(), table.view.clone());
        dom::bind(
            &table.el,
            table.selected.subscribe(move |picked| {
                let turned =
                    picked.is_some_and(|index| data.with(|data| view.turn_to(data, index)));
                if !turned {
                    mark_selected(&view.scroller, *picked);
                }
            }),
        );
        table.listen();
        table
    }

    /// The data being shown. Set it to change what the table shows.
    pub fn data(&self) -> Signal<DTable> {
        self.data.clone()
    }

    /// Replaces the data being shown.
    pub fn set(&self, table: DTable) {
        self.data.set(table);
    }

    /// Shows at most this many rows (default [`DEFAULT_MAX_ROWS`]), with a
    /// note below the table when rows are left out. A page with tens of
    /// thousands of table rows is slow to draw and to scroll. Sorting and
    /// searching cover every row, so the rows shown are the first in that
    /// order: sorted by downloads, the most downloaded. Chainable.
    ///
    /// To let the viewer reach the other rows, give the table pages with
    /// [`page_size`](Table::page_size). With both, the pages cover the first
    /// `max_rows` rows: a top 100, 25 at a time.
    pub fn max_rows(self, max_rows: usize) -> Self {
        self.view.state.borrow_mut().max_rows = Some(max_rows);
        self.redraw();
        self
    }

    /// Shows the rows in pages of this many, with Previous and Next buttons
    /// below the table and a note that says which rows are shown: "Rows 1–25
    /// of 1,000". When every row fits on one page, there are no buttons.
    /// Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// dapp.table(&crates).page_size(25).search();
    /// ```
    ///
    /// Give it a Signal to let the viewer choose. Each new size goes back to
    /// the first page.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// let rows = dapp.select("Rows per page", &[25, 50, 100]);
    /// dapp.table(&crates).page_size(rows.value());
    /// ```
    ///
    /// Every row can be reached, so [`DEFAULT_MAX_ROWS`] does not apply; a
    /// [`max_rows`](Table::max_rows) of your own does. Sorting and searching
    /// cover every row, not only the page shown, and go back to the first
    /// page, as new data does. A row the app picks with
    /// [`selected`](Table::selected) is shown on its page.
    pub fn page_size(self, rows: impl IntoSignal<usize>) -> Self {
        if self.view.pager.get().is_none() {
            self.add_pager();
        }
        // Forgotten, so that the size is taken as new even if it is the same.
        self.view.state.borrow_mut().page_size = None;
        let (data, view, selected) = (self.data.clone(), self.view.clone(), self.selected.clone());
        dom::follow(&self.el, "page_size", rows.into_signal(), move |rows| {
            let size = Some((*rows).max(1));
            {
                let mut state = view.state.borrow_mut();
                if state.page_size == size {
                    return; // The same size again: stay on this page.
                }
                state.page_size = size;
                state.page = 0;
            }
            let picked = selected.get();
            data.with(|data| view.draw(data, picked));
        });
        self
    }

    /// Adds the Previous and Next buttons, next to the note.
    fn add_pager(&self) {
        let foot = child(&self.el, "div");
        foot.set_class_name("dappr-table-foot");
        let _ = foot.append_child(&self.view.note);
        let buttons = child(&foot, "div");
        buttons.set_class_name("dappr-table-pages");
        let _ = buttons.set_attribute("role", "navigation");
        let label = match self.data.with(|data| data.title().to_string()) {
            title if title.is_empty() => "Pages of the table".to_string(),
            title => format!("Pages of {title}"),
        };
        let _ = buttons.set_attribute("aria-label", &label);

        let button = |text: &str, forward: bool| {
            let button = child(&buttons, "button");
            let _ = button.set_attribute("type", "button");
            button.set_class_name("secondary outline");
            button.set_text_content(Some(text));
            let (data, view, selected) =
                (self.data.clone(), self.view.clone(), self.selected.clone());
            dom::bind(
                &self.el,
                dom::on(&button, "click", move |_| {
                    {
                        // Past the last page, `draw` goes back to it.
                        let mut state = view.state.borrow_mut();
                        state.page = if forward {
                            state.page + 1
                        } else {
                            state.page.saturating_sub(1)
                        };
                    }
                    let picked = selected.get();
                    data.with(|data| view.draw(data, picked));
                }),
            );
            button
        };
        let (previous, next) = (button("Previous", false), button("Next", true));
        let _ = self.view.pager.set(Pager {
            buttons,
            previous,
            next,
        });
    }

    /// Starts sorted by `column`, as if its header had been clicked:
    /// `descending` puts the largest numbers, or the last text, first. The
    /// header shows the order, and clicking headers changes it as usual.
    /// Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// // The most downloaded crates first.
    /// dapp.table(&crates).sort_by("downloads", true);
    /// ```
    pub fn sort_by(self, column: &str, descending: bool) -> Self {
        {
            let mut state = self.view.state.borrow_mut();
            state.sort = Some((column.to_string(), descending));
            state.page = 0;
            state.named("sort_by", column);
        }
        self.redraw();
        self
    }

    /// Adds a search box above the table. Only the rows that contain what
    /// is typed are shown, ignoring case. Every word typed must be in the
    /// row, in any column: "tokio 2024" finds the rows with both. It
    /// searches the text as shown, formats included, and the note below the
    /// table says how many rows match. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// dapp.table(&crates).search();
    /// ```
    pub fn search(self) -> Self {
        if std::mem::replace(&mut self.view.state.borrow_mut().searchable, true) {
            return self;
        }
        let input: HtmlInputElement = dom::create_element("input").unchecked_into();
        input.set_type("search");
        input.set_class_name("dappr-table-search");
        input.set_placeholder("Search");
        let label = match self.data.with(|data| data.title().to_string()) {
            title if title.is_empty() => "Search the table".to_string(),
            title => format!("Search {title}"),
        };
        let _ = input.set_attribute("aria-label", &label);
        let _ = self.el.insert_before(&input, Some(&self.view.scroller));

        let (data, view) = (self.data.clone(), self.view.clone());
        let typed = input.clone();
        dom::bind(
            &self.el,
            dom::on(&input, "input", move |_| {
                {
                    let mut state = view.state.borrow_mut();
                    state.query = typed.value();
                    state.page = 0;
                }
                data.with(|data| view.draw(data, None));
            }),
        );
        self
    }

    /// Shows `label` as the header of `column`, in place of the column's
    /// name. Only the header changes: the column keeps its name everywhere
    /// else, in [`format`](Table::format), [`link`](Table::link) and
    /// `row.number(..)`. To rename the column itself, use
    /// [`DTable::rename`]. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// dapp.table(&crates)
    ///     .label("downloads", "Downloads")
    ///     .label("updated_at", "Last release")
    ///     .format("downloads", Format::Compact);
    /// ```
    pub fn label(self, column: &str, label: &str) -> Self {
        {
            let mut state = self.view.state.borrow_mut();
            state.labels.insert(column.to_string(), label.to_string());
            state.named("label", column);
        }
        self.redraw();
        self
    }

    /// Writes the numbers of `column` in a [`Format`]: compact (`312M`), with
    /// a set number of decimals, as a percentage, or your own way. Other
    /// cells in the column are shown as they are. Sorting still uses the
    /// numbers; searching looks at the text as shown. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// dapp.table(&crates)
    ///     .format("downloads", Format::Compact)     // 312M
    ///     .format("share", Format::Percent(1))      // 12.5%
    ///     .format("size_kb", Format::with(|kb| format!("{kb:.0} KB")));
    /// ```
    pub fn format(self, column: &str, format: Format) -> Self {
        {
            let mut state = self.view.state.borrow_mut();
            state.formats.by_column.insert(column.to_string(), format);
            state.haystack = None;
            state.named("format", column);
        }
        self.redraw();
        self
    }

    /// Writes the numbers of every column in a [`Format`]. A column given its
    /// own with [`format`](Table::format) keeps that one, whichever is
    /// called first. Chainable.
    ///
    /// Use it when the columns are not known in advance, as after a
    /// [`pivot`](DTable::pivot), which makes one per value:
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let downloads = DTable::new();
    /// // date | serde | tokio | ...
    /// dapp.table(downloads.pivot("date", "crate", "downloads"))
    ///     .format_numbers(Format::Compact);
    /// ```
    ///
    /// Years and ids are numbers too. Give such a column its own format, for
    /// instance `.format("year", Format::with(|year| year.to_string()))`.
    pub fn format_numbers(self, format: Format) -> Self {
        {
            let mut state = self.view.state.borrow_mut();
            state.formats.others = Some(format);
            state.haystack = None;
        }
        self.redraw();
        self
    }

    /// Writes the numbers of `columns` in `format`, and every other number
    /// plainly: for the table under a chart, whose columns change with the
    /// data. Takes effect the next time the table is drawn.
    pub(crate) fn set_formats(&self, columns: &[&str], format: Option<&Format>) {
        let mut state = self.view.state.borrow_mut();
        state.formats.by_column = match format {
            Some(format) => columns
                .iter()
                .map(|column| (column.to_string(), format.clone()))
                .collect(),
            None => HashMap::new(),
        };
        state.haystack = None;
    }

    /// Makes the cells of `column` links. `href` gets each row and returns
    /// where its cell links to, or `None` for no link. The cell's text stays
    /// as it is. Chainable.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// dapp.table(&crates)
    ///     // Each crate's name links to its page on crates.io.
    ///     .link("crate", |row| {
    ///         Some(format!("https://crates.io/crates/{}", row.text("crate")?))
    ///     })
    ///     // A column that holds addresses links to them.
    ///     .link("homepage", |row| row.text("homepage").map(String::from));
    /// ```
    ///
    /// Data can hold anything, so only `http:`, `https:` and `mailto:`
    /// addresses, and addresses on the same site (`/crates/serde`,
    /// `#top`), become links. Any other, such as `javascript:`, leaves the
    /// cell as plain text.
    pub fn link(self, column: &str, href: impl Fn(&Row) -> Option<String> + 'static) -> Self {
        {
            let mut state = self.view.state.borrow_mut();
            state.links.insert(column.to_string(), Rc::new(href));
            state.named("link", column);
        }
        self.redraw();
        self
    }

    /// Calls `callback` with the row clicked, every time one is. Rows can
    /// then be clicked, and also picked from the keyboard: Tab to the
    /// table's rows, move with the arrow keys, `Home` and `End`, and press
    /// `Enter` or `Space`. The row is marked, as with [`selected`]. A click
    /// on a link in a cell follows the link instead.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// let picked = Signal::new(String::new());
    /// let board = dapp.table(&crates);
    /// board.row_clicked(clone!(picked => move |row| {
    ///     picked.set(row.text("crate").unwrap_or_default().to_string());
    /// }));
    /// ```
    ///
    /// [`selected`]: Table::selected
    pub fn row_clicked(&self, callback: impl Fn(&Row) + 'static) {
        self.view
            .state
            .borrow_mut()
            .row_clicked
            .push(Rc::new(callback));
        self.make_clickable();
    }

    /// The row picked by a click (or the keyboard): its index in the data,
    /// as [`DTable::row`] takes it, whatever order the table shows. `None`
    /// until a row is picked, and again when the data changes. Set it to
    /// pick a row from the app. Using it makes the rows clickable, as
    /// [`row_clicked`] does.
    ///
    /// ```no_run
    /// # use dappr::prelude::*;
    /// # let dapp = Dapp::new();
    /// # let crates = DTable::new();
    /// let board = dapp.table(&crates);
    /// let data = board.data();
    /// let chosen = board.selected().map(move |picked| match picked {
    ///     Some(index) => data.get().row(*index).and_then(|row| row.text("crate").map(String::from)),
    ///     None => None,
    /// });
    /// ```
    ///
    /// [`row_clicked`]: Table::row_clicked
    pub fn selected(&self) -> Signal<Option<usize>> {
        self.make_clickable();
        self.selected.clone()
    }

    fn make_clickable(&self) {
        let newly = !std::mem::replace(&mut self.view.state.borrow_mut().clickable, true);
        if newly {
            self.redraw();
        }
    }

    fn redraw(&self) {
        let picked = self.selected.get();
        self.data.with(|data| self.view.draw(data, picked));
    }

    /// Header clicks sort; row clicks and keys pick a row.
    fn listen(&self) {
        let (data, view, selected) = (self.data.clone(), self.view.clone(), self.selected.clone());
        dom::bind(
            &self.el,
            dom::on(&self.view.scroller, "click", move |event| {
                let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                    return;
                };
                if let Ok(Some(button)) = target.closest("button.dappr-sort") {
                    let column = button.get_attribute("data-column").unwrap_or_default();
                    data.with(|data| view.sort_on(data, &column, selected.get()));
                    return;
                }
                if target.closest("a").ok().flatten().is_some() {
                    return; // A link in a cell: follow it.
                }
                if let Some(index) = clicked_row(&view, &target) {
                    pick(&data, &view, &selected, index);
                }
            }),
        );

        let (data, view, selected) = (self.data.clone(), self.view.clone(), self.selected.clone());
        dom::bind(
            &self.el,
            dom::on(&self.view.scroller, "keydown", move |event| {
                let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                    return;
                };
                // Alt+Home is the browser's home page: leave such keys alone.
                if key.alt_key() || key.ctrl_key() || key.meta_key() {
                    return;
                }
                let Some(row) = event
                    .target()
                    .and_then(|t| t.dyn_into::<HtmlElement>().ok())
                    .filter(|el| el.tag_name() == "TR")
                else {
                    return;
                };
                let rows = body_rows(&view.scroller);
                let Some(at) = rows.iter().position(|other| *other == row) else {
                    return;
                };
                let to = match key.key().as_str() {
                    "ArrowDown" => (at + 1).min(rows.len() - 1),
                    "ArrowUp" => at.saturating_sub(1),
                    "Home" => 0,
                    "End" => rows.len() - 1,
                    "Enter" | " " => {
                        event.prevent_default();
                        if let Some(index) = clicked_row(&view, &row) {
                            pick(&data, &view, &selected, index);
                        }
                        return;
                    }
                    _ => return,
                };
                event.prevent_default();
                for (position, other) in rows.iter().enumerate() {
                    other.set_tab_index(if position == to { 0 } else { -1 });
                }
                let _ = rows[to].focus();
            }),
        );
    }
}

crate::framework::traits::debug_as_component!(Table);

impl Component for Table {
    fn element(&self) -> &HtmlElement {
        &self.el
    }
}

/// Picks the row at `index` in the data: marks it, then tells the app.
fn pick(data: &Signal<DTable>, view: &View, selected: &Signal<Option<usize>>, index: usize) {
    selected.set(Some(index));
    // The callbacks may change the table, so none of it stays borrowed.
    let callbacks = view.state.borrow().row_clicked.clone();
    if callbacks.is_empty() {
        return;
    }
    let data = data.get();
    if let Some(row) = data.row(index) {
        for callback in callbacks {
            callback(&row);
        }
    }
}

/// The index in the data of the row that `target` is in, when rows can be
/// clicked.
fn clicked_row(view: &View, target: &Element) -> Option<usize> {
    if !view.state.borrow().clickable {
        return None;
    }
    let row = target.closest("tbody tr").ok().flatten()?;
    row.get_attribute("data-row")?.parse().ok()
}

fn body_rows(scroller: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(rows) = scroller.query_selector_all("tbody tr") else {
        return Vec::new();
    };
    (0..rows.length())
        .filter_map(|i| rows.item(i)?.dyn_into::<HtmlElement>().ok())
        .collect()
}

/// Marks the row picked, and makes it the one Tab goes to (else the first).
fn mark_selected(scroller: &HtmlElement, picked: Option<usize>) {
    let rows = body_rows(scroller);
    let Some(first) = rows.first() else {
        return;
    };
    if first.get_attribute("tabindex").is_none() {
        return; // Rows can't be clicked.
    }
    let picked = picked.map(|index| index.to_string());
    let mut focusable = None;
    for (position, row) in rows.iter().enumerate() {
        let is_picked = picked.is_some() && row.get_attribute("data-row") == picked;
        if is_picked {
            let _ = row.set_attribute("aria-current", "true");
            focusable = Some(position);
        } else {
            let _ = row.remove_attribute("aria-current");
        }
    }
    let focusable = focusable.unwrap_or(0);
    for (position, row) in rows.iter().enumerate() {
        row.set_tab_index(if position == focusable { 0 } else { -1 });
    }
}

impl View {
    /// A click on the header of `column` (its position, as text): numbers
    /// go largest first and text A to Z, then the other way, then back to
    /// the data's own order. Keeps the focus on that header.
    fn sort_on(&self, data: &DTable, column: &str, picked: Option<usize>) {
        let Some(title) = column
            .parse::<usize>()
            .ok()
            .and_then(|index| data.columns().get(index))
            .map(|c| (c.name().to_string(), c.is_numeric()))
        else {
            return;
        };
        let (title, numeric) = title;
        {
            let mut state = self.state.borrow_mut();
            let first = numeric; // Numbers start largest first.
            state.sort = match &state.sort {
                Some((sorted, descending)) if *sorted == title && *descending == first => {
                    Some((title, !first))
                }
                Some((sorted, _)) if *sorted == title => None,
                _ => Some((title, first)),
            };
            state.page = 0;
        }
        self.draw(data, picked);
        if let Ok(Some(button)) = self
            .scroller
            .query_selector(&format!("button.dappr-sort[data-column=\"{column}\"]"))
        {
            if let Ok(button) = button.dyn_into::<HtmlElement>() {
                // Where it was clicked: no need to scroll to it.
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = button.focus_with_options(&options);
            }
        }
    }

    /// Shows the page that has the row at `index` in the data, if the table
    /// has pages and that row is on another one. Returns whether it did.
    fn turn_to(&self, data: &DTable, index: usize) -> bool {
        {
            let mut state = self.state.borrow_mut();
            let Some(size) = state.page_size else {
                return false;
            };
            let order = rows_in_order(data, &mut state);
            let page = match order[..rows_allowed(&state, order.len())]
                .iter()
                .position(|&row| row == index)
            {
                Some(position) => position / size,
                None => return false, // Not among the rows searched for.
            };
            if page == state.page {
                return false;
            }
            state.page = page;
        }
        self.draw(data, Some(index));
        true
    }

    /// Replaces the table with one for `data`, searched, sorted and cut to
    /// the rows to show.
    fn draw(&self, data: &DTable, picked: Option<usize>) {
        let mut state = self.state.borrow_mut();
        let order = rows_in_order(data, &mut state);
        let rows = rows_shown(&mut state, order.len());
        #[cfg(debug_assertions)]
        for message in unknown_columns(data, &mut state.unchecked) {
            web_sys::console::warn_2(&message.into(), &self.scroller);
        }

        // Built apart, then swapped in, so the box is never empty: it keeps
        // its sideways scroll, and the page its height.
        let table = dom::create_element("table");
        table.set_class_name(if state.clickable {
            "striped dappr-clickable"
        } else {
            "striped"
        });
        table.set_inner_html(&table_html(data, &state, &order[rows.clone()], picked));

        match self.scroller.first_element_child() {
            Some(old) => {
                let _ = old.replace_with_with_node_1(&table);
            }
            None => {
                let _ = self.scroller.append_child(&table);
            }
        }

        let allowed = rows_allowed(&state, order.len());
        let note = if rows.len() < allowed {
            page_text(&state.query, &rows, allowed, order.len())
        } else {
            note_text(&state.query, data.n_rows(), order.len(), rows.len())
        };
        self.note.set_text_content(Some(&note));

        if let Some(pager) = self.pager.get() {
            let _ = pager
                .buttons
                .toggle_attribute_with_force("hidden", rows.len() == allowed);
            // Not `disabled`, which would drop the focus from the button just
            // pressed on reaching the last page.
            for (button, at_end) in [
                (&pager.previous, rows.start == 0),
                (&pager.next, rows.end == allowed),
            ] {
                if at_end {
                    let _ = button.set_attribute("aria-disabled", "true");
                } else {
                    let _ = button.remove_attribute("aria-disabled");
                }
            }
        }
    }
}

/// Debug builds: a message for each column in `unchecked` that `data` does
/// not have. Names are quoted text, so the compiler cannot catch a typo, and
/// a format for a column that is not there would do nothing, silently.
///
/// Waits for data with rows: a table still loading has no columns yet, and
/// one worked out from it may have only some. Each name is then checked
/// once, so a column that goes away later (one per item picked, say) is not
/// reported.
#[cfg(debug_assertions)]
fn unknown_columns(data: &DTable, unchecked: &mut Vec<(&'static str, String)>) -> Vec<String> {
    /// A wide table's columns are not all worth listing.
    const LISTED: usize = 20;
    if unchecked.is_empty() || data.n_rows() == 0 {
        return Vec::new();
    }
    let mut unknown = std::mem::take(unchecked);
    unknown.retain(|(_, column)| data.column(column).is_none());
    if unknown.is_empty() {
        return Vec::new();
    }

    let names: Vec<String> = data
        .columns()
        .iter()
        .take(LISTED)
        .map(|column| format!("{:?}", column.name()))
        .collect();
    let mut names = names.join(", ");
    if data.n_cols() > LISTED {
        let _ = write!(names, " and {} more", data.n_cols() - LISTED);
    }
    let table = match data.title() {
        "" => "the table".to_string(),
        title => format!("the table {title:?}"),
    };
    unknown
        .iter()
        .map(|(method, column)| {
            format!(
                "dappr: .{method}({column:?}, ..) does nothing: {table} has no column \
                 {column:?}. Its columns are {names}."
            )
        })
        .collect()
}

/// The inside of the `<table>`: caption, header and the rows `rows` (indices
/// into the data), as HTML. Every text and attribute is escaped, so cell
/// text is never read as HTML. One string set in one call is several times
/// quicker to draw than the same elements made one by one.
fn table_html(data: &DTable, state: &State, rows: &[usize], picked: Option<usize>) -> String {
    let mut html = String::with_capacity(64 * rows.len() * data.n_cols().max(1));
    if !data.title().is_empty() {
        html.push_str("<caption>");
        html.push_str(&escape(data.title()));
        html.push_str("</caption>");
    }

    html.push_str("<thead><tr>");
    for (index, column) in data.columns().iter().enumerate() {
        html.push_str("<th scope=\"col\"");
        // Numbers are right-aligned so their digits line up.
        if column.is_numeric() {
            html.push_str(" class=\"dappr-number\"");
        }
        if let Some((sorted, descending)) = &state.sort {
            if sorted == column.name() {
                let order = if *descending {
                    "descending"
                } else {
                    "ascending"
                };
                let _ = write!(html, " aria-sort=\"{order}\"");
            }
        }
        let _ = write!(
            html,
            "><button type=\"button\" class=\"dappr-sort\" data-column=\"{index}\">{}</button></th>",
            escape(
                state
                    .labels
                    .get(column.name())
                    .map_or(column.name(), String::as_str)
            )
        );
    }
    html.push_str("</tr></thead><tbody>");

    let formats: Vec<Option<&Format>> = data
        .columns()
        .iter()
        .map(|column| state.formats.of(column.name()))
        .collect();
    let links: Vec<Option<&Href>> = data
        .columns()
        .iter()
        .map(|column| state.links.get(column.name()))
        .collect();
    // The row Tab goes to: the one picked if it is shown, else the first.
    let focusable = picked
        .filter(|picked| rows.contains(picked))
        .or(rows.first().copied());
    for &index in rows {
        let Some(row) = data.row(index) else { continue };
        html.push_str("<tr");
        if state.clickable {
            let tab_index = if Some(index) == focusable { 0 } else { -1 };
            let _ = write!(html, " data-row=\"{index}\" tabindex=\"{tab_index}\"");
            if Some(index) == picked {
                html.push_str(" aria-current=\"true\"");
            }
        }
        html.push('>');
        for (column, cell) in row.cells().into_iter().enumerate() {
            html.push_str(if matches!(cell, Cell::Number(_)) {
                "<td class=\"dappr-number\">"
            } else {
                "<td>"
            });
            let text = escape(&shown_text(cell, formats[column]));
            let href = links[column]
                .and_then(|href| href(&row))
                .filter(|h| safe_href(h));
            match href {
                Some(href) => {
                    let _ = write!(html, "<a href=\"{}\">{text}</a>", escape(href.trim()));
                }
                None => html.push_str(&text),
            }
            html.push_str("</td>");
        }
        html.push_str("</tr>");
    }
    html.push_str("</tbody>");
    html
}

/// The rows to show, as indices into the data: those that match the search,
/// in the order sorted by.
fn rows_in_order(data: &DTable, state: &mut State) -> Vec<usize> {
    let words: Vec<String> = state
        .query
        .split_whitespace()
        .map(str::to_lowercase)
        .collect();
    let mut order: Vec<usize> = if words.is_empty() || !state.searchable {
        (0..data.n_rows()).collect()
    } else {
        let formats: Vec<Option<&Format>> = data
            .columns()
            .iter()
            .map(|column| state.formats.of(column.name()))
            .collect();
        let haystack = state.haystack.get_or_insert_with(|| {
            // Each row's cells as shown, in lower case, apart so that no
            // word matches across two cells.
            (0..data.n_rows())
                .map(|index| {
                    let mut text = String::new();
                    for (column, format) in data.columns().iter().zip(&formats) {
                        if !text.is_empty() {
                            text.push('\u{1f}');
                        }
                        let shown = shown_text(&column.cells()[index], *format);
                        if shown.is_ascii() {
                            text.push_str(&shown.to_ascii_lowercase());
                        } else {
                            text.push_str(&shown.to_lowercase());
                        }
                    }
                    text
                })
                .collect()
        });
        (0..data.n_rows())
            .filter(|&index| {
                words
                    .iter()
                    .all(|word| haystack[index].contains(word.as_str()))
            })
            .collect()
    };

    if let Some(cells) = state
        .sort
        .as_ref()
        .and_then(|(column, descending)| Some((data.column(column)?.cells(), *descending)))
    {
        let (cells, descending) = cells;
        // Stable, so rows that tie keep the data's order; missing values
        // last whichever way.
        order.sort_by(|&a, &b| match (cells[a].is_null(), cells[b].is_null()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            (false, false) if descending => cells[b].compare(&cells[a]),
            (false, false) => cells[a].compare(&cells[b]),
        });
    }
    order
}

/// How many of the `matching` rows can be shown, over every page.
fn rows_allowed(state: &State, matching: usize) -> usize {
    match (state.max_rows, state.page_size) {
        (Some(max_rows), _) => matching.min(max_rows),
        (None, Some(_)) => matching,
        (None, None) => matching.min(DEFAULT_MAX_ROWS),
    }
}

/// Which of the `matching` rows to show, as positions in their order: those
/// of the page the table is on, or every one allowed if it has no pages. A
/// page past the last one becomes the last.
fn rows_shown(state: &mut State, matching: usize) -> Range<usize> {
    let allowed = rows_allowed(state, matching);
    let Some(size) = state.page_size else {
        return 0..allowed;
    };
    let last = allowed.saturating_sub(1) / size;
    state.page = state.page.min(last);
    let start = state.page * size;
    start..(start + size).min(allowed)
}

/// The note under a table that shows one page of several: "Rows 26–50 of
/// 1,000". `allowed` is the rows on every page, out of `matching`.
fn page_text(query: &str, rows: &Range<usize>, allowed: usize, matching: usize) -> String {
    let count = |n: usize| format_value(n as f64);
    let first = if allowed < matching { "the first " } else { "" };
    let found = if query.trim().is_empty() {
        ""
    } else {
        " that match"
    };
    format!(
        "Rows {}\u{2013}{} of {first}{}{found}",
        count(rows.start + 1),
        count(rows.end),
        count(allowed)
    )
}

/// What the note under a table that shows its rows at once says, or nothing.
fn note_text(query: &str, total: usize, matching: usize, shown: usize) -> String {
    let count = |n: usize| format_value(n as f64);
    let (matching, total, shown) = (count(matching), count(total), count(shown));
    if !query.trim().is_empty() {
        if matching == "0" {
            format!("No rows match \u{201c}{}\u{201d}", query.trim())
        } else if shown != matching {
            format!("{matching} of {total} rows match, showing the first {shown}")
        } else {
            format!("{matching} of {total} rows match")
        }
    } else if shown != total {
        format!("Showing the first {shown} of {total} rows")
    } else {
        String::new()
    }
}

/// Whether an address from the data is safe to link to: `http:`, `https:`,
/// `mailto:`, or one on the same site. Anything else, such as
/// `javascript:`, could run code on the page.
fn safe_href(href: &str) -> bool {
    let href = href.trim();
    if href.is_empty() {
        return false;
    }
    match href.find([':', '/', '?', '#']) {
        Some(at) if href[at..].starts_with(':') => matches!(
            href[..at].to_ascii_lowercase().as_str(),
            "http" | "https" | "mailto"
        ),
        _ => true,
    }
}

fn child(parent: &HtmlElement, tag: &str) -> HtmlElement {
    let el = dom::create_element(tag);
    parent.append_child(&el).expect("Failed to build the table");
    el
}

/// A cell's text in a table: in the column's format if it has one and the
/// cell is a number. Numbers lose the binary floating-point noise that
/// arithmetic leaves behind: `12.0 * 34.9` is shown as `418.8`, not
/// `418.79999999999995`. The data itself is untouched.
fn shown_text(cell: &Cell, format: Option<&Format>) -> String {
    match (cell, format) {
        (Cell::Number(number), Some(format)) => format.apply(*number),
        // Whole numbers, the most common, go the quick way (not -0, which is
        // shown as it is).
        (Cell::Number(number), None)
            if number.fract() == 0.0 && number.abs() < 1e15 && *number != 0.0 =>
        {
            (*number as i64).to_string()
        }
        (Cell::Number(number), None) if number.is_finite() && number.abs() < 1e15 => {
            const SCALE: f64 = 1e10;
            ((number * SCALE).round() / SCALE).to_string()
        }
        (other, _) => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_write_numbers() {
        assert_eq!(Format::Compact.apply(312_000_000.0), "312M");
        assert_eq!(Format::Compact.apply(48.0), "48");
        assert_eq!(Format::Decimals(2).apply(1234.5), "1,234.50");
        assert_eq!(Format::Decimals(0).apply(1234.5), "1,235");
        assert_eq!(Format::Decimals(1).apply(-0.04), "0.0");
        assert_eq!(Format::Decimals(1).apply(-1234.56), "-1,234.6");
        assert_eq!(Format::Percent(1).apply(0.125), "12.5%");
        assert_eq!(Format::Percent(0).apply(1.0), "100%");
        assert_eq!(Format::with(|n| format!("€{n:.2}")).apply(9.5), "€9.50");
        assert_eq!(Format::Decimals(2).apply(f64::NAN), "NaN");
        assert_eq!(format!("{:?}", Format::Percent(1)), "Percent(1)");
    }

    #[test]
    fn only_safe_addresses_become_links() {
        for good in [
            "https://crates.io/crates/serde",
            "http://example.com",
            "  HTTPS://example.com ",
            "mailto:someone@example.com",
            "/crates/serde",
            "crates/serde?tab=versions",
            "#top",
            "//example.com/x",
            "?crate=serde",
        ] {
            assert!(safe_href(good), "{good}");
        }
        for bad in [
            "javascript:alert(1)",
            " JavaScript:alert(1)",
            "java\tscript:alert(1)",
            "\u{1}javascript:alert(1)",
            "data:text/html,<script>alert(1)</script>",
            "vbscript:msgbox",
            "file:///etc/passwd",
            "",
            "   ",
        ] {
            assert!(!safe_href(bad), "{bad:?}");
        }
    }

    #[test]
    fn the_note_says_what_is_shown() {
        assert_eq!(note_text("", 12, 12, 12), "");
        assert_eq!(note_text("", 25, 25, 10), "Showing the first 10 of 25 rows");
        assert_eq!(
            note_text("", 180_000, 180_000, 1000),
            "Showing the first 1,000 of 180,000 rows"
        );
        assert_eq!(note_text("tok", 12, 2, 2), "2 of 12 rows match");
        assert_eq!(
            note_text("serde", 180_000, 1_500, 1000),
            "1,500 of 180,000 rows match, showing the first 1,000"
        );
        assert_eq!(
            note_text(" zzz ", 12, 0, 0),
            "No rows match \u{201c}zzz\u{201d}"
        );
    }

    fn state() -> State {
        State {
            max_rows: None,
            page_size: None,
            page: 0,
            sort: None,
            searchable: false,
            query: String::new(),
            labels: HashMap::new(),
            formats: Formats::default(),
            links: HashMap::new(),
            clickable: false,
            row_clicked: Vec::new(),
            haystack: None,
            #[cfg(debug_assertions)]
            unchecked: Vec::new(),
        }
    }

    fn crates() -> DTable {
        let mut table = DTable::with_columns(&["crate", "downloads"]);
        table.push_row(("tokio", 180_000_000));
        table.push_row(("anchor", None::<f64>));
        table.push_row(("serde", 250_000_000));
        table.push_row(("tokio-util", 95_000_000));
        table
    }

    #[test]
    fn the_html_escapes_every_text_and_marks_the_row_picked() {
        let mut data = DTable::with_columns(&["<b>name</b>", "n"]);
        data.push_row(("<script>alert(1)</script>", 3));
        data.push_row(("Tom & \"Jerry\"", 4));
        let data = data.titled("A <i>title</i>");
        let mut state = state();
        state.clickable = true;
        let href: Href = Rc::new(|row: &Row| Some(format!("/a?q={}\"><x", row.number("n")?)));
        state.links.insert("n".to_string(), href);
        let html = table_html(&data, &state, &[1, 0], Some(0));
        assert!(html.starts_with("<caption>A &lt;i&gt;title&lt;/i&gt;</caption>"));
        assert!(html.contains(">&lt;b&gt;name&lt;/b&gt;</button>"));
        assert!(html.contains("<td>&lt;script&gt;alert(1)&lt;/script&gt;</td>"));
        assert!(html.contains("<td>Tom &amp; &quot;Jerry&quot;</td>"));
        assert!(html.contains("<a href=\"/a?q=3&quot;&gt;&lt;x\">3</a>"));
        assert!(!html.contains("<script") && !html.contains("<i>") && !html.contains("<x"));
        // Rows in the order given; the one picked is current and takes Tab.
        assert!(html.contains("<tr data-row=\"1\" tabindex=\"-1\">"));
        assert!(html.contains("<tr data-row=\"0\" tabindex=\"0\" aria-current=\"true\">"));
        assert!(html.find("data-row=\"1\"") < html.find("data-row=\"0\""));
        assert!(html.contains("<th scope=\"col\" class=\"dappr-number\">"));
        // Not picked, or picked but not shown: the first row takes Tab.
        let html = table_html(&data, &state, &[1, 0], Some(7));
        assert!(html.contains("<tr data-row=\"1\" tabindex=\"0\">"));
        assert!(!html.contains("aria-current"));
    }

    /// A label changes the header and nothing else; one format covers every
    /// number column, and a column's own wins.
    #[test]
    fn labels_and_one_format_for_every_number_column() {
        let mut data = DTable::with_columns(&["week", "year", "serde", "tokio"]);
        data.push_row(("W1", 2026, 41_640_751, None::<f64>));
        let mut state = state();
        state.labels.insert("serde".into(), "Serde <3".into());
        state.formats.others = Some(Format::Compact);
        let plain = Format::with(|year| year.to_string());
        state.formats.by_column.insert("year".into(), plain);
        state.sort = Some(("serde".into(), true));
        let html = table_html(&data, &state, &[0], None);
        assert!(html.contains("aria-sort=\"descending\"><button"), "{html}");
        assert!(html.contains("data-column=\"2\">Serde &lt;3</button>"));
        assert!(html.contains("data-column=\"3\">tokio</button>"));
        assert!(html.contains(
            "<td>W1</td><td class=\"dappr-number\">2026</td>\
             <td class=\"dappr-number\">41.6M</td><td></td>"
        ));

        // The search looks at the text as shown.
        state.searchable = true;
        state.query = "41.6m".into();
        assert_eq!(rows_in_order(&data, &mut state), [0]);
        state.query = "serde".into();
        assert!(rows_in_order(&data, &mut state).is_empty());
    }

    #[test]
    fn whole_numbers_are_shown_as_before() {
        for (number, shown) in [
            (300.0, "300"),
            (-42.0, "-42"),
            (0.0, "0"),
            (-0.0, "-0"),
            (2.5, "2.5"),
        ] {
            assert_eq!(shown_text(&Cell::Number(number), None), shown);
        }
        assert_eq!(shown_text(&Cell::Number(1e16), None), (1e16f64).to_string());
    }

    #[test]
    fn sorting_keeps_missing_values_last() {
        let data = crates();
        let mut state = state();
        assert_eq!(rows_in_order(&data, &mut state), vec![0, 1, 2, 3]);
        state.sort = Some(("downloads".into(), true));
        assert_eq!(rows_in_order(&data, &mut state), vec![2, 0, 3, 1]);
        state.sort = Some(("downloads".into(), false));
        assert_eq!(rows_in_order(&data, &mut state), vec![3, 0, 2, 1]);
        state.sort = Some(("crate".into(), false));
        assert_eq!(rows_in_order(&data, &mut state), vec![1, 2, 0, 3]);
        // A column that is not there leaves the order alone.
        state.sort = Some(("stars".into(), false));
        assert_eq!(rows_in_order(&data, &mut state), vec![0, 1, 2, 3]);
    }

    #[test]
    fn search_finds_every_word_in_the_text_as_shown() {
        let data = crates();
        let mut state = state();
        // Without a search box, a query does nothing.
        state.query = "tokio".into();
        assert_eq!(rows_in_order(&data, &mut state), vec![0, 1, 2, 3]);

        state.searchable = true;
        assert_eq!(rows_in_order(&data, &mut state), vec![0, 3]);
        state.query = "TOKIO util".into();
        assert_eq!(rows_in_order(&data, &mut state), vec![3]);
        // Formats are searched as written: 250M.
        state
            .formats
            .by_column
            .insert("downloads".into(), Format::Compact);
        state.haystack = None;
        state.query = "250m".into();
        assert_eq!(rows_in_order(&data, &mut state), vec![2]);
        // Searching and sorting together.
        state.query = "tokio".into();
        state.sort = Some(("downloads".into(), false));
        assert_eq!(rows_in_order(&data, &mut state), vec![3, 0]);
    }
    #[cfg(debug_assertions)]
    #[test]
    fn a_column_that_is_not_there_is_reported_once_there_is_data() {
        let named = || {
            vec![
                ("format", "download".to_string()),
                ("format", "downloads".to_string()),
                ("sort_by", "Crate".to_string()),
            ]
        };
        // Still loading, or worked out from data that is: keep waiting.
        let mut unchecked = named();
        assert!(unknown_columns(&DTable::new(), &mut unchecked).is_empty());
        let headers_only = DTable::with_columns(&["crate"]);
        assert!(unknown_columns(&headers_only, &mut unchecked).is_empty());
        assert_eq!(unchecked, named());

        assert_eq!(
            unknown_columns(&crates(), &mut unchecked),
            [
                "dappr: .format(\"download\", ..) does nothing: the table has no column \
                 \"download\". Its columns are \"crate\", \"downloads\".",
                "dappr: .sort_by(\"Crate\", ..) does nothing: the table has no column \
                 \"Crate\". Its columns are \"crate\", \"downloads\".",
            ]
        );
        // Once each, and "downloads" was right, even if it goes away later.
        assert!(unknown_columns(&crates(), &mut unchecked).is_empty());
        assert!(unknown_columns(&crates().select(&["crate"]), &mut unchecked).is_empty());

        // The title says which table; a wide one is not listed whole.
        let names: Vec<String> = (0..23).map(|i| format!("c{i}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let mut wide = DTable::with_columns(&names).titled("Wide");
        wide.push_row(vec![Cell::Number(1.0); 23]);
        let messages = unknown_columns(&wide, &mut vec![("link", "x".to_string())]);
        assert!(messages[0].contains("the table \"Wide\" has no column \"x\""));
        assert!(
            messages[0].ends_with("\"c19\" and 3 more."),
            "{}",
            messages[0]
        );
    }

    #[test]
    fn pages_cover_every_row_unless_the_app_says_fewer() {
        let mut state = state();
        // No pages: the first rows, as many as allowed.
        assert_eq!(rows_shown(&mut state, 12), 0..12);
        assert_eq!(rows_shown(&mut state, 5000), 0..DEFAULT_MAX_ROWS);

        state.page_size = Some(25);
        assert_eq!(rows_shown(&mut state, 5000), 0..25);
        state.page = 199;
        assert_eq!(rows_shown(&mut state, 5000), 4975..5000);
        // The last page can be short; past it is still the last.
        state.page = 9;
        assert_eq!(rows_shown(&mut state, 60), 50..60);
        assert_eq!(state.page, 2);
        // A last page that is full, one page, and no rows at all.
        assert_eq!(rows_shown(&mut state, 50), 25..50);
        assert_eq!(rows_shown(&mut state, 25), 0..25);
        assert_eq!(rows_shown(&mut state, 0), 0..0);

        // A top 60, in pages.
        state.max_rows = Some(60);
        state.page = 9;
        assert_eq!(rows_shown(&mut state, 5000), 50..60);
    }

    #[test]
    fn the_note_says_which_page_is_shown() {
        assert_eq!(
            page_text("", &(0..25), 1000, 1000),
            "Rows 1\u{2013}25 of 1,000"
        );
        assert_eq!(
            page_text("", &(1000..1025), 1100, 1100),
            "Rows 1,001\u{2013}1,025 of 1,100"
        );
        assert_eq!(
            page_text(" tok ", &(25..50), 120, 120),
            "Rows 26\u{2013}50 of 120 that match"
        );
        assert_eq!(
            page_text("", &(0..25), 100, 1000),
            "Rows 1\u{2013}25 of the first 100"
        );
        assert_eq!(
            page_text("tok", &(0..25), 100, 120),
            "Rows 1\u{2013}25 of the first 100 that match"
        );
    }
}

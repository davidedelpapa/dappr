#![allow(dead_code)]
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{
    Element, Event, HtmlElement, HtmlInputElement, HtmlSelectElement, KeyboardEvent,
    KeyboardEventInit,
};

wasm_bindgen_test_configure!(run_in_browser);

fn people() -> DTable {
    let mut table = DTable::with_columns(&["name", "age", "member"]);
    table.push_row(("Ada", 36, true));
    table.push_row(("Alan", 41, false));
    table.push_row(("Grace", None::<f64>, true));
    table
}

fn texts(root: &Element, selector: &str) -> Vec<String> {
    let nodes = root.query_selector_all(selector).unwrap();
    (0..nodes.length())
        .map(|i| nodes.item(i).unwrap().text_content().unwrap())
        .collect()
}

#[wasm_bindgen_test]
fn test_table_renders_headers_and_rows() {
    let dapp = Dapp::new();
    let table = dapp.table(people());
    let el = table.element();

    assert_eq!(texts(el, "thead th"), vec!["name", "age", "member"]);
    assert_eq!(texts(el, "tbody tr").len(), 3);
    assert_eq!(
        texts(el, "tbody tr:first-child td"),
        vec!["Ada", "36", "true"]
    );
    // A missing value is an empty cell.
    assert_eq!(
        texts(el, "tbody tr:last-child td"),
        vec!["Grace", "", "true"]
    );
    assert!(el.query_selector("caption").unwrap().is_none());
    assert_eq!(texts(el, ".dappr-table-note"), vec![""]);
    // No search box unless asked for, and rows are not for clicking.
    assert!(el.query_selector("input").unwrap().is_none());
    assert!(el.query_selector("tbody tr[tabindex]").unwrap().is_none());
}

#[wasm_bindgen_test]
fn test_numbers_are_marked_for_right_alignment() {
    let dapp = Dapp::new();
    let table = dapp.table(people());
    let el = table.element();

    // The numeric column's header, and its number cells (not the empty one).
    assert_eq!(texts(el, "th.dappr-number"), vec!["age"]);
    assert_eq!(texts(el, "td.dappr-number"), vec!["36", "41"]);
    let cell = el.query_selector("td.dappr-number").unwrap().unwrap();
    let align = web_sys::window()
        .unwrap()
        .get_computed_style(&cell)
        .unwrap()
        .unwrap()
        .get_property_value("text-align")
        .unwrap();
    assert_eq!(align, "right");
}

/// Cell text is data, never markup.
#[wasm_bindgen_test]
fn test_cell_text_is_escaped() {
    let dapp = Dapp::new();
    let mut data = DTable::with_columns(&["<i>header</i>"]);
    data.push_row(["<img src=x onerror=alert(1)><b>bold</b>"]);
    let table = dapp.table(data);
    let el = table.element();

    assert!(el.query_selector("img, b, i").unwrap().is_none());
    assert_eq!(
        texts(el, "td"),
        vec!["<img src=x onerror=alert(1)><b>bold</b>"]
    );
    assert_eq!(texts(el, "th"), vec!["<i>header</i>"]);
}

#[wasm_bindgen_test]
fn test_title_becomes_the_caption() {
    let dapp = Dapp::new();
    let table = dapp.table(people().titled("People"));
    assert_eq!(texts(table.element(), "caption"), vec!["People"]);
}

#[wasm_bindgen_test]
fn test_floating_point_noise_is_not_shown() {
    let dapp = Dapp::new();
    let mut data = DTable::with_columns(&["value"]);
    data.push_row([12.0 * 34.9]); // 418.79999999999995
    data.push_row([0.1 + 0.2]);
    data.push_row([1.0 / 3.0]);
    let table = dapp.table(&data);
    assert_eq!(
        texts(table.element(), "td"),
        vec!["418.8", "0.3", "0.3333333333"]
    );
    // The data keeps its exact value.
    assert_eq!(data.get(0, "value"), Some(&Cell::Number(12.0 * 34.9)));
}

#[wasm_bindgen_test]
fn test_max_rows_caps_the_view_and_says_so() {
    let dapp = Dapp::new();
    let mut data = DTable::with_columns(&["n"]);
    for n in 0..25 {
        data.push_row([n]);
    }
    let table = dapp.table(&data).max_rows(10);
    let el = table.element();
    assert_eq!(texts(el, "tbody tr").len(), 10);
    assert_eq!(
        texts(el, ".dappr-table-note"),
        vec!["Showing the first 10 of 25 rows"]
    );

    // The cap still applies when the data changes.
    table.set(data.head(12));
    assert_eq!(texts(el, "tbody tr").len(), 10);
    assert_eq!(
        texts(el, ".dappr-table-note"),
        vec!["Showing the first 10 of 12 rows"]
    );
    table.set(data.head(3));
    assert_eq!(texts(el, "tbody tr").len(), 3);
    assert_eq!(texts(el, ".dappr-table-note"), vec![""]);
}

/// A table given a Signal redraws when inputs change the data.
#[wasm_bindgen_test]
fn test_reactive_table_follows_inputs() {
    let dapp = Dapp::new();
    let data = people();
    let members_only = dapp.checkbox("Members only", false);
    let sort_desc = dapp.switch("Oldest first", false);

    let (members, desc) = (members_only.value(), sort_desc.value());
    let shown = computed!(members, desc => {
        data.filter(|row| !members || row.bool("member") == Some(true))
            .sort_by("age", desc)
    });
    let table = dapp.table(&shown);
    let names = || texts(table.element(), "tbody td:first-child");

    assert_eq!(names(), vec!["Grace", "Ada", "Alan"]);
    sort_desc.set(true);
    assert_eq!(names(), vec!["Alan", "Ada", "Grace"]);
    members_only.set(true);
    assert_eq!(names(), vec!["Ada", "Grace"]);
    assert_eq!(shown.get().n_rows(), 2);
}

/// CSV and JSON loading work in the browser too, and feed a table.
#[cfg(all(feature = "csv", feature = "json"))]
#[wasm_bindgen_test]
fn test_loaded_data_can_be_shown_in_a_container() {
    let dapp = Dapp::new();
    let card = dapp.card();
    let from_csv = DTable::from_csv("city,pop\nRome,2.75\nMilan,1.37").unwrap();
    let from_json = DTable::from_json(r#"[{"city": "Paris", "pop": 2.1}]"#).unwrap();
    let csv_table = card.table(from_csv);
    let json_table = card.table(from_json);

    assert_eq!(
        csv_table.element().parent_element().unwrap().tag_name(),
        "ARTICLE"
    );
    assert_eq!(
        texts(csv_table.element(), "td"),
        vec!["Rome", "2.75", "Milan", "1.37"]
    );
    assert_eq!(texts(json_table.element(), "td"), vec!["Paris", "2.1"]);
}

fn one(root: &Element, selector: &str) -> HtmlElement {
    root.query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("nothing matches {selector}"))
        .dyn_into()
        .unwrap()
}

fn press(target: &HtmlElement, key: &str) {
    let init = KeyboardEventInit::new();
    init.set_key(key);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    target.dispatch_event(&event).unwrap();
}

fn type_in(input: &HtmlInputElement, text: &str) {
    input.set_value(text);
    input
        .dispatch_event(&web_sys::Event::new("input").unwrap())
        .unwrap();
}

fn crates() -> DTable {
    let mut table = DTable::with_columns(&["crate", "downloads", "share"]);
    table.push_row(("tokio", 180_000_000, 0.31));
    table.push_row(("anchor", None::<f64>, 0.002));
    table.push_row(("serde", 250_000_000, 0.43));
    table.push_row(("tokio-util", 95_000_000, 0.16));
    table
}

/// Every table sorts by a header's column: numbers largest first, text
/// A to Z, then the other way, then back to the data's own order.
#[wasm_bindgen_test]
fn test_clicking_a_header_sorts_by_its_column() {
    let dapp = Dapp::new();
    let table = dapp.table(crates());
    let el = table.element();
    let names = || texts(el, "tbody td:first-child");
    let sorted = || {
        let headers = el.query_selector_all("th[aria-sort]").unwrap();
        (0..headers.length())
            .map(|i| {
                let th: Element = headers.item(i).unwrap().dyn_into().unwrap();
                format!(
                    "{} {}",
                    th.text_content().unwrap(),
                    th.get_attribute("aria-sort").unwrap()
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        texts(el, "th button.dappr-sort"),
        vec!["crate", "downloads", "share"]
    );
    assert!(sorted().is_empty());

    one(el, "th:nth-child(2) button").click();
    // The missing value stays last.
    assert_eq!(names(), vec!["serde", "tokio", "tokio-util", "anchor"]);
    assert_eq!(sorted(), vec!["downloads descending"]);
    // The header keeps the focus, for the next press of Enter.
    let focused = dappr::framework::dom::document().active_element().unwrap();
    assert_eq!(focused.text_content().unwrap(), "downloads");

    one(el, "th:nth-child(2) button").click();
    assert_eq!(names(), vec!["tokio-util", "tokio", "serde", "anchor"]);
    assert_eq!(sorted(), vec!["downloads ascending"]);

    one(el, "th:nth-child(2) button").click();
    assert_eq!(names(), vec!["tokio", "anchor", "serde", "tokio-util"]);
    assert!(sorted().is_empty());

    // Text starts from A.
    one(el, "th:first-child button").click();
    assert_eq!(names(), vec!["anchor", "serde", "tokio", "tokio-util"]);
    assert_eq!(sorted(), vec!["crate ascending"]);
}

/// The sort holds when the data changes, and covers every row, not only
/// those shown: the first rows shown are the top ones.
#[wasm_bindgen_test]
fn test_sorting_covers_every_row_and_follows_the_data() {
    let dapp = Dapp::new();
    let source = Signal::new(crates());
    let table = dapp.table(&source).sort_by("downloads", true).max_rows(2);
    let el = table.element();
    assert_eq!(texts(el, "tbody td:first-child"), vec!["serde", "tokio"]);
    assert_eq!(texts(el, "th[aria-sort=descending]"), vec!["downloads"]);
    assert_eq!(
        texts(el, ".dappr-table-note"),
        vec!["Showing the first 2 of 4 rows"]
    );

    let mut more = crates();
    more.push_row(("rand", 300_000_000));
    source.set(more);
    assert_eq!(texts(el, "tbody td:first-child"), vec!["rand", "serde"]);
    // The data itself is in its own order.
    assert_eq!(source.get().row(0).unwrap().text("crate"), Some("tokio"));
}

#[wasm_bindgen_test]
fn test_search_keeps_the_rows_with_every_word() {
    let dapp = Dapp::new();
    let table = dapp
        .table(crates().titled("Crates"))
        .search()
        .format("downloads", Format::Compact);
    let el = table.element();
    let input: HtmlInputElement = el
        .query_selector("input[type=search]")
        .unwrap()
        .unwrap()
        .dyn_into()
        .unwrap();
    // It is named for screen readers, and comes before the table.
    assert_eq!(input.get_attribute("aria-label").unwrap(), "Search Crates");
    assert_eq!(
        &el.first_element_child().unwrap(),
        input.as_ref() as &Element
    );
    let names = || texts(el, "tbody td:first-child");

    type_in(&input, "TOKIO");
    assert_eq!(names(), vec!["tokio", "tokio-util"]);
    assert_eq!(texts(el, ".dappr-table-note"), vec!["2 of 4 rows match"]);

    type_in(&input, "tokio 95m");
    assert_eq!(names(), vec!["tokio-util"]);

    // The search holds while sorting.
    type_in(&input, "tokio");
    one(el, "th:nth-child(2) button").click();
    assert_eq!(names(), vec!["tokio", "tokio-util"]);

    type_in(&input, "zzz");
    assert!(names().is_empty());
    assert_eq!(
        texts(el, ".dappr-table-note"),
        vec!["No rows match \u{201c}zzz\u{201d}"]
    );
    // Typing in the box never redraws the box: it keeps the focus.
    assert_eq!(el.query_selector_all("input").unwrap().length(), 1);

    type_in(&input, "");
    assert_eq!(names().len(), 4);
    assert_eq!(texts(el, ".dappr-table-note"), vec![""]);
}

#[wasm_bindgen_test]
fn test_formats_write_a_columns_numbers() {
    let dapp = Dapp::new();
    let table = dapp
        .table(crates())
        .format("downloads", Format::Compact)
        .format("share", Format::Percent(1));
    let el = table.element();
    assert_eq!(
        texts(el, "tbody tr:first-child td"),
        vec!["tokio", "180M", "31.0%"]
    );
    // A missing value stays empty, and numbers stay right-aligned.
    assert_eq!(
        texts(el, "tbody tr:nth-child(2) td"),
        vec!["anchor", "", "0.2%"]
    );
    assert_eq!(texts(el, "td.dappr-number").len(), 7);
    // Sorting uses the numbers, not the text: 95M is less than 180M.
    one(el, "th:nth-child(2) button").click();
    assert_eq!(
        texts(el, "tbody td:nth-child(2)"),
        vec!["250M", "180M", "95M", ""]
    );
}

#[wasm_bindgen_test]
fn test_links_in_cells_and_only_safe_ones() {
    let dapp = Dapp::new();
    let mut data = DTable::with_columns(&["crate", "homepage"]);
    data.push_row(("serde", "https://serde.rs"));
    data.push_row(("evil", "javascript:alert(1)"));
    data.push_row(("plain", None::<&str>));
    let table = dapp
        .table(&data)
        .link("crate", |row| {
            Some(format!("https://crates.io/crates/{}", row.text("crate")?))
        })
        .link("homepage", |row| row.text("homepage").map(String::from));
    let el = table.element();
    let hrefs = {
        let links = el.query_selector_all("td a").unwrap();
        (0..links.length())
            .map(|i| {
                let a: Element = links.item(i).unwrap().dyn_into().unwrap();
                (a.text_content().unwrap(), a.get_attribute("href").unwrap())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        hrefs,
        vec![
            (
                "serde".to_string(),
                "https://crates.io/crates/serde".to_string()
            ),
            (
                "https://serde.rs".to_string(),
                "https://serde.rs".to_string()
            ),
            (
                "evil".to_string(),
                "https://crates.io/crates/evil".to_string()
            ),
            (
                "plain".to_string(),
                "https://crates.io/crates/plain".to_string()
            ),
        ]
    );
    // The unsafe address is shown, as text.
    assert_eq!(
        texts(el, "tbody tr:nth-child(2) td:last-child"),
        vec!["javascript:alert(1)"]
    );
}

#[wasm_bindgen_test]
fn test_rows_can_be_clicked_and_picked_from_the_keyboard() {
    let dapp = Dapp::new();
    let source = Signal::new(crates());
    let table = dapp.table(&source).sort_by("downloads", true);
    let clicked = Rc::new(RefCell::new(Vec::<String>::new()));
    table.row_clicked(clone!(clicked => move |row| {
        clicked.borrow_mut().push(row.text("crate").unwrap().to_string());
    }));
    let picked = table.selected();
    let el = table.element();
    let row = |n: usize| one(el, &format!("tbody tr:nth-child({n})"));

    // One row is a tab stop: the first, until one is picked.
    assert_eq!(
        el.query_selector_all("tbody tr[tabindex='0']")
            .unwrap()
            .length(),
        1
    );
    assert_eq!(row(1).tab_index(), 0);

    // Clicking a cell picks its row: the index is the row's in the data,
    // whatever the order shown.
    one(el, "tbody tr:nth-child(1) td:nth-child(2)").click();
    assert_eq!(*clicked.borrow(), vec!["serde"]);
    assert_eq!(picked.get(), Some(2));
    assert_eq!(
        texts(el, "tbody tr[aria-current=true] td:first-child"),
        vec!["serde"]
    );

    // The keyboard: down to the next row, Enter picks it.
    let first = row(1);
    first.focus().unwrap();
    press(&first, "ArrowDown");
    let active = dappr::framework::dom::document().active_element().unwrap();
    assert_eq!(&active, row(2).as_ref() as &Element);
    press(&row(2), "Enter");
    assert_eq!(*clicked.borrow(), vec!["serde", "tokio"]);
    assert_eq!(picked.get(), Some(0));
    press(&row(2), "End");
    press(&row(4), " ");
    assert_eq!(picked.get(), Some(1));
    assert_eq!(row(4).tab_index(), 0);
    // Alt+Home is the browser's home page, not a table key.
    let init = KeyboardEventInit::new();
    init.set_key("Home");
    init.set_alt_key(true);
    init.set_bubbles(true);
    let alt_home = KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    row(4).dispatch_event(&alt_home).unwrap();
    let active = dappr::framework::dom::document().active_element().unwrap();
    assert_eq!(&active, row(4).as_ref() as &Element);

    // The app can pick a row too.
    picked.set(Some(3));
    assert_eq!(
        texts(el, "tbody tr[aria-current=true] td:first-child"),
        vec!["tokio-util"]
    );

    // Sorting keeps the row picked.
    one(el, "th:first-child button").click();
    assert_eq!(
        texts(el, "tbody tr[aria-current=true] td:first-child"),
        vec!["tokio-util"]
    );

    // New data: nothing is picked.
    source.set(crates().head(2));
    assert_eq!(picked.get(), None);
    assert!(
        el.query_selector("tbody tr[aria-current]")
            .unwrap()
            .is_none()
    );
    assert_eq!(clicked.borrow().len(), 3);
}

#[wasm_bindgen_test]
fn test_a_link_in_a_clickable_row_is_followed_not_picked() {
    let dapp = Dapp::new();
    let table = dapp
        .table(crates())
        .link("crate", |row| Some(format!("#{}", row.text("crate")?)));
    let picked = table.selected();
    let el = table.element();
    one(el, "tbody tr:first-child a").click();
    assert_eq!(picked.get(), None);
    one(el, "tbody tr:first-child td:last-child").click();
    assert_eq!(picked.get(), Some(0));
}

/// In debug builds, naming a column the data does not have is reported in
/// the console, once the data has arrived, and once only.
#[cfg(debug_assertions)]
#[wasm_bindgen_test]
fn test_a_column_that_is_not_there_is_reported_in_the_console() {
    use wasm_bindgen::JsValue;
    use wasm_bindgen::prelude::Closure;

    // Listens in on console.warn while the table is built and drawn.
    let warnings = Signal::new(Vec::<String>::new());
    let spy = Closure::<dyn FnMut(JsValue, JsValue)>::new(
        clone!(warnings => move |message: JsValue, _| {
            let message = message.as_string().unwrap_or_default();
            warnings.update(|w| w.push(message));
        }),
    );
    let console = js_sys::Reflect::get(&js_sys::global(), &"console".into()).unwrap();
    let warn = js_sys::Reflect::get(&console, &"warn".into()).unwrap();
    js_sys::Reflect::set(&console, &"warn".into(), spy.as_ref()).unwrap();

    let dapp = Dapp::new();
    let source = Signal::new(DTable::new());
    let table = dapp
        .table(&source)
        .format("download", Format::Compact)
        .link("crate", |_| None)
        .sort_by("Downloads", true);
    let while_loading = warnings.get();
    source.set(crates());
    let loaded = warnings.get();
    source.set(crates());
    one(table.element(), "button.dappr-sort").click();
    let later = warnings.get();
    js_sys::Reflect::set(&console, &"warn".into(), &warn).unwrap();

    assert!(while_loading.is_empty(), "{while_loading:?}");
    assert_eq!(loaded.len(), 2, "{loaded:?}");
    assert!(loaded[0].contains(".format(\"download\", ..) does nothing"));
    assert!(loaded[1].contains(".sort_by(\"Downloads\", ..) does nothing"));
    assert_eq!(later, loaded);
}

/// `n` rows named r1, r2, .. with the numbers 1 to `n`.
fn numbered(n: usize) -> DTable {
    let mut table = DTable::with_columns(&["name", "n"]);
    for i in 1..=n {
        table.push_row((format!("r{i}"), i as f64));
    }
    table
}

/// The first and last names shown, how many, and the note.
fn page_shown(el: &Element) -> (String, String, usize, String) {
    let names = texts(el, "tbody td:first-child");
    let note = texts(el, ".dappr-table-note").remove(0);
    let last = names.last().cloned().unwrap_or_default();
    (
        names.first().cloned().unwrap_or_default(),
        last,
        names.len(),
        note,
    )
}

fn page(first: &str, last: &str, rows: usize, note: &str) -> (String, String, usize, String) {
    (first.into(), last.into(), rows, note.into())
}

#[wasm_bindgen_test]
fn test_pages_turn_and_sorting_and_searching_cover_every_row() {
    let dapp = Dapp::new();
    let source = Signal::new(numbered(1203));
    let table = dapp.table(&source).page_size(25).search();
    let el = table.element();
    let previous = one(el, ".dappr-table-pages button:first-child");
    let next = one(el, ".dappr-table-pages button:last-child");
    let at_end = |button: &HtmlElement| button.get_attribute("aria-disabled").is_some();

    assert_eq!(page_shown(el), page("r1", "r25", 25, "Rows 1–25 of 1,203"));
    assert!(at_end(&previous) && !at_end(&next));
    previous.click(); // Nothing before the first page.
    next.click();
    assert_eq!(
        page_shown(el),
        page("r26", "r50", 25, "Rows 26–50 of 1,203")
    );
    assert!(!at_end(&previous) && !at_end(&next));
    previous.click();
    assert_eq!(page_shown(el).0, "r1");

    // Sorting covers every row, past the 1,000 a table without pages shows,
    // and starts from the first page.
    next.click();
    one(el, "th:last-child button.dappr-sort").click();
    let sorted = page("r1203", "r1179", 25, "Rows 1–25 of 1,203");
    assert_eq!(page_shown(el), sorted);

    // So does searching: r1200 to r1203, r120, r12, r112, ...
    next.click();
    let search: HtmlInputElement = one(el, "input").unchecked_into();
    type_in(&search, "r12");
    let found = numbered(1203).filter(|row| row.text("name").unwrap().starts_with("r12"));
    assert_eq!(found.n_rows(), 15);
    assert_eq!(
        page_shown(el),
        page("r1203", "r12", 15, "15 of 1,203 rows match")
    );
    // Few enough for one page: no buttons, until there are more again.
    let pages = one(el, ".dappr-table-pages");
    assert!(pages.has_attribute("hidden"));
    assert_eq!(pages.offset_height(), 0);
    type_in(&search, "r11");
    assert_eq!(page_shown(el).3, "Rows 1–25 of 111 that match");
    assert!(!pages.has_attribute("hidden"));

    // New data starts from the first page, and keeps the search and order.
    next.click();
    source.set(numbered(150));
    assert_eq!(
        page_shown(el),
        page("r119", "r11", 11, "11 of 150 rows match")
    );
    type_in(&search, "");
    assert_eq!(page_shown(el), page("r150", "r126", 25, "Rows 1–25 of 150"));
}

/// The last page can be short, and reaching it keeps the focus on Next, so
/// the keyboard is not sent back to the top of the page.
#[wasm_bindgen_test]
fn test_the_last_page_and_a_top_n_in_pages() {
    let dapp = Dapp::new();
    let table = dapp.table(numbered(100)).max_rows(60).page_size(25);
    let el = table.element();
    let next = one(el, ".dappr-table-pages button:last-child");
    let of = |rows: &str| format!("Rows {rows} of the first 60");

    assert_eq!(page_shown(el), page("r1", "r25", 25, &of("1–25")));
    next.focus().unwrap();
    next.click();
    next.click();
    assert_eq!(page_shown(el), page("r51", "r60", 10, &of("51–60")));
    assert_eq!(next.get_attribute("aria-disabled").as_deref(), Some("true"));
    let focused = web_sys::window()
        .unwrap()
        .document()
        .unwrap()
        .active_element();
    assert_eq!(focused.as_ref(), Some(next.as_ref()));
    next.click(); // Nothing after the last page.
    assert_eq!(page_shown(el).0, "r51");

    // Called again, it changes the size and adds no second set of buttons.
    let table = table.page_size(40);
    assert_eq!(page_shown(table.element()).3, of("1–40"));
    assert_eq!(texts(table.element(), ".dappr-table-pages button").len(), 2);
}

/// A select can drive the page size. A new size goes back to the first page;
/// the same size again does not.
#[wasm_bindgen_test]
fn test_the_page_size_follows_a_signal() {
    let dapp = Dapp::new();
    let rows = dapp.select("Rows per page", &[25, 50, 100]);
    let table = dapp.table(numbered(120)).page_size(rows.value());
    let el = table.element();
    let next = one(el, ".dappr-table-pages button:last-child");
    let select: HtmlSelectElement = one(rows.element(), "select").unchecked_into();
    let pick = |index: i32| {
        select.set_selected_index(index);
        select
            .dispatch_event(&Event::new("change").unwrap())
            .unwrap();
    };

    next.click();
    assert_eq!(page_shown(el), page("r26", "r50", 25, "Rows 26–50 of 120"));
    pick(1);
    assert_eq!(page_shown(el), page("r1", "r50", 50, "Rows 1–50 of 120"));
    next.click();
    let second = page("r51", "r100", 50, "Rows 51–100 of 120");
    assert_eq!(page_shown(el), second);
    rows.value().set(50);
    assert_eq!(page_shown(el), second);
    pick(2);
    assert_eq!(page_shown(el), page("r1", "r100", 100, "Rows 1–100 of 120"));
    // Every row fits: no buttons, until a smaller size is picked.
    let size = Signal::new(500_usize);
    let table = table.page_size(&size);
    let el = table.element();
    let pages = one(el, ".dappr-table-pages");
    assert_eq!(texts(el, "tbody tr").len(), 120);
    assert!(pages.has_attribute("hidden"));
    // The last call wins: the select no longer has a say.
    pick(0);
    assert_eq!(texts(el, "tbody tr").len(), 120);
    size.set(0); // At least one row.
    assert_eq!(page_shown(el), page("r1", "r1", 1, "Rows 1–1 of 120"));
    assert!(!pages.has_attribute("hidden"));

    // A row picked stays picked, also when the first page does not have it.
    size.set(10);
    table.selected().set(Some(30));
    assert_eq!(page_shown(el).3, "Rows 31–40 of 120");
    size.set(20);
    assert_eq!(page_shown(el).3, "Rows 1–20 of 120");
    assert_eq!(table.selected().get(), Some(30));
}

/// A row is picked by its index in the data on every page, the arrow keys
/// stay on the page, and a row the app picks is shown on its page.
#[wasm_bindgen_test]
fn test_rows_are_picked_across_pages() {
    let dapp = Dapp::new();
    let table = dapp
        .table(numbered(30))
        .sort_by("n", true)
        .page_size(10)
        .search();
    let el = table.element();
    let next = one(el, ".dappr-table-pages button:last-child");
    let selected = table.selected();
    let clicked = Signal::new(String::new());
    table.row_clicked(clone!(clicked => move |row| {
        clicked.set(row.text("name").unwrap().to_string());
    }));

    next.click(); // r20 to r11
    one(el, "tbody tr:nth-child(3) td").click();
    assert_eq!(
        (clicked.get(), selected.get()),
        ("r18".to_string(), Some(17))
    );
    assert_eq!(texts(el, "tbody tr[aria-current] td")[0], "r18");
    let last = one(el, "tbody tr:last-child");
    last.focus().unwrap();
    press(&last, "ArrowDown");
    assert_eq!(page_shown(el).0, "r20");

    // Still picked when its page is left and come back to.
    next.click();
    assert!(texts(el, "tbody tr[aria-current]").is_empty());
    one(el, ".dappr-table-pages button:first-child").click();
    assert_eq!(texts(el, "tbody tr[aria-current] td")[0], "r18");

    // Picked by the app: its page is shown, unless the search leaves it out.
    selected.set(Some(0));
    assert_eq!(page_shown(el).3, "Rows 21–30 of 30");
    assert_eq!(texts(el, "tbody tr[aria-current] td")[0], "r1");
    type_in(&one(el, "input").unchecked_into(), "r2");
    selected.set(Some(4));
    assert_eq!(
        page_shown(el),
        page("r29", "r20", 10, "Rows 1–10 of 11 that match")
    );
}

/// Only the header changes with a label: sorting, formats and rows still go
/// by the column's name. One format covers the columns with none of their own,
/// also those that come later.
#[wasm_bindgen_test]
fn test_labels_and_one_format_for_every_number_column() {
    let dapp = Dapp::new();
    let source = Signal::new(crates());
    let table = dapp
        .table(&source)
        .label("downloads", "Downloads")
        .format("share", Format::Percent(1))
        .format_numbers(Format::Compact);
    let el = table.element();
    let clicked = Signal::new(0.0);
    table.row_clicked(clone!(clicked => move |row| clicked.set(row.number("downloads").unwrap())));

    assert_eq!(texts(el, "th"), vec!["crate", "Downloads", "share"]);
    one(el, "th:nth-child(2) button").click();
    assert_eq!(
        texts(el, "tbody tr:first-child td"),
        vec!["serde", "250M", "43.0%"]
    );
    one(el, "tbody tr:first-child td").click();
    assert_eq!(clicked.get(), 250_000_000.0);

    source.set(
        crates()
            .rename("share", "serde")
            .rename("downloads", "tokio"),
    );
    assert_eq!(texts(el, "th"), vec!["crate", "tokio", "serde"]);
    assert_eq!(
        texts(el, "tbody tr:first-child td"),
        vec!["tokio", "180M", "0.31"]
    );
}

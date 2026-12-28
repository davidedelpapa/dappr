#![allow(dead_code)]
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent, KeyboardEventInit};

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

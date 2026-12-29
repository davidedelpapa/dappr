#![allow(dead_code)]
use dappr::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::*;
use web_sys::{Document, Element, window};

wasm_bindgen_test_configure!(run_in_browser);

fn document() -> Document {
    window().unwrap().document().unwrap()
}

fn computed(el: &Element, property: &str) -> String {
    window()
        .unwrap()
        .get_computed_style(el)
        .unwrap()
        .unwrap()
        .get_property_value(property)
        .unwrap()
}

#[wasm_bindgen_test]
fn test_container_holds_what_is_added_to_it() {
    let dapp = Dapp::new();
    let container = dapp.container();
    container.set_id("c1");
    dapp.text("after the container");
    container.text("inside the container");

    let el = document().get_element_by_id("c1").unwrap();
    assert_eq!(el.tag_name(), "DIV");
    assert_eq!(el.inner_html(), "<p>inside the container</p>");
}

#[wasm_bindgen_test]
fn test_section_card_and_expander_use_semantic_elements() {
    let dapp = Dapp::new();
    assert_eq!(dapp.section().element().tag_name(), "SECTION");
    assert_eq!(dapp.card().element().tag_name(), "ARTICLE");

    let titled = dapp.card_titled("Title");
    titled.text("body");
    assert_eq!(
        titled.element().inner_html(),
        "<header>Title</header><p>body</p>"
    );

    let closed = dapp.expander("More");
    closed.text("hidden");
    assert_eq!(closed.element().tag_name(), "DETAILS");
    assert_eq!(
        closed.element().inner_html(),
        "<summary>More</summary><p>hidden</p>"
    );
    assert!(closed.get_attribute("open").is_none());
    assert!(dapp.expander_open("More").get_attribute("open").is_some());
}

#[wasm_bindgen_test]
fn test_columns_count_comes_from_the_pattern() {
    let dapp = Dapp::new();
    let [a, b, c] = dapp.columns();
    a.text("A");
    b.text("B");
    c.text("C");

    let row = a.element().parent_element().unwrap();
    assert_eq!(row.child_element_count(), 3);
    assert_eq!(row.class_name(), "dappr-columns");
    assert_eq!(computed(&row, "display"), "flex");
    assert_eq!(row.text_content().unwrap(), "ABC");
}

/// The test page is wider than the 768px breakpoint, so the columns are
/// side by side and their widths follow the weights.
#[wasm_bindgen_test]
fn test_weighted_columns_have_proportional_widths() {
    let dapp = Dapp::new();
    let [wide, narrow] = dapp.columns_weighted([3, 1]);
    wide.text("wide");
    narrow.text("narrow");

    let (w, n) = (
        wide.element().get_bounding_client_rect(),
        narrow.element().get_bounding_client_rect(),
    );
    assert_eq!(w.top(), n.top(), "columns should sit on the same row");
    let ratio = w.width() / n.width();
    assert!((ratio - 3.0).abs() < 0.05, "expected 3:1, got {ratio}");
}

/// `columns_n` makes the same row as `columns`, with the count given at run
/// time, and equal widths.
#[wasm_bindgen_test]
fn test_columns_n_takes_its_count_at_run_time() {
    let dapp = Dapp::new();
    let names = ["North", "South", "East", "West"];
    let columns = dapp.columns_n(names.len());
    assert_eq!(columns.len(), 4);
    for (column, name) in columns.iter().zip(names) {
        column.text(name);
    }

    let row = columns[0].element().parent_element().unwrap();
    assert_eq!(row.class_name(), "dappr-columns");
    assert_eq!(row.child_element_count(), 4);
    assert_eq!(row.text_content().unwrap(), "NorthSouthEastWest");

    let first = columns[0].element().get_bounding_client_rect();
    for column in &columns[1..] {
        let rect = column.element().get_bounding_client_rect();
        assert_eq!(
            rect.top(),
            first.top(),
            "columns should sit on the same row"
        );
        assert!(
            (rect.width() - first.width()).abs() < 0.5,
            "widths should be equal"
        );
    }
}

/// With nothing to show, `columns_n(0)` adds nothing to the page.
#[wasm_bindgen_test]
fn test_columns_n_of_zero_adds_nothing() {
    let dapp = Dapp::new();
    let container = dapp.container();
    assert!(container.columns_n(0).is_empty());
    assert_eq!(container.element().child_element_count(), 0);
}

#[wasm_bindgen_test]
fn test_containers_nest() {
    let dapp = Dapp::new();
    let [left, _right] = dapp.columns();
    let card = left.card();
    let [inner_a, _inner_b] = card.columns();
    inner_a.button("deep");

    let button = inner_a.element().first_element_child().unwrap();
    assert_eq!(button.tag_name(), "BUTTON");
    assert!(left.element().contains(Some(&button)));
    assert!(card.element().contains(Some(&button)));
}

/// Inside `with`, `text!` and `dapp!` target the container; afterwards they
/// target the page again. Nested `with` blocks unwind in order.
#[wasm_bindgen_test]
fn test_with_redirects_text_macro_and_restores() {
    dapp!(dapp, {
        let outer = dapp.container();
        let inner = outer.container();
        outer.set_id("with-outer");
        inner.set_id("with-inner");

        outer.with(|_| {
            text!("outer-1");
            inner.with(|inner| {
                text!("inner-1");
                inner.text("inner-2");
            });
            dapp!(current, {
                current.text("outer-2");
            });
        });
        text!("page-level-after-with");
    });

    let inner = document().get_element_by_id("with-inner").unwrap();
    let outer = document().get_element_by_id("with-outer").unwrap();
    assert_eq!(inner.text_content().unwrap(), "inner-1inner-2");
    assert_eq!(
        outer.text_content().unwrap(),
        "inner-1inner-2outer-1outer-2"
    );
    assert!(!outer.text_content().unwrap().contains("page-level"));
    assert!(
        document()
            .get_element_by_id("dapp")
            .unwrap()
            .text_content()
            .unwrap()
            .contains("page-level-after-with")
    );
}

/// `with` returns whatever its body returns.
#[wasm_bindgen_test]
fn test_with_returns_the_body_value() {
    let dapp = Dapp::new();
    let input = dapp.card().with(|card| card.text_input("inside"));
    assert_eq!(
        input.element().parent_element().unwrap().tag_name(),
        "ARTICLE"
    );
}

#[wasm_bindgen_test]
fn test_sidebar_is_single_and_sits_before_the_app() {
    let dapp = Dapp::new();
    let first = dapp.sidebar();
    first.text("from the page");
    // Asking again, even from inside a container, gives the same sidebar.
    dapp.card().sidebar().text("from a card");

    let sidebar = document().get_element_by_id("dappr-sidebar").unwrap();
    assert_eq!(sidebar.tag_name(), "ASIDE");
    assert_eq!(sidebar.text_content().unwrap(), "from the pagefrom a card");
    let app = document().get_element_by_id("dapp").unwrap();
    assert_eq!(sidebar.next_element_sibling().unwrap(), app);
    assert!(
        app.parent_element()
            .unwrap()
            .class_list()
            .contains("dappr-has-sidebar")
    );
}

/// A container can be removed with everything in it.
#[wasm_bindgen_test]
fn test_container_unmount_removes_its_content() {
    let dapp = Dapp::new();
    let card = dapp.card();
    card.set_id("doomed");
    card.text("gone soon");
    card.unmount();
    assert!(document().get_element_by_id("doomed").is_none());
}

// ---- Tabs -----------------------------------------------------------------

fn tab_buttons(root: &Element) -> Vec<web_sys::HtmlElement> {
    let list = root.query_selector_all("[role=tab]").unwrap();
    (0..list.length())
        .map(|i| list.item(i).unwrap().dyn_into().unwrap())
        .collect()
}

fn attr(el: &Element, name: &str) -> String {
    el.get_attribute(name).unwrap_or_default()
}

fn press(target: &web_sys::HtmlElement, key: &str, alt: bool) {
    let init = web_sys::KeyboardEventInit::new();
    init.set_key(key);
    init.set_alt_key(alt);
    init.set_bubbles(true);
    init.set_cancelable(true);
    let event =
        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict("keydown", &init).unwrap();
    target.dispatch_event(&event).unwrap();
}

/// The panel around a tab's content, which the tabs show and hide.
fn panel(tab: &Tab) -> Element {
    tab.element().parent_element().unwrap()
}

/// The element holding a set of tabs, from one of them.
fn tabs_root(tab: &Tab) -> Element {
    panel(tab).parent_element().unwrap()
}

/// Which panels are shown, as true/false per tab.
fn shown_panels(tabs: &[Tab]) -> Vec<bool> {
    tabs.iter()
        .map(|tab| !panel(tab).has_attribute("hidden"))
        .collect()
}

#[wasm_bindgen_test]
fn test_tabs_show_one_panel_at_a_time() {
    let dapp = Dapp::new();
    let tabs = dapp.tabs(["Overview", "Versions", "Owners"]);
    tabs[0].text("first");
    tabs[1].text("second");
    let root = tabs_root(&tabs[0]);
    assert!(root.class_list().contains("dappr-tabs"));

    // A tab list of buttons, each tied to its panel both ways.
    let list = root.first_element_child().unwrap();
    assert_eq!(attr(&list, "role"), "tablist");
    let buttons = tab_buttons(&root);
    let labels: Vec<String> = buttons.iter().map(|b| b.text_content().unwrap()).collect();
    assert_eq!(labels, ["Overview", "Versions", "Owners"]);
    for (button, tab) in buttons.iter().zip(&tabs) {
        let panel = panel(tab);
        assert_eq!(attr(button, "type"), "button");
        assert_eq!(attr(button, "aria-controls"), panel.id());
        assert_eq!(attr(&panel, "role"), "tabpanel");
        assert_eq!(attr(&panel, "aria-labelledby"), button.id());
    }
    assert_eq!(tabs[1].element().inner_html(), "<p>second</p>");
    // The app's own id goes on the content, and leaves the tie alone.
    tabs[1].set_id("versions");
    assert_eq!(attr(&buttons[1], "aria-controls"), panel(&tabs[1]).id());
    assert_ne!(panel(&tabs[1]).id(), "versions");

    // The first is shown, and only it can be reached with Tab.
    assert_eq!(shown_panels(&tabs), [true, false, false]);
    assert_eq!(attr(&buttons[0], "aria-selected"), "true");
    assert_eq!(attr(&buttons[1], "aria-selected"), "false");
    assert_eq!(
        buttons.iter().map(|b| b.tab_index()).collect::<Vec<_>>(),
        [0, -1, -1]
    );

    // A click shows another; `shown` follows; `select` works from code.
    let on_versions = tabs[1].shown();
    assert!(!on_versions.get());
    buttons[1].click();
    assert_eq!(shown_panels(&tabs), [false, true, false]);
    assert_eq!(attr(&buttons[1], "aria-selected"), "true");
    assert_eq!(buttons[1].tab_index(), 0);
    assert!(on_versions.get());
    tabs[2].select();
    assert_eq!(shown_panels(&tabs), [false, false, true]);
    assert!(!on_versions.get());
    assert!(tabs[2].shown().get());
}

#[wasm_bindgen_test]
fn test_tabs_move_with_the_arrow_keys() {
    let dapp = Dapp::new();
    let tabs = dapp.tabs(["A", "B", "C"]);
    let root = tabs_root(&tabs[0]);
    let buttons = tab_buttons(&root);
    let focused = || {
        let active = document().active_element().unwrap();
        buttons.iter().position(|b| **b == active)
    };

    buttons[0].focus().unwrap();
    press(&buttons[0], "ArrowRight", false);
    assert_eq!(shown_panels(&tabs), [false, true, false]);
    assert_eq!(focused(), Some(1));
    press(&buttons[1], "End", false);
    assert_eq!(focused(), Some(2));
    // Around the ends.
    press(&buttons[2], "ArrowRight", false);
    assert_eq!(shown_panels(&tabs), [true, false, false]);
    press(&buttons[0], "ArrowLeft", false);
    assert_eq!(focused(), Some(2));
    press(&buttons[2], "Home", false);
    assert_eq!(shown_panels(&tabs), [true, false, false]);
    assert_eq!(focused(), Some(0));
    // Alt+Left is the browser's Back, not a tab key.
    press(&buttons[0], "ArrowLeft", true);
    assert_eq!(shown_panels(&tabs), [true, false, false]);
}

#[wasm_bindgen_test]
fn test_tabs_are_containers_and_nest() {
    let dapp = Dapp::new();
    let [outer, _other] = dapp.tabs(["Outer", "Other"]);
    let [left, right] = outer.columns();
    let [inner_a, inner_b] = right.tabs(["Inner A", "Inner B"]);
    left.text("left");
    inner_b.text("deep");
    inner_b.select();
    assert_eq!(inner_b.element().inner_html(), "<p>deep</p>");
    assert_eq!(shown_panels(&[inner_a.clone(), inner_b]), [false, true]);
    // Picking an inner tab leaves the outer ones as they were.
    assert!(!panel(&outer).has_attribute("hidden"));
    // Every set of tabs has ids of its own.
    assert_ne!(panel(&outer).id(), panel(&inner_a).id());
}

#[wasm_bindgen_test]
fn test_tabs_with_no_labels_add_nothing() {
    let dapp = Dapp::new();
    let container = dapp.container();
    let none: [Tab; 0] = container.tabs([]);
    assert!(none.is_empty());
    assert_eq!(container.element().child_element_count(), 0);
}

#[wasm_bindgen_test]
fn test_tabs_are_underlined_not_buttons() {
    let dapp = Dapp::new();
    let tabs = dapp.tabs(["Shown", "Hidden"]);
    let root = tabs_root(&tabs[0]);
    let buttons = tab_buttons(&root);
    let primary = {
        // The theme's primary colour, as the browser resolves it.
        let probe = document().create_element("span").unwrap();
        probe
            .set_attribute("style", "color: var(--pico-primary)")
            .unwrap();
        root.append_child(&probe).unwrap();
        let colour = computed(&probe, "color");
        probe.remove();
        colour
    };
    // Not Pico's filled buttons: no background, no rounded border.
    assert_eq!(
        computed(&buttons[1], "background-color"),
        "rgba(0, 0, 0, 0)"
    );
    assert_eq!(computed(&buttons[1], "border-top-width"), "0px");
    assert_eq!(computed(&buttons[1], "margin-bottom"), "0px");
    // The tab shown: in the primary colour, underlined in it.
    assert_eq!(computed(&buttons[0], "color"), primary);
    assert_eq!(computed(&buttons[0], "border-bottom-color"), primary);
    assert_eq!(computed(&buttons[0], "border-bottom-width"), "3px");
    assert_ne!(computed(&buttons[1], "color"), primary);
    // A hidden panel takes no room.
    assert_eq!(computed(&panel(&tabs[1]), "display"), "none");
}

// ---- Centering and widths ------------------------------------------------

fn rect(el: &Element) -> web_sys::DomRect {
    el.get_bounding_client_rect()
}

/// Where the element's middle is, across.
fn middle_x(el: &Element) -> f64 {
    let r = rect(el);
    r.left() + r.width() / 2.0
}

/// The middle of the element's content box, across: its padding left out.
fn content_middle_x(el: &Element) -> f64 {
    let px = |side| {
        computed(el, side)
            .trim_end_matches("px")
            .parse::<f64>()
            .unwrap()
    };
    let r = rect(el);
    (r.left() + px("padding-left") + r.right() - px("padding-right")) / 2.0
}

fn rem() -> f64 {
    computed(&document().document_element().unwrap(), "font-size")
        .trim_end_matches("px")
        .parse()
        .unwrap()
}

fn assert_near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1.5, "{what}: {a} and {b}");
}

#[wasm_bindgen_test]
fn test_centered_moves_text_and_narrow_components_to_the_middle() {
    let dapp = Dapp::new();
    let area = dapp.container();
    let title = area.title("In the middle").centered();
    assert_eq!(computed(title.element(), "text-align"), "center");

    let button = area.button("Start").centered();
    let el = button.element();
    assert!(rect(el).width() < rect(area.element()).width() / 2.0);
    assert_near(middle_x(el), content_middle_x(area.element()), "a button");

    let switch = area.switch("On", false).centered();
    assert_near(
        middle_x(switch.element()),
        content_middle_x(area.element()),
        "a switch",
    );
    area.unmount();
}

#[wasm_bindgen_test]
fn test_a_centered_container_centers_what_is_in_it_but_keeps_its_width() {
    let dapp = Dapp::new();
    let plain = dapp.container();
    let hero = dapp.container().centered();
    let text = hero.text("Centered text");
    let button = hero.button("Go");
    let narrow = hero.card().max_width(10);
    let drawing = hero.svg(r#"<svg width="40" height="20" viewBox="0 0 40 20"></svg>"#);
    let field = hero.text_input("Name");
    let mut numbers = DTable::with_columns(&["a"]);
    numbers.push_row([1.0]);
    let table = hero.table(numbers);

    assert_eq!(rect(hero.element()).width(), rect(plain.element()).width());
    assert_eq!(computed(text.element(), "text-align"), "center");
    let center = content_middle_x(hero.element());
    assert_near(middle_x(button.element()), center, "a button");
    assert_near(middle_x(narrow.element()), center, "a narrow card");
    let svg = drawing.element().query_selector("svg").unwrap().unwrap();
    assert_near(middle_x(&svg), center, "a drawing");

    // What is typed in a field, and table cells, keep their alignment.
    let input = field.element().query_selector("input").unwrap().unwrap();
    assert_ne!(computed(&input, "text-align"), "center");
    let cell = table.element().query_selector("td").unwrap().unwrap();
    assert_ne!(computed(&cell, "text-align"), "center");

    plain.unmount();
    hero.unmount();
}

#[wasm_bindgen_test]
fn test_a_centered_column_keeps_its_share() {
    let dapp = Dapp::new();
    let [left, right] = dapp.columns();
    let left = left.centered();
    left.button("Short");
    right.button("Short");
    assert_near(
        rect(left.element()).width(),
        rect(right.element()).width(),
        "the columns",
    );
    left.element().parent_element().unwrap().remove();
}

#[wasm_bindgen_test]
fn test_max_width_makes_a_narrower_centered_component() {
    let dapp = Dapp::new();
    let area = dapp.container();
    let card = area.card().max_width(12);
    let text = card.text("Left inside the card");
    let el = card.element();
    assert_eq!(computed(el, "max-width"), format!("{}px", 12.0 * rem()));
    assert_near(rect(el).width(), 12.0 * rem(), "the card's width");
    assert_near(middle_x(el), content_middle_x(area.element()), "the card");
    assert_ne!(computed(text.element(), "text-align"), "center");

    // Again: the new width replaces the old one, and fractions work.
    let card = card.max_width(8.5);
    assert_eq!(
        computed(card.element(), "max-width"),
        format!("{}px", 8.5 * rem())
    );

    // A button becomes a block of its own, so that it can move to the middle.
    let button = area.button("Wide").max_width(10);
    assert_eq!(computed(button.element(), "display"), "block");
    assert_near(
        middle_x(button.element()),
        content_middle_x(area.element()),
        "the button",
    );
    area.unmount();
}

#[wasm_bindgen_test]
fn test_middle_puts_the_content_in_the_middle_of_the_window() {
    let dapp = Dapp::new();
    let welcome = dapp.container().centered().middle();
    let text = welcome.text("Welcome");
    let el = welcome.element();
    let window_height = window().unwrap().inner_height().unwrap().as_f64().unwrap();
    assert!(
        rect(el).height() > window_height / 2.0,
        "{} of {window_height}",
        rect(el).height()
    );
    let (outer, inner) = (rect(el), rect(text.element()));
    assert_near(
        inner.top() + inner.height() / 2.0,
        outer.top() + outer.height() / 2.0,
        "the text's height",
    );
    welcome.unmount();
}

#[wasm_bindgen_test]
fn test_page_width_sets_the_page_and_can_be_changed_back() {
    let dapp = Dapp::new();
    let app = document().get_element_by_id("dapp").unwrap();
    let normal = rect(&app).width();

    dapp.page_width(PageWidth::Full);
    assert_eq!(computed(&app, "max-width"), "none");
    assert!(rect(&app).width() >= normal);

    // From a container too: it is the page's width.
    dapp.container().page_width(PageWidth::Narrow);
    assert!(app.class_list().contains("dappr-page-narrow"));
    assert!(!app.class_list().contains("dappr-page-full"));
    assert!(rect(&app).width() <= normal.min(46.0 * rem()) + 0.5);

    dapp.page_width(PageWidth::Normal);
    assert_eq!(rect(&app).width(), normal);
    assert!(!app.class_list().contains("dappr-page-narrow"));
}

#[wasm_bindgen_test]
fn test_card_titles_and_expander_labels_follow_a_signal() {
    let dapp = Dapp::new();
    let region = Signal::new("North".to_string());
    let card = dapp.card_titled(live!("Sales in the {}", region));
    card.text("1.2M");
    let more = dapp.expander(&region);
    let open = dapp.expander_open(region.map(|r| r.to_uppercase()));
    region.set("South".to_string());
    assert_eq!(
        card.element().inner_html(),
        "<header>Sales in the South</header><p>1.2M</p>"
    );
    assert_eq!(more.element().inner_html(), "<summary>South</summary>");
    assert_eq!(open.element().inner_html(), "<summary>SOUTH</summary>");

    // The names of a list, as a loop gives them.
    for name in &["one", "two"] {
        let card = dapp.card_titled(name);
        assert_eq!(card.element().text_content().unwrap(), *name);
    }
}

/// The footer, the page and the sidebar as they are laid out in a window
/// wide enough for the sidebar to sit beside them (the test frame is wider
/// than 992px, or the checks of the columns are left out).
#[wasm_bindgen_test]
fn test_footer_is_single_and_sits_below_the_app() {
    let dapp = Dapp::new();
    dapp.page_width(PageWidth::Full);
    let first = dapp.footer();
    first.text("from the page");
    // Asking again, even from inside a container, gives the same footer.
    dapp.card().footer().text("from a card");

    let app = document().get_element_by_id("dapp").unwrap();
    let footer = document().get_element_by_id("dappr-footer").unwrap();
    assert_eq!(footer.tag_name(), "FOOTER");
    assert_eq!(footer.text_content().unwrap(), "from the pagefrom a card");
    assert_eq!(app.next_element_sibling().unwrap(), footer);
    assert_eq!(app.parent_element(), footer.parent_element());
    let line = footer.first_element_child().unwrap();
    let caption = dapp.caption("muted");
    for property in ["color", "font-size"] {
        let muted = computed(caption.element(), property);
        assert_eq!(computed(&line, property), muted, "{property}");
    }

    // As wide as the page, whether that was set before it was made or after.
    let same_width = |what: &str| {
        let (app, footer) = (rect(&app), rect(&footer));
        assert_near(footer.left(), app.left(), what);
        assert_near(footer.right(), app.right(), what);
        assert!(footer.top() >= app.bottom() - 0.5, "{what}: below the page");
    };
    same_width("set before");
    for width in [PageWidth::Narrow, PageWidth::Normal] {
        dapp.page_width(width);
        same_width(&format!("{width:?}"));
    }

    // Next to the sidebar, it stays in the page's column; with the sidebar
    // hidden, both have the whole width again.
    let alone = rect(&app).left();
    let sidebar = dapp.sidebar();
    same_width("with a sidebar");
    let wide = window()
        .unwrap()
        .match_media("(min-width: 992px)")
        .unwrap()
        .unwrap()
        .matches();
    if wide {
        let sidebar = rect(sidebar.element());
        assert!(rect(&footer).left() >= sidebar.right() - 0.5);
    }
    let sidebar = sidebar.visible(false);
    same_width("with the sidebar hidden");
    assert!(rect(&app).left() <= alone + 0.5, "no strip on the left");
    let _shown_again = sidebar.visible(true);

    // It sits at the bottom of the window when the page is shorter.
    let height = window().unwrap().inner_height().unwrap().as_f64().unwrap();
    let page = document().document_element().unwrap();
    let contents = document()
        .query_selector_all("#dapp > :not([hidden])")
        .unwrap();
    let hide = |hidden: bool| {
        for i in 0..contents.length() {
            let el: Element = contents.item(i).unwrap().unchecked_into();
            el.toggle_attribute_with_force("hidden", hidden).unwrap();
        }
    };
    hide(true);
    let bottom = rect(&footer).bottom() + f64::from(page.scroll_top());
    hide(false);
    assert!(bottom >= height - 1.0, "{bottom} is above {height}");
    first.unmount();
    assert!(document().get_element_by_id("dappr-footer").is_none());
}

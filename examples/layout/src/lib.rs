//! # Layout example
//!
//! Every layout method returns a `Container`, and a `Container` has the same
//! methods as the page itself. So there are two ways to fill one:
//!
//! - call methods on it: `left.button("Add")`;
//! - open a `with` block, inside which `text!` writes into it.
use dappr::prelude::*;

const BOOK: &str = "https://github.com/davidedelpapa/dappr/blob/main/book/src/layout.md";

#[dappr::main]
fn app(dapp: &Dapp) {
    // The sidebar holds the controls; the page reacts to them.
    let sidebar = dapp.sidebar();
    sidebar.subheader("Settings");
    let name = sidebar.text_input("Your name");
    let city = sidebar.text_input("Your city");

    title!("Layout example");
    subtitle!("Sidebar, columns, cards, tabs and expanders");

    // The nav bar's menu: links, and a dropdown of more. A link to `#id`
    // jumps to the part of the page with that id; on a phone the menu folds
    // behind a ☰ button.
    dapp.nav()
        .link("Cards", "#cards")
        .link("Tabs", "#tabs")
        .link("Columns", "#columns");
    dapp.nav()
        .dropdown("More")
        .link("Help", "#help")
        .link("Layout in the book", BOOK);

    // Two equal columns. The count comes from the pattern on the left.
    let [left, right] = dapp.columns();

    // Style 1: methods on the container.
    let greeting = left.card_titled("Greeting");
    greeting.set_id("cards");
    greeting.text(live!("Hello, {}!", name.value()));

    // Style 2: a `with` block, so `text!` lands in the container.
    right.card_titled("Location").with(|_| {
        text!("You are in {}.", city.value());
    });

    // Tabs: one panel shown at a time, each one a Container. Kept in the
    // address, so a link ending in ?tab=notes opens the page on that tab.
    dapp.subheader("Tabs").set_id("tabs");
    let [about, notes] = dapp.tabs_in_address("tab", ["About", "Notes"]);
    about.text("Only the tab picked is shown. Try the arrow keys, too.");
    notes.text(live!("Notes for {} in {}.", name.value(), city.value()));

    // Weighted columns: the first is three times as wide as the second.
    let [wide, narrow] = dapp.columns_weighted([3, 1]);
    wide.set_id("columns");
    wide.with(|_| {
        subheader!("A wide column");
        text!("Containers nest: this column holds three more.");
        // Inside `with`, `dapp!` gives the container being filled.
        dapp!(wide, {
            let [a, b, c] = wide.columns();
            a.card().text("One");
            b.card().text("Two");
            c.card().text("Three");
        });
    });
    narrow.subheader("A narrow one");
    let add = narrow.button("Add one");
    narrow.text(live!("Clicked {} times", add.clicks()));

    let help = dapp.expander("What is going on here?");
    help.set_id("help");
    help.text(
        "Each layout method returns a Container. A Container has every \
         method the page has, so layouts nest to any depth.",
    );
}

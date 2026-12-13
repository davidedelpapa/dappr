//! # Events: pins on a map
//!
//! Click the map to pin a café, Shift+click to pin a library, right-click a
//! pin to remove it. With the map focused, Backspace or Ctrl+Z (⌘Z on a
//! Mac) takes back the last pin, and Escape removes them all.
//!
//! Each listener reads what it needs from the `Event` it gets: where the
//! pointer was (`x`, `y`), which button (`button`), which keys were held
//! (`shift`, `ctrl`, `meta`) and which key was pressed (`key`). The pins
//! are data: the counts and the table follow them.
//!
//! The map's look (streets, a river, a park, the colour of each kind of
//! pin) is all in `src/map.css`.

use dappr::prelude::*;

// The map's stylesheet: `town::CSS`, with `town::map` its class.
style_file!("town", "src/map.css");

/// A map pin's outline: its tip at (0, 0), and a hole in its head.
const PIN: &str = "M0 0C-3-5-9-11-9-18a9 9 0 1 1 18 0c0 7-6 13-9 18z\
                   M0-21.5a3.5 3.5 0 1 0 0 7a3.5 3.5 0 1 0 0-7z";

/// A pin: what is there, and where, in pixels from the map's top-left
/// corner.
#[derive(Clone)]
struct Pin {
    kind: &'static str,
    x: f64,
    y: f64,
}

#[dappr::main]
fn app(dapp: &Dapp) {
    dapp.style(town::CSS);
    title!("Pins on a map");
    text!(
        "Click to pin a café, Shift+click to pin a library, right-click a pin \
         to remove it. On the map, Backspace takes back the last pin and \
         Escape removes them all."
    );

    let pins: Signal<Vec<Pin>> = Signal::new(Vec::new());
    let [left, right] = dapp.columns_weighted([2, 1]);

    let map = left.svg(pins.map(|pins| draw(pins)));
    map.add_class(town::map);
    map.set_attribute("tabindex", "0"); // so it can take the keyboard

    // The mouse: the main button pins, the secondary one unpins.
    map.add_event_listener(
        "mousedown",
        clone!(pins => move |event| {
            let (Some(x), Some(y)) = (event.x(), event.y()) else {
                return;
            };
            match event.button() {
                Some(MouseButton::Main) => {
                    let kind = if event.shift() { "library" } else { "café" };
                    pins.update(|pins| pins.push(Pin { kind, x, y }));
                }
                Some(MouseButton::Secondary) => pins.update(|pins| {
                    // The pin under the pointer: the last one drawn there.
                    let under = |pin: &Pin| (pin.x - x).hypot(pin.y - 14.0 - y) < 14.0;
                    if let Some(i) = pins.iter().rposition(under) {
                        pins.remove(i);
                    }
                }),
                _ => {}
            }
        }),
    )
    .detach();
    // The secondary button unpins, so the browser's menu stays shut.
    map.add_event_listener("contextmenu", |event| event.prevent_default())
        .detach();

    // The keyboard, while the map has the focus.
    map.add_event_listener(
        "keydown",
        clone!(pins => move |event| {
            let key = event.key().unwrap_or_default();
            let undo = (event.ctrl() || event.meta()) && key.eq_ignore_ascii_case("z");
            if key == "Backspace" || undo {
                event.prevent_default(); // the browser has its own use for both
                pins.update(|pins| {
                    pins.pop();
                });
            } else if key == "Escape" {
                pins.set(Vec::new());
            }
        }),
    )
    .detach();

    // The pins, as data.
    let count = |kind: &'static str| {
        pins.map(move |pins| {
            pins.iter()
                .filter(|pin| pin.kind == kind)
                .count()
                .to_string()
        })
    };
    right.metric("Cafés", count("café"));
    right.metric("Libraries", count("library"));
    right.table(pins.map(|pins| {
        let mut table = DTable::with_columns(&["pin", "x", "y"]);
        for pin in pins {
            table.push_row((pin.kind, pin.x.round(), pin.y.round()));
        }
        table
    }));
}

/// The map's drawing: one pin shape per pin, which the stylesheet colours
/// by its `data-kind`.
fn draw(pins: &[Pin]) -> String {
    let mut svg = String::from(r#"<svg width="100%" height="100%">"#);
    for pin in pins {
        svg += &format!(
            r#"<path d="{PIN}" data-kind="{}" transform="translate({} {})"/>"#,
            pin.kind, pin.x, pin.y
        );
    }
    svg + "</svg>"
}

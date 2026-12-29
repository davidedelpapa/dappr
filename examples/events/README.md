# Events: pins on a map

Pin cafés and libraries on a small town map with the mouse, take them back
with the keyboard, and watch the counts and the table follow.

**[Try it live](https://dappr.dev/examples/events/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Pins on a map: a street map with four orange café pins and three blue library pins, beside the counts (4 cafés, 3 libraries) and a table of each pin's kind and position" src="screenshot-light.png">
</picture>

Click to pin a café, Shift+click to pin a library, right-click a pin to
remove it. With the map focused, Backspace or Ctrl+Z (⌘Z on a Mac) takes
back the last pin, and Escape removes them all.

## What it shows

- `add_event_listener` on any component, here the map: one listener for the mouse, one for the keyboard.
- What each listener reads from the `Event` it gets, with no cast: where the pointer was, measured from the map's corner (`x`, `y`); which button (`button`, a `MouseButton`); which keys were held (`shift`, `ctrl`, `meta`); which key was pressed (`key`).
- `prevent_default()`: the browser's menu stays shut on a right-click, and Backspace and Ctrl+Z are left to the map.
- `tabindex` lets the map take the keyboard focus when clicked, so its keys work.
- The pins are a `Signal<Vec<Pin>>`: the drawing (`dapp.svg`), the counts (`metric`) and the table follow it.
- The look lives in a stylesheet, [`src/map.css`](src/map.css), loaded with `style_file!`: the streets, the river and the park are CSS gradients, and the pins get their colour from their `data-kind`. The Rust code only says where each pin is.

## The heart of it

From [`src/lib.rs`](src/lib.rs). The mouse:

```rust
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
```

And the keyboard:

```rust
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
```

## Run it

From the repository root:

```bash
just example-events
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Buttons](../button/) · [Component lifecycle](../lifecycle/) · [All examples](../)

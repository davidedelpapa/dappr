# Component lifecycle

Adding and removing components while the app runs, with nothing left behind.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Component lifecycle: &quot;Post notification&quot; and &quot;Clear all&quot; buttons above three notification chips, one of four already dismissed" src="screenshot-light.png">
</picture>

## What it shows

- Scoped styles: `style!` generates the class names and the CSS for the notification chips.
- Components built after startup, from inside a click handler, into a container the handler keeps a clone of: another handle to the same container. `clone!(count, board => move || ..)` gives the handler its clones.
- A button whose label follows a Signal: `live!` writes the label from a template, and `bind_text` puts it on the button.
- `unmount()` takes a notification off the page and ends everything tied to it: its click listener, its link to the `count` Signal, and the Signal derived for its label. `clear()` does the same for a whole container.
- You never manage those subscriptions yourself: they last exactly as long as the component is on the page.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
board.with(|board| {
    // Each notification is a small container holding a button.
    let chip = board.container();
    // A signal derived only for this label: live! fills in `number` once
    // and follows `count` while the notification is shown, and the signal
    // is freed with it.
    let label = live!(
        "Notification #{number} \u{b7} {} active \u{2014} click to dismiss",
        count
    );
    let button = chip.button("");
    button.add_class(notification::chip);
    // The label shows the current text at once, then follows it.
    button.bind_text(label);

    // Clicking removes the whole notification. `unmount` ends its listener
    // and its link to `count` as well.
    button.pressed(clone!(count => move || {
        chip.unmount();
        count.update(|count| *count = count.saturating_sub(1));
    }));
});
```

## Run it

From the repository root:

```bash
just example-lifecycle
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Events: pins on a map](../events/) · [Layout](../layout/) · [All examples](../)

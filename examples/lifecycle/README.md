# Component lifecycle

Adding and removing components while the app runs, with nothing left behind.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Component lifecycle: &quot;Post notification&quot; and &quot;Clear all&quot; buttons above three notification chips, one of four already dismissed" src="screenshot-light.png">
</picture>

## What it shows

- Scoped styles: `style!` generates the class names and the CSS for the notification chips.
- Components built after startup, from inside a click handler, into a container you keep.
- `unmount()` takes a notification off the page and ends everything tied to it: its click listener, its link to the `count` Signal, and the Signal derived for its label. `clear()` does the same for a whole container.
- You never manage those subscriptions yourself: they last exactly as long as the component is on the page.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
board_for_post.with(|board| {
    // Each notification is a small container holding a button.
    let chip = board.container();
    let active = count_for_post.clone();
    // A signal derived only for this label: it follows `count` while the
    // notification is shown, and is freed with it.
    let label = active.map(move |active| {
        format!(
            "Notification #{number} \u{b7} {active} active \u{2014} click to dismiss"
        )
    });
    let button = chip.button("");
    button.add_class(notification::chip);
    // The label shows the current text at once, then follows it.
    button.bind_text(label);

    // Clicking removes the whole notification. `unmount` ends its listener
    // and its link to `count` as well.
    let count_for_dismiss = count_for_post.clone();
    button.pressed(move || {
        chip.unmount();
        count_for_dismiss.set(count_for_dismiss.get().saturating_sub(1));
    });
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

Next: [Layout](../layout/) · [Buttons](../button/) · [All examples](../)

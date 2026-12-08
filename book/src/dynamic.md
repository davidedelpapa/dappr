# Pages that change while the app runs

Most apps build their page once and let Signals do the rest. Sometimes you
need more: add a result each time a button is pressed, rebuild a section when a
choice changes, remove an item the user dismisses. This chapter shows how —
and why you never have to clean up after yourself.

## Adding from a callback

A callback runs after the app function has returned, so it cannot borrow its
`dapp`, and what it added to the page would land at the very bottom anyway.
Give it a container, made where its additions should appear:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let history = dapp.container();
let guess = dapp.number("Your guess", 50.0).value();

dapp.button("Guess").pressed(move || {
    let g = guess.get();
    let verdict = if g < 42.0 { "too low" } else if g > 42.0 { "too high" } else { "right!" };
    history.text(format!("{g}: {verdict}"));
});
# }
```

The callback takes the container with it (`move`). To keep using it outside
too, give the callback a clone: as with a Signal, a clone of a component is
another handle to the same thing, not a copy. Inside a callback, `with` makes
`text!` write to the container:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let log = dapp.container();
let log_for_button = log.clone(); // the same container
dapp.button("Log").pressed(move || {
    log_for_button.with(|_| text!("Pressed."));
});
log.add_class("log"); // still usable here
# }
```

## Rebuilding a section: `clear`, then fill

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let orders = DTable::from_csv("region,units\nNorth,3\nSouth,5\nNorth,8").unwrap();
let region = dapp.select("Region", &["North", "South"]);
let details = dapp.container();

let show = move |region: &str| {
    details.clear();
    details.with(|d| {
        subheader!("Orders from {region}");
        d.table(orders.filter(|row| row.text("region") == Some(region)));
    });
};
show(region.get());
region.value().subscribe(move |r| show(r)).detach();
# }
```

For a table this is overkill — `dapp.table(signal)` redraws on its own — but
the pattern works for any mix of components whose *structure* depends on a
choice.

## Removing: `unmount`

Any component can remove itself, even from inside its own click handler:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let board = dapp.container();

dapp.button("Post a note").pressed(move || {
    let note = board.card();
    note.text("A note. Click the button to dismiss it.");
    let dismiss = note.button("Dismiss");
    dismiss.pressed(move || note.unmount());
});
# }
```

## You do not clean up: lifetimes

A component that follows a Signal is listening to it. What happens to that
listening when the component goes away?

**It ends.** What a component needs in order to stay live — its link to a
Signal, its event listeners, Signals derived just for it with `map`, `zip` or
`computed!` — lasts exactly as long as the component is on the page:

- `unmount()` and `clear()` end it at once, for everything inside too;
- if other code removes the element, Dappr notices a moment later;
- an element that is only *moved* keeps everything.

So a section can be rebuilt a thousand times from the same long-lived Signals
and nothing piles up: each rebuild's listeners go with the components that
needed them.

You can watch it happen with `subscriber_count`, which is what Dappr's own
tests do:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let price = Signal::new(2.0);
let shown = dapp.text(live!("Price: {}", price.map(|p| p * 1.2)));
assert_eq!(price.subscriber_count(), 1);

shown.unmount();
assert_eq!(price.subscriber_count(), 0);   // the derived Signal went too
# }
```

Two things to know:

- **A handle you keep still counts.** If you hold a component's struct
  (`let view = dapp.table(..)`), or a clone of it, after unmounting it, the
  Signals behind it stay alive until you drop every handle.
- **A `Subscription` you hold is yours.** `subscribe` returns one; it ends when
  you drop it, or never if you `.detach()` it. Prefer derived Signals passed to
  components, which clean up after themselves.

The `lifecycle` example in the repository builds an app around this.

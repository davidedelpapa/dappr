# Pages that change while the app runs

Most apps build their page once and let Signals do the rest. Sometimes you
need more: add a result each time a button is pressed, rebuild a section when a
choice changes, remove an item the user dismisses. This chapter shows how —
and why you never have to clean up after yourself.

## Adding from a callback

A callback runs after `dapp!` has finished, so it cannot use the block's
`dapp`. Keep a container, and add to it:

```rust
# use dappr::prelude::*;
# use std::rc::Rc;
# fn demo(dapp: &Dapp) {
let history = Rc::new(dapp.container());
let guess = dapp.number("Your guess", 50.0).value();

let history_for_button = Rc::clone(&history);
dapp.button("Guess").pressed(move || {
    let g = guess.get();
    let verdict = if g < 42.0 { "too low" } else if g > 42.0 { "too high" } else { "right!" };
    history_for_button.p_static(&format!("{g}: {verdict}"));
});
# }
```

Containers are not `Clone`, hence the `Rc`. Inside a callback, `with` makes
`text!` write to the container:

```rust
# use dappr::prelude::*;
# use std::rc::Rc;
# fn demo(dapp: &Dapp) {
let log = Rc::new(dapp.container());
let log_for_button = Rc::clone(&log);
dapp.button("Log").pressed(move || {
    log_for_button.with(|_| text!("Pressed."));
});
# }
```

## Rebuilding a section: `clear`, then fill

```rust
# use dappr::prelude::*;
# use std::rc::Rc;
# fn demo(dapp: &Dapp) {
let orders = DTable::from_csv("region,units\nNorth,3\nSouth,5\nNorth,8").unwrap();
let region = dapp.select("Region", &["North", "South"]);
let details = Rc::new(dapp.container());

let show = {
    let details = Rc::clone(&details);
    move |region: &str| {
        details.clear();
        details.with(|d| {
            text!(&format!("Orders from {region}"), _h4);
            d.table(orders.filter(|row| row.text("region") == Some(region)));
        });
    }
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
# use std::rc::Rc;
# fn demo(dapp: &Dapp) {
let board = Rc::new(dapp.container());
let board_for_post = Rc::clone(&board);

dapp.button("Post a note").pressed(move || {
    let note = board_for_post.card();
    note.p_static("A note. Click the button to dismiss it.");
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
let shown = dapp.p("Price: {}", price.map(|p| p * 1.2), Some("Price: 2.4"));
assert_eq!(price.subscriber_count(), 1);

shown.unmount();
assert_eq!(price.subscriber_count(), 0);   // the derived Signal went too
# }
```

Two things to know:

- **A handle you keep still counts.** If you hold a component's struct
  (`let view = dapp.table(..)`) after unmounting it, the Signals behind it stay
  alive until you drop it too.
- **A `Subscription` you hold is yours.** `subscribe` returns one; it ends when
  you drop it, or never if you `.detach()` it. Prefer derived Signals passed to
  components, which clean up after themselves.

The `lifecycle` example in the repository builds an app around this.

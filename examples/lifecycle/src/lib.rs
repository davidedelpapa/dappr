//! # Component lifecycle example
//!
//! Most apps build their page once. This one keeps adding and removing
//! components while it runs, which shows three things:
//!
//! 1. **Scoped styles**: `style!` below generates a `notification` module
//!    holding the scoped class name (`notification::chip ==
//!    "notification-chip"`) and the matching CSS (`notification::CSS`).
//!    `dapp.style(notification::CSS)` adds that CSS to the page.
//!
//! 2. **Building components after startup**: new components are created
//!    from inside a button's click handler, in a container the handler
//!    keeps a handle to (see the comment on `post_button.pressed`).
//!
//! 3. **Removing components**: clicking a notification calls `unmount()`
//!    on it. That takes it off the page *and* ends everything that was
//!    tied to it: its click listener, its link to the `count` signal, and
//!    the signal derived just for its label. Nothing is left behind,
//!    however many notifications come and go. "Clear all" does the same
//!    for a whole container with `clear()`.
//!
//! You never manage those subscriptions yourself: they last exactly as
//! long as the component is on the page.

use dappr::prelude::*;

// Generates `notification::chip` (the class name) and `notification::CSS`
// (the CSS below, with `.chip` rewritten to `.notification-chip`).
style!(
    "notification",
    r#"
    .chip {
    display: inline-block;
    margin: 0.25rem 0.25rem 0.25rem 0;
    padding: 0.5rem 1rem;
    border-radius: 999px;
    background: var(--pico-primary-background, #4b6bfb);
color: white;
cursor: pointer;
border: none;
}
"#
);

#[dappr::main]
fn app(dapp: &Dapp) {
    dapp.style(notification::CSS);
    dapp.title("Component lifecycle");
    dapp.text(
        "Click \"Post notification\" a few times, then click a notification \
to dismiss it. Each dismiss really removes the element and its \
listener -- it isn't just hidden.",
    );

    let count = Signal::new(0usize);
    text!("Active notifications: {}", count);

    let post_button = dapp.button("Post notification");
    let clear_button = dapp.button("Clear all");
    // Notifications go in their own container, so they can be cleared
    // together.
    let board = dapp.container();

    // The closure below runs on every click, long after this block has
    // ended, so it keeps handles of its own: `clone!` gives it a clone of
    // `count`, the same Signal, and of `board`, the same container.
    // `board.with(..)` makes the board the current container, so inside
    // it `text!` and `container()` add to the board.
    // The button counts its own presses, which numbers the notifications.
    let posted = post_button.clicks();
    post_button.pressed(clone!(count, board => move || {
        // The count has already gone up for this press.
        let number = posted.get();
        count.update(|count| *count += 1);

        board.with(|board| {
            // Each notification is a small container holding a button.
            let chip = board.container();
            // A signal derived only for this label: live! fills in
            // `number` once and follows `count` while the notification
            // is shown, and the signal is freed with it.
            // "#4 · 3 active", not "#4 of 3": once one is dismissed, the
            // numbers no longer count the same thing.
            let label = live!(
                "Notification #{number} \u{b7} {} active \u{2014} click to dismiss",
                count
            );
            let button = chip.button("");
            button.add_class(notification::chip);
            // The label shows the current text at once, then follows it.
            button.bind_text(label);

            // Clicking removes the whole notification. `unmount` ends
            // its listener and its link to `count` as well -- and it is
            // fine to do that from inside the very click being handled.
            button.pressed(clone!(count => move || {
                chip.unmount();
                count.update(|count| *count = count.saturating_sub(1));
            }));
        });
    }));

    clear_button.pressed(move || {
        board.clear();
        count.set(0);
    });
}

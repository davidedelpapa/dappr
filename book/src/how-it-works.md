# How a Dappr app works

Three ideas carry the whole of Dappr. Once they click, the rest of the book is
a catalogue.

## 1. The page is written top to bottom

Inside `dapp!`, each call adds something to the page, below what came before:

```rust
# use dappr::prelude::*;
# fn demo() {
dapp!(dapp, {
    dapp.header("First");
    dapp.text("Then this.");
    dapp.button("And a button");
});
# }
```

`dapp!(dapp, { ... })` gives you `dapp`, the page, for the length of the
block. You can call it anything: `dapp!(page, { page.header("…"); })`.

## 2. Values that change are Signals

An input does not hand you a value, it hands you a **`Signal`**: a value that
can change, and that tells whoever is listening when it does.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let age = dapp.number("Your age", 30.0);   // a field on the page
let age: Signal<f64> = age.value();        // its value, as a Signal

// Anything given a Signal follows it. live! writes text from a template,
// filling each {} with the next Signal, and keeps it up to date.
dapp.text(live!("You are {} years old.", age));

// Signals can be derived from other Signals.
let in_ten_years = age.map(|age| age + 10.0);
dapp.text(live!("In ten years: {}", in_ten_years));
# }
```

There is no "re-run the script" step as in Streamlit. Only the parts of the
page that depend on a Signal update when it changes.

## 3. Components take either a value or a Signal

Most components accept a fixed value *or* a Signal of it:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, notes: Signal<String>) {
dapp.markdown("**Fixed** text");     // shown once
dapp.markdown(notes);                // follows the signal
# }
```

The same goes for tables and charts: give them a `DTable` and they show it,
give them a `Signal<DTable>` and they redraw when it changes. A whole data app
is usually: inputs, a few derived signals, and components showing them.

## Where things go: the page, or a container

`dapp` is the page. Layout methods return a `Container`, which has every method
the page has, so you fill it the same way:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let sidebar = dapp.sidebar();
sidebar.subheader("Settings");

let [left, right] = dapp.columns();
left.text("On the left");
right.text("On the right");
# }
```

## `text!` and the other text macros

Each kind of text has a macro, `title!`, `text!` and the others, that adds it
without naming the page, which keeps short apps short:

```rust
# use dappr::prelude::*;
# fn demo() {
dapp!(dapp, {
    title!("Report");
    text!("A paragraph.");
});
# }
```

They write to the page, or to the container of an enclosing
[`with` block](layout.md#filling-a-container-with-a-with-block). The next
chapter covers them in full.

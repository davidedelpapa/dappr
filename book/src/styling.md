# Styling

## The look you get for free

Dappr apps are styled by [Pico CSS](https://picocss.com), which is built into
the crate and added to the page when the app starts. There is nothing to link
or install. The page follows the visitor's light or dark setting, or the
one you pick (see [Light and dark](#light-and-dark)).

Pico styles plain HTML elements, and offers a few classes you can add with
`add_class`:

| Class | On | Does |
|---|---|---|
| `secondary`, `contrast`, `outline` | buttons | other button styles |
| `secondary` | text | muted colour |
| `striped` | tables | stripes (Dappr's tables have them already) |

And a few attributes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let saving = dapp.text("Saving");
saving.set_attribute("aria-busy", "true");          // a spinner

let hint = dapp.text("Hover me");
hint.set_attribute("data-tooltip", "A tooltip");    // a tooltip on hover

let cancel = dapp.button("Cancel");
cancel.add_class("outline");
# }
```

## Light and dark

The page follows the viewer's system setting, light or dark, and everything
Dappr draws changes with it: text, inputs, tables, notices and its own
charts. The viewer can turn it with the button in the
[nav bar](layout.md#the-nav-bar), which every app has; their choice is kept
in the browser for their next visit. Three methods take it from there:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
// A labelled switch for the viewer, anywhere on the page, kept like the
// nav bar's button (the two always agree)
dapp.sidebar().theme_switch("Dark mode");

// Or the app decides: Theme::Light, Theme::Dark, or Theme::System (the default)
dapp.set_theme(Theme::Dark);

// true while the page is dark, for drawing in colours of your own
let dark = dapp.dark_mode();
dapp.text(dark.map(|dark| if *dark { "Dark" } else { "Light" }));
# }
```

- **`theme_switch(label)`** starts from the theme the page shows, and
  follows the system setting until the viewer uses it. Its value, a
  `Field<bool>`, is `true` while the page is dark. Most apps need only the
  nav bar's button; the switch is for one with its bar hidden, or a
  settings panel.
- **`set_theme`** takes a `Theme`, or a Signal of one to follow. `Theme`
  reads as "System", "Light" and "Dark", so it can be the options of a
  `select` or a `radio`:
  `dapp.set_theme(dapp.radio("Theme", &[Theme::System, Theme::Light, Theme::Dark]).value())`.
  The theme is the whole page's, whichever container you call it on, and
  the latest call, or the viewer's button or switch, wins. An app that sets
  one theme for good can hide the button:
  `dapp.nav().theme_button().visible(false)`.
- **`dark_mode()`** is a `Signal<bool>` that changes with the system
  setting, `set_theme`, the button and the switch. Dappr's own components don't need
  it; it is for drawings from other crates, which use colours of their own
  (see [Bring your own drawing](drawing.md#light-and-dark)).

Your own CSS follows the theme too when it uses Pico's variables, as below.

## Your own CSS: `style!`

`style!` declares CSS at the top level of your crate. Every class in it is
**scoped**: given a prefix, so it cannot clash with anyone else's.

```rust
# use dappr::prelude::*;
style!("badge", r#"
    .pill {
        display: inline-block;
        padding: 0 0.6rem;
        border-radius: 999px;
        background: var(--pico-primary-background);
        color: var(--pico-primary-inverse);
    }
"#);

# fn demo(dapp: &Dapp) {
// Add the CSS to the page once…
dapp.style(badge::CSS);

// …and use the generated class names.
let new = dapp.text("New");
new.add_class(badge::pill);      // the class is really "badge-pill"
# }
```

`style!("badge", ...)` generates a module `badge` with:

- one constant per class: `badge::pill == "badge-pill"`;
- `badge::CSS`: the CSS, with every class renamed to match.

A constant's name is the class's, with `-` turned into `_`: `.top-pick`
gives `badge::top_pick`. A class named like a Rust keyword gets a raw name,
`.box` gives `badge::r#box`, except `self`, `Self`, `super` and `crate`, which
get an underscore after them: `badge::self_`.

Calling `dapp.style` again with the same CSS does nothing, so it is safe in
code that runs many times.

The scope must be a valid Rust name (`my_app`, not `my-app`). A CSS mistake is
a compile error that points at the macro.

Pico's variables (`--pico-primary`, `--pico-spacing`, …) work in your CSS, so
your styles follow light and dark mode with the rest of the page.

### CSS in its own file: `style_file!`

```rust,ignore
style_file!("card", "src/card.css");   // path relative to Cargo.toml
```

It generates the same module from the file. Edit the file and the next build
picks it up.

## Changing Pico's own variables

Pico is driven by CSS variables. Override them with `dapp.style`:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.style(":root { --pico-primary: #8e44ad; --pico-border-radius: 0; }");
# }
```

Your CSS is added after Pico's, so it wins.

## Classes from Pico by name

`dappr::PICO_STYLE` has a constant for each Pico class
(`dappr::PICO_STYLE::container == "container"`), if you prefer constants to
strings.

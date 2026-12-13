# Styling

## The look you get for free

Dappr apps are styled by [Pico CSS](https://picocss.com), which is built into
the crate and added to the page when the app starts. There is nothing to link
or install. The page follows the visitor's light or dark setting.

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

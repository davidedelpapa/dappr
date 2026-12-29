# What stays the same

An app that builds with Dappr 0.1.0 builds with every later 0.1.x. Those
releases bring new things and fixes; they don't take anything away, so
`cargo update` is safe.

A change that would break apps waits for 0.2.0. Cargo doesn't move an app there
by itself: you change the version in `Cargo.toml` when you are ready, and the
[changelog](https://github.com/davidedelpapa/dappr/blob/main/CHANGELOG.md)
lists each breaking change with what to write instead.

## What this covers

- Every function, type, trait and macro in the documentation: its name, what it
  takes and what it gives back.
- The [Cargo features](features.md) and what each one turns on.
- The page's own hooks: `<main id="dapp">`, and the ids in `SIDEBAR_ID` and
  `FOOTER_ID`.

If something gets a better replacement in the meantime, the old one still works
and the compiler suggests the new one.

## What can change

- **How things look.** Colours, spacing, how a chart is drawn, the HTML inside a
  component and the classes whose names start with `dappr-`. To style a
  component, [give it a class of your own](styling.md) instead of relying on
  those.
- **What Dappr writes by itself**, such as error messages and the note under a
  long table.
- **Enums that can grow.** `Cell`, `DataError`, `Format`, `PageWidth`, `Period`,
  `Sanitize` and `Theme` can gain variants, so the compiler asks for a `_ =>`
  arm when you match on one:

  ```rust
  use dappr::prelude::*;

  fn describe(cell: &Cell) -> String {
      match cell {
          Cell::Null => "missing".to_string(),
          Cell::Number(value) => format!("{value:.1}"),
          other => other.to_string(),
      }
  }
  assert_eq!(describe(&Cell::from(2)), "2.0");
  ```

- **The oldest Rust that works**, 1.85 today. The changelog says when it moves.

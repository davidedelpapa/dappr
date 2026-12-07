# Introduction

**Dappr** is for Rust what [Streamlit](https://streamlit.io) is for Python: a
way to turn a few lines of code into an interactive data app.

You describe the page from top to bottom. Widgets hand you their values as
they change. Tables, charts and text follow those values on their own. There
is no HTML to write, no state to wire by hand, no server: the app compiles to
WebAssembly and runs entirely in the browser.

```rust
# use dappr::prelude::*;
# use wasm_bindgen::prelude::*;
#[wasm_bindgen(start)]
pub fn run() {
    dapp!(dapp, {
        text!("Hello Dappr!", _title);
        let name = dapp.text_input("What's your name?");
        dapp.p("Hello, {}!", name.value(), Some("Hello, stranger!"));
    });
}
```

That is a complete app. Type in the box, and the greeting follows.

## What you get

- **Inputs** that hand you typed values: numbers as `f64`, checkboxes as
  `bool`, a dropdown as the option you picked.
- **Layout**: a sidebar, columns, cards and collapsible sections.
- **Data**: a small table type, `DTable`, that loads CSV and JSON, filters,
  sorts and sums.
- **Charts**: line, area, bar, scatter and histogram, plus headline figures.
- **Text**: Markdown and LaTeX, safe to use with text from anywhere.
- **A look out of the box**: [Pico CSS](https://picocss.com) is built in, in
  light and dark.

## How to read this book

The chapters build on each other, but each one stands on its own as a
reference for one part of Dappr. Every code example in this book is compiled,
and run where it can be, by Dappr's test suite, so it stays in step with the
crate.

Most examples are *fragments*: they show what goes inside the `dapp!` block
of an app like the one above. Lines that are the same in every app are hidden;
the eye icon at the top right of a code block shows them.

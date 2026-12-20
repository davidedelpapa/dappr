//! Procedural macros for Dappr: [`macro@main`], which makes a function the
//! app's entry point, and [`style!`] and [`style_file!`], which turn a block
//! of CSS into scoped class names and matching CSS at compile time.
//!
//! Use them through `dappr`, which re-exports them: an app depends on `dappr`
//! alone. This crate also holds the CSS work the macros do (parsing,
//! scoping and minifying, with lightningcss) and the stylesheets Dappr
//! ships, Pico CSS among them. They live here because the macros need them
//! while the app compiles, and a macro crate can export nothing but macros.
mod css;
mod entry;
mod styles;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use styles::{style_file_impl, style_impl};

/// Makes a function the app: the browser runs it when the page loads, with
/// the page to fill.
///
/// ```ignore
/// use dappr::prelude::*;
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) {
///     title!("Hello Dappr!");
///     let name = dapp.text_input("What's your name?");
///     text!("Hello, {}!", name.value());
/// }
/// ```
///
/// The function takes the page, `&Dapp`, and returns nothing or a
/// `Result<(), E>` whose error implements `Display`. Return a `Result` to
/// use `?`: an `Err` is shown on the page as an error notice (what
/// `dapp.error` shows), below what the app had built when it stopped.
///
/// ```ignore
/// use dappr::prelude::*;
///
/// #[dappr::main]
/// fn app(dapp: &Dapp) -> Result<(), DataError> {
///     title!("Orders");
///     let orders = DTable::from_csv(include_str!("../orders.csv"))?;
///     dapp.table(orders);
///     Ok(())
/// }
/// ```
///
/// The error is written with `{:#}`, so an `anyhow::Error` shows its whole
/// chain of causes, not only the outermost one.
///
/// Before the function runs, the attribute sets a panic hook: a panic, then
/// or later in a callback, is written to the browser's console with its
/// message and place, and shown at the end of the page as an error notice.
///
/// The function can have any name; it stays an ordinary function. The
/// attribute adds a second one that the browser starts (a
/// `#[wasm_bindgen(start)]` function), so the app's crate needs no
/// `wasm-bindgen` dependency of its own. Use it once per app, in a library
/// crate (`crate-type = ["cdylib", "rlib"]`).
#[proc_macro_attribute]
pub fn main(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    entry::main_impl(attr.into(), item.into()).into()
}

/// Like [`style!`], but reads the CSS from a file.
///
/// The path is relative to the crate's `Cargo.toml`:
/// `style_file!("card", "src/card.css")`. Cargo watches the file: editing
/// only the CSS rebuilds the app.
#[proc_macro]
pub fn style_file(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = TokenStream2::from(input);
    let output = style_file_impl(input, false);
    // Wrap it with #[doc(hidden)] to aoid the generated module appearing in the docs
    let wrapped_output = quote! {
        #[doc(hidden)]
        #output
    };
    proc_macro::TokenStream::from(wrapped_output)
}
// Internal use only.
#[doc(hidden)]
#[proc_macro]
pub fn sys_style_file(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = TokenStream2::from(input);
    let output = style_file_impl(input, true);
    // Wrap it with #[doc(hidden)] to aoid the generated module appearing in the docs
    let wrapped_output = quote! {
        #[doc(hidden)]
        #output
    };
    proc_macro::TokenStream::from(wrapped_output)
}

/// Defines a block of CSS scoped to this app, and generates a module to use it.
///
/// `style!("card", ".title { color: red; }")` generates:
///
/// ```ignore
/// pub mod card {
///     pub const title: &str = "card-title"; // one per class in the CSS
///     pub const CSS: &str = ".card-title{color:red}"; // the scoped CSS
/// }
/// ```
///
/// Every class is prefixed with the scope name, both in the constant and in
/// the CSS, so two scopes can reuse a class name without clashing. Add the
/// CSS to the page once with `dapp.style(card::CSS)`, then apply classes with
/// `component.add_class(card::title)`.
///
/// A constant's name is the class's with `-` turned into `_` (`.top-pick`
/// gives `card::top_pick`). A class named like a Rust keyword gets a raw name
/// (`.box` gives `card::r#box`), except `self`, `Self`, `super` and `crate`,
/// which get an underscore after them (`card::self_`).
#[proc_macro]
pub fn style(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = TokenStream2::from(input);
    let output = style_impl(input);
    // Wrap it with #[doc(hidden)] to aoid the generated module appearing in the docs
    let wrapped_output = quote! {
        #[doc(hidden)]
        #output
    };
    proc_macro::TokenStream::from(wrapped_output)
}

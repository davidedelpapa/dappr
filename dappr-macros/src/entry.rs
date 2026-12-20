//! `#[dappr::main]`: turns a function that builds the page into the app's
//! entry point.
use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{FnArg, ItemFn, ReturnType, Type};

const SHAPE: &str = "write it as `fn app(dapp: &Dapp)`, returning nothing or a `Result<(), E>`";

pub(crate) fn main_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
    if !attr.is_empty() {
        let message = error(attr.span(), "`#[dappr::main]` takes no arguments");
        return quote! { #message #item };
    }
    let func: ItemFn = match syn::parse2(item.clone()) {
        Ok(func) => func,
        Err(_) => {
            let message = error(
                Span::call_site(),
                &format!("`#[dappr::main]` goes on a function: {SHAPE}"),
            );
            return quote! { #message #item };
        }
    };
    if let Err(message) = check(&func) {
        // The function stays, so its body is still checked, and what it
        // uses does not show up as unused.
        return quote! { #message #func };
    }

    let name = &func.sig.ident;
    // Errors about the parameter or the return type point at them, not at
    // the attribute.
    let call_span = match &func.sig.output {
        ReturnType::Type(_, ty) => ty.span(),
        ReturnType::Default => func.sig.inputs.span(),
    };
    let call = quote_spanned! {call_span=> ::dappr::__private::start(#name) };
    quote! {
        #func

        #[doc(hidden)]
        #[::dappr::__private::wasm_bindgen::prelude::wasm_bindgen(
            start,
            wasm_bindgen = ::dappr::__private::wasm_bindgen
        )]
        pub fn __dappr_main() {
            #call;
        }
    }
}

/// The shapes the attribute rejects before the type checker sees them, each
/// with a message that says what to write instead.
fn check(func: &ItemFn) -> Result<(), TokenStream> {
    let sig = &func.sig;
    if let Some(token) = &sig.asyncness {
        return Err(error(
            token.span(),
            "the app function cannot be `async`: `fetch_table` and `fetch_text` load in the \
             background and give a Signal to follow",
        ));
    }
    if !sig.generics.params.is_empty() || sig.generics.where_clause.is_some() {
        return Err(error(
            sig.generics.span(),
            &format!("the app function cannot be generic: {SHAPE}"),
        ));
    }
    if let Some(variadic) = &sig.variadic {
        return Err(error(
            variadic.span(),
            &format!("unexpected `...`: {SHAPE}"),
        ));
    }
    match sig.inputs.len() {
        1 => {}
        0 => {
            return Err(error(
                sig.paren_token.span.join(),
                &format!("the app function takes the page as its one parameter: {SHAPE}"),
            ));
        }
        _ => {
            return Err(error(
                sig.inputs.span(),
                &format!("the app function takes one parameter, the page: {SHAPE}"),
            ));
        }
    }
    match sig.inputs.first() {
        Some(FnArg::Receiver(receiver)) => {
            return Err(error(
                receiver.span(),
                &format!("the app function cannot be a method: {SHAPE}"),
            ));
        }
        Some(FnArg::Typed(param)) if !matches!(*param.ty, Type::Reference(_)) => {
            return Err(error(
                param.ty.span(),
                "the app function borrows the page: write `dapp: &Dapp`",
            ));
        }
        _ => {}
    }
    Ok(())
}

fn error(span: Span, message: &str) -> TokenStream {
    syn::Error::new(span, message).to_compile_error()
}

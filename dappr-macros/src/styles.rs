//! `style!` and `style_file!` -- generate scoped Rust class-name constants,
//! plus the matching scoped CSS, from a block of CSS.
//!
//! These macros are pure: they parse CSS and emit constants, and never write
//! to the filesystem. For `style!("card", ".title { .. }")` the output is a
//! module `card` holding one `pub const` per class (`card::title ==
//! "card-title"`) and `card::CSS`, the same CSS with every class selector
//! renamed the same way (`.card-title{..}`). Both come from
//! [`crate::css`], so the names and the selectors cannot drift apart. The
//! app adds the CSS to the page at runtime with `dapp.style(card::CSS)`.

use crate::css::{dappr_css, extract_class_names, minify_css, pico_css, scope_css};
use proc_macro2::TokenStream as TokenStream2;
use proc_macro2::{Ident, Span};
use quote::quote;
use std::path::Path;
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::{self, Expr, ExprLit, Lit, Token, parse2, punctuated::Punctuated};

#[doc(hidden)]
struct Args {
    values: Punctuated<Expr, Token![,]>,
}
impl Parse for Args {
    #[doc(hidden)]
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Args {
            values: Punctuated::parse_terminated(input)?,
        })
    }
}

/// Builds the module a style macro expands to.
///
/// `css` is emitted as the module's `CSS` constant. With `scoped`, constant
/// values are `{scope}-{class}` (matching what [`scope_css`] did to `css`);
/// without it they are the bare class names, which is what the vendored
/// library stylesheet (Pico) needs, since its selectors are left untouched.
#[doc(hidden)]
fn generate_style_module(
    scope: String,
    class_names: Vec<String>,
    css: &str,
    scoped: bool,
) -> proc_macro2::TokenStream {
    let class_constants = class_names.iter().map(|class_name| {
        let ident = class_ident(class_name);
        let value = if scoped {
            format!("{}-{}", scope, class_name)
        } else {
            class_name.clone()
        };

        quote! {
            pub const #ident: &str = #value;
        }
    });

    let scope_ident = Ident::new(scope.as_str(), Span::call_site());

    quote! {
        #[allow(non_snake_case, non_upper_case_globals, dead_code)]
        pub mod #scope_ident {
            #(#class_constants)*
            /// The CSS for this scope, ready for `Dapp::style`.
            pub const CSS: &str = #css;
        }
    }
}

/// The name of the constant for a class: `card-title` gives `card_title`.
/// A class named like a Rust keyword gets a raw identifier (`.box` gives
/// `r#box`), except the few keywords that cannot be raw, which get a
/// trailing underscore (`.self` gives `self_`).
fn class_ident(class_name: &str) -> Ident {
    let name = class_name.replace('-', "_");
    if syn::parse_str::<Ident>(&name).is_ok() {
        Ident::new(&name, Span::call_site())
    } else if matches!(name.as_str(), "self" | "Self" | "super" | "crate") {
        Ident::new(&format!("{name}_"), Span::call_site())
    } else {
        Ident::new_raw(&name, Span::call_site())
    }
}

/// Shared tail of both macros: extract the class names, scope the CSS
/// (unless it is the library stylesheet), and build the module.
#[doc(hidden)]
fn expand_style(
    scope: String,
    source: &Path,
    css: &str,
    scoped: bool,
) -> Result<proc_macro2::TokenStream, String> {
    let class_names = extract_class_names(&scope, source, css).map_err(|e| e.to_string())?;
    let out_css = if scoped {
        scope_css(&scope, source, css).map_err(|e| e.to_string())?
    } else {
        css.to_string()
    };
    Ok(generate_style_module(scope, class_names, &out_css, scoped))
}

/// Parses the two-string-literal argument shape shared by `style!` and
/// `style_file!`. Returns a `syn::Error` (rather than panicking) on
/// misuse, so callers can turn it into a proper `compile_error!` pointing
/// at the macro invocation, instead of a raw proc-macro panic.
#[doc(hidden)]
fn parse_two_str_args(input: TokenStream2, usage: &str) -> syn::Result<(syn::LitStr, syn::LitStr)> {
    let call_site = input.span();
    let args = parse2::<Args>(input)?;
    let args_vec: Vec<_> = args.values.into_iter().collect();

    match <[Expr; 2]>::try_from(args_vec) {
        Ok(
            [
                Expr::Lit(ExprLit {
                    lit: Lit::Str(a), ..
                }),
                Expr::Lit(ExprLit {
                    lit: Lit::Str(b), ..
                }),
            ],
        ) => Ok((a, b)),
        Ok([a, b]) => Err(syn::Error::new(
            a.span().join(b.span()).unwrap_or_else(|| a.span()),
            usage,
        )),
        Err(_) => Err(syn::Error::new(call_site, usage)),
    }
}

/// Validates that a scope name will actually work as the Rust module name
/// `generate_style_module` turns it into (`pub mod #scope { ... }`).
///
/// Without this check, a scope like `"my-app"` -- a very plausible real
/// choice, hyphens are everywhere in crate/package naming -- would reach
/// `Ident::new(scope, ...)` and panic outright with a raw, confusing
/// proc-macro panic instead of a clean diagnostic pointing at the `style!`
/// call. (Class *names* already get their hyphens sanitized to underscores
/// before becoming identifiers; the scope name itself never got the same
/// treatment.)
#[doc(hidden)]
fn validate_scope(scope_lit: &syn::LitStr) -> syn::Result<String> {
    let scope = scope_lit.value();
    if syn::parse_str::<Ident>(&scope).is_err() {
        return Err(syn::Error::new(
            scope_lit.span(),
            format!(
                "style!/style_file!: scope '{scope}' can't be used as a Rust identifier \
                 (it becomes a module name: `pub mod {scope} {{ ... }}`). Hyphens in \
                 particular aren't allowed -- try an underscore instead, e.g. '{}'.",
                scope.replace('-', "_")
            ),
        ));
    }
    Ok(scope)
}

#[doc(hidden)]
pub fn style_file_impl(input: TokenStream2, is_library_style: bool) -> TokenStream2 {
    let (scope_lit, path_lit) = match parse_two_str_args(
        input,
        "style_file! expects two string literals: a scope name and a file path, \
         e.g. style_file!(\"button\", \"src/components/button.css\")",
    ) {
        Ok(pair) => pair,
        Err(e) => return e.to_compile_error(),
    };
    let scope = match validate_scope(&scope_lit) {
        Ok(scope) => scope,
        Err(e) => return e.to_compile_error(),
    };
    let file_path = path_lit.value();
    // The file an app's style comes from, for Cargo to watch (see below).
    let mut tracked_file = None;

    let css_content = if is_library_style {
        match file_path.as_str() {
            // Pico is vendored exactly once, in this crate (see
            // `css::pico_css()`), and embedded into `dappr` from there.
            "pico.css" => pico_css().to_string(),
            // Dappr's own layout rules, minified here so the wasm binary
            // carries no comments or whitespace.
            "dappr.css" => match minify_css(dappr_css()) {
                Ok(css) => css,
                Err(e) => {
                    return syn::Error::new(path_lit.span(), e.to_string()).to_compile_error();
                }
            },
            other => {
                return syn::Error::new(
                    path_lit.span(),
                    format!("Unknown library style file: {other}"),
                )
                .to_compile_error();
            }
        }
    } else {
        // Resolved relative to the *calling* crate's manifest directory,
        // not the process's current working directory. `CARGO_MANIFEST_DIR`
        // is set by Cargo for every rustc invocation, so this is robust
        // regardless of where `cargo build` happens to be run from -- unlike
        // the previous implementation, which read a CWD-relative path and
        // only worked by convention when building from this exact
        // workspace's root.
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        let resolved = Path::new(&manifest_dir).join(&file_path);
        let content = match std::fs::read_to_string(&resolved) {
            Ok(content) => content,
            Err(e) => {
                return syn::Error::new(
                    path_lit.span(),
                    format!("style_file!: could not read '{}': {e}", resolved.display()),
                )
                .to_compile_error();
            }
        };
        tracked_file = Some(resolved.to_string_lossy().into_owned());
        content
    };

    match expand_style(
        scope,
        Path::new(&file_path),
        &css_content,
        !is_library_style,
    ) {
        // Reading the file here, in the macro, is invisible to Cargo, which
        // would then not rebuild the app when only the CSS changes. An
        // `include_str!` of the same file makes it one of the crate's
        // inputs. The constant is never used, so nothing is added to the
        // binary. (The library's own styles are files of this crate,
        // included in `css.rs`.)
        Ok(tokens) => match tracked_file {
            Some(path) => quote! {
                #tokens
                const _: &str = include_str!(#path);
            },
            None => tokens,
        },
        Err(e) => syn::Error::new(
            path_lit.span(),
            format!("style_file!: invalid CSS in '{file_path}': {e}"),
        )
        .to_compile_error(),
    }
}

#[doc(hidden)]
pub fn style_impl(input: TokenStream2) -> TokenStream2 {
    let (scope_lit, styles_lit) = match parse_two_str_args(
        input,
        "style! expects two string literals: a scope name and a block of CSS, \
         e.g. style!(\"button\", \".btn { color: red; }\")",
    ) {
        Ok(pair) => pair,
        Err(e) => return e.to_compile_error(),
    };
    let scope = match validate_scope(&scope_lit) {
        Ok(scope) => scope,
        Err(e) => return e.to_compile_error(),
    };
    let styles = styles_lit.value();

    match expand_style(scope.clone(), Path::new("<inline style!>"), &styles, true) {
        Ok(tokens) => tokens,
        Err(e) => syn::Error::new(
            styles_lit.span(),
            format!("style!: invalid CSS for scope '{scope}': {e}"),
        )
        .to_compile_error(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quote::quote;
    use std::fs;
    use syn::File;

    /// Pulls the sorted `pub const` items out of the single module a
    /// `style!`/`style_file!` expansion produces, *and* returns the
    /// module's own name -- so tests can catch a scope/module-name mismatch
    /// directly, instead of only comparing the constants inside it.
    ///
    /// (The previous version of this test helper only compared inner items
    /// and never looked at the module's ident at all, so a bug that made
    /// `generate_style_module` emit the wrong module name -- unrelated
    /// to the scope it was given -- would have passed silently. Comparing
    /// `module.ident` here closes that gap.)
    fn module_name_and_sorted_consts(tokens: TokenStream2) -> (String, Vec<(String, String)>) {
        let file: File = syn::parse2(tokens).expect("generated output should be valid Rust");
        let item_mod = match file.items.first() {
            Some(syn::Item::Mod(m)) => m,
            _ => panic!("expected a single module item"),
        };
        let mut consts: Vec<(String, String)> = item_mod
            .content
            .as_ref()
            .map(|(_, items)| {
                items
                    .iter()
                    .filter_map(|item| match item {
                        syn::Item::Const(c) => {
                            let value = match &*c.expr {
                                Expr::Lit(ExprLit {
                                    lit: Lit::Str(s), ..
                                }) => s.value(),
                                _ => panic!("expected a string literal const value"),
                            };
                            Some((c.ident.to_string(), value))
                        }
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();
        consts.sort();
        (item_mod.ident.to_string(), consts)
    }

    #[test]
    fn test_style_macro() {
        let input = quote! {
            "testscope1", r#".class1 { color: red; } .class2 { color: blue; }"#
        };
        let output = style_impl(input);

        let (module_name, consts) = module_name_and_sorted_consts(output);
        assert_eq!(module_name, "testscope1");
        assert_eq!(
            consts,
            vec![
                (
                    "CSS".to_string(),
                    ".testscope1-class1{color:red}.testscope1-class2{color:#00f}".to_string()
                ),
                ("class1".to_string(), "testscope1-class1".to_string()),
                ("class2".to_string(), "testscope1-class2".to_string()),
            ]
        );
    }

    #[test]
    fn test_style_macro_reports_bad_css_as_compile_error() {
        // A leading-digit class name is an invalid CSS identifier, so this
        // is a genuine parse error -- verified directly against the real
        // `lightningcss` crate (not just this crate's own logic): it
        // returns `Err("Invalid empty selector...")` for exactly this
        // input.
        //
        // Note what does NOT belong here: a missing closing brace, an
        // unterminated string, or an invalid property *value* (e.g.
        // `color: not-a-color`) all still parse successfully. Per the CSS
        // Syntax spec, a block left open at end-of-input is implicitly
        // closed rather than treated as an error -- every browser does
        // this too. Only a malformed *selector* reliably produces a hard
        // parse error; see `test_style_macro_tolerates_unterminated_block`
        // below for the (equally real) other side of that.
        let input = quote! {
            "testscope_broken", ".1invalid { color: red; }"
        };
        let output = style_impl(input).to_string();
        assert!(
            output.contains("compile_error"),
            "expected a compile_error! for an invalid selector, got: {output}"
        );
    }

    /// The flip side of the test above: CSS's grammar is lenient about
    /// blocks left open at end-of-input (it implicitly closes them rather
    /// than erroring), so a missing closing brace does NOT produce a
    /// `compile_error!` -- it produces a perfectly valid, successfully
    /// extracted class. This is correct, spec-compliant parser behavior,
    /// not a gap in `style!`'s error handling; this test exists so nobody
    /// "fixes" that assumption back the other way by mistake.
    #[test]
    fn test_style_macro_tolerates_unterminated_block() {
        let input = quote! {
            "testscope_unterminated", ".btn { color: red;"
        };
        let output = style_impl(input);
        let (module_name, consts) = module_name_and_sorted_consts(output);
        assert_eq!(module_name, "testscope_unterminated");
        assert_eq!(
            consts,
            vec![
                (
                    "CSS".to_string(),
                    ".testscope_unterminated-btn{color:red}".to_string()
                ),
                ("btn".to_string(), "testscope_unterminated-btn".to_string())
            ]
        );
    }

    #[test]
    fn test_style_macro_reports_wrong_arity_as_compile_error() {
        let input = quote! { "only-one-arg" };
        let output = style_impl(input).to_string();
        assert!(output.contains("compile_error"));
    }

    #[test]
    fn test_style_macro_reports_invalid_scope_as_compile_error() {
        // A hyphen isn't a valid character in a Rust identifier, and the
        // scope becomes one (`pub mod #scope { ... }`).
        let input = quote! {
            "my-app", ".btn { color: red; }"
        };
        let output = style_impl(input).to_string();
        assert!(
            output.contains("compile_error"),
            "expected a compile_error! for an invalid scope identifier, got: {output}"
        );
    }

    #[test]
    fn test_style_file_macro() {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let file_path = Path::new(&manifest_dir).join("test_style_file.css");
        fs::write(
            &file_path,
            r#"
    .class1 { color: red; }
    .class2 { color: blue; }
"#,
        )
        .expect("Failed to write test CSS file");

        let input = quote! {
            "testscope2", "test_style_file.css"
        };
        let output = style_file_impl(input, false);

        let (module_name, consts) = module_name_and_sorted_consts(output);
        assert_eq!(module_name, "testscope2");
        assert_eq!(
            consts,
            vec![
                (
                    "CSS".to_string(),
                    ".testscope2-class1{color:red}.testscope2-class2{color:#00f}".to_string()
                ),
                ("class1".to_string(), "testscope2-class1".to_string()),
                ("class2".to_string(), "testscope2-class2".to_string()),
            ]
        );
        fs::remove_file(&file_path).expect("Failed to remove test CSS file");
    }

    /// A class named like a Rust keyword still gets a constant: a raw
    /// identifier, or a trailing underscore for the keywords that cannot be
    /// raw. The class name itself is unchanged.
    #[test]
    fn test_style_macro_names_keyword_classes() {
        let output = style_impl(quote! {
            "kw", ".box { color: red; } .type { color: blue; } .self { color: green; }"
        });
        let file: File =
            syn::parse2(output.clone()).expect("generated output should be valid Rust");
        assert_eq!(file.items.len(), 1);
        let text = output.to_string();
        assert!(text.contains("r#box"), "{text}");
        assert!(text.contains("r#type"), "{text}");
        assert!(text.contains("self_"), "{text}");
        let (_, consts) = module_name_and_sorted_consts(output);
        let values: Vec<_> = consts
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        assert!(values.contains(&("r#box", "kw-box")), "{values:?}");
        assert!(values.contains(&("r#type", "kw-type")), "{values:?}");
        assert!(values.contains(&("self_", "kw-self")), "{values:?}");
    }

    /// `style_file!` includes its file with `include_str!` too, so Cargo
    /// rebuilds the app when only the CSS changes. The library's own
    /// stylesheets need no such line.
    #[test]
    fn test_style_file_macro_makes_cargo_watch_the_file() {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let file_path = Path::new(&manifest_dir).join("test_style_file_watched.css");
        fs::write(&file_path, ".watched { color: red; }").expect("Failed to write test CSS file");

        let output = style_file_impl(quote! { "watched", "test_style_file_watched.css" }, false);
        fs::remove_file(&file_path).expect("Failed to remove test CSS file");

        let file: File = syn::parse2(output).expect("generated output should be valid Rust");
        let included: Vec<String> = file
            .items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Const(c) if c.ident == "_" => match &*c.expr {
                    Expr::Macro(m) if m.mac.path.is_ident("include_str") => {
                        let path: syn::LitStr = m.mac.parse_body().expect("a path");
                        Some(path.value())
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(included, [file_path.to_string_lossy().into_owned()]);

        let library = style_file_impl(quote! { "LIB", "dappr.css" }, true);
        let file: File = syn::parse2(library).expect("generated output should be valid Rust");
        assert_eq!(file.items.len(), 1, "only the module");
    }

    #[test]
    fn test_style_file_macro_reports_missing_file_as_compile_error() {
        let input = quote! {
            "testscope3", "this/file/does/not/exist.css"
        };
        let output = style_file_impl(input, false).to_string();
        assert!(output.contains("compile_error"));
    }

    #[test]
    fn test_sys_style_file_pico() {
        let input = quote! {
            "PICO_STYLE", "pico.css"
        };
        let output = style_file_impl(input, true);
        let (module_name, consts) = module_name_and_sorted_consts(output);
        assert_eq!(module_name, "PICO_STYLE");
        // Pico ships a lot of classes -- just check we actually found some,
        // without hardcoding the exact set (that would just be re-testing
        // Pico's own CSS, and would break every time Pico is upgraded).
        assert!(consts.len() > 1);
        // Library styles are not scoped: the constant is the bare class
        // name, and CSS is the stylesheet exactly as vendored.
        assert!(consts.contains(&("container".to_string(), "container".to_string())));
        assert!(consts.contains(&("CSS".to_string(), pico_css().to_string())));
    }
}

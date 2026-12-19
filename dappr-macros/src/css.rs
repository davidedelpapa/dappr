//! The CSS work behind `style!` and `style_file!`, and the stylesheets Dappr
//! ships. The macros in [`crate::styles`] use it:
//!
//! - [`extract_class_names`] gives the class names a block of CSS uses; the
//!   macros generate one `pub const` per name.
//! - [`scope_css`] renames those classes in the CSS itself, the same way, so
//!   the constants and the CSS the app adds to the page with
//!   `dapp.style(...)` always match.
//! - [`pico_css`] and [`dappr_css`] are the baseline stylesheets that
//!   `Dapp::new()` adds to every page; [`minify_css`] shrinks the second.
//!
//! Everything happens at compile time, inside the macros. Nothing is written
//! to disk.

use std::path::{Path, PathBuf};

use lightningcss::css_modules::{Config as CssModulesConfig, Pattern};
use lightningcss::rules::style::StyleRule;
use lightningcss::rules::{CssRule, CssRuleList};
use lightningcss::selector::{Component as SelectorComponent, Selector};
use lightningcss::stylesheet::{ParserOptions, PrinterOptions, StyleSheet};

/// CSS that could not be parsed or printed, with where it was declared.
#[derive(Debug, thiserror::Error)]
pub(crate) enum StyleError {
    #[error("failed to parse CSS for scope '{scope}' (declared in {declared_in}): {message}")]
    CssParse {
        scope: String,
        declared_in: PathBuf,
        message: String,
    },
}

/// Pico CSS, vendored in this crate (see `assets/vendor/pico.license`).
///
/// This is the single copy in the workspace. The `sys_style_file!` macro
/// embeds it into the `dappr` crate as a string constant, and `Dapp::new()`
/// injects that into the page, so apps get the baseline look with no
/// stylesheet link and no build step.
pub(crate) fn pico_css() -> &'static str {
    include_str!("assets/vendor/pico.min.css")
}

/// Dappr's own layout CSS (columns, sidebar), added to the page after Pico.
pub(crate) fn dappr_css() -> &'static str {
    include_str!("assets/dappr.css")
}

/// Extracts every class name used in a selector anywhere in `css`: inside
/// `@media`, `@supports`, `@container`, `@layer`, `@scope` and
/// `@starting-style` blocks, in nested rules, and in the selector lists of
/// pseudo-classes such as `:is(..)`, `:where(..)`, `:not(..)` and `:has(..)`.
///
/// Returns a proper error instead of silently swallowing a parse failure
/// into an empty `Vec` -- a CSS typo surfaces where it happened, not as a
/// confusing "no such constant" error somewhere unrelated.
pub(crate) fn extract_class_names(
    scope: &str,
    source: &Path,
    css: &str,
) -> Result<Vec<String>, StyleError> {
    let stylesheet =
        StyleSheet::parse(css, ParserOptions::default()).map_err(|e| StyleError::CssParse {
            scope: scope.to_string(),
            declared_in: source.to_path_buf(),
            message: e.to_string(),
        })?;

    let mut class_names = Vec::new();
    collect_class_names(&stylesheet.rules, &mut class_names);
    class_names.sort();
    class_names.dedup();
    Ok(class_names)
}

fn collect_class_names(rules: &CssRuleList, out: &mut Vec<String>) {
    for rule in &rules.0 {
        match rule {
            CssRule::Style(style_rule) => collect_from_style_rule(style_rule, out),
            CssRule::Nesting(nesting) => collect_from_style_rule(&nesting.style, out),
            CssRule::Media(media) => collect_class_names(&media.rules, out),
            CssRule::Supports(supports) => collect_class_names(&supports.rules, out),
            CssRule::Container(container) => collect_class_names(&container.rules, out),
            CssRule::LayerBlock(layer) => collect_class_names(&layer.rules, out),
            CssRule::StartingStyle(starting) => collect_class_names(&starting.rules, out),
            CssRule::MozDocument(document) => collect_class_names(&document.rules, out),
            CssRule::Scope(scope) => {
                for list in [&scope.scope_start, &scope.scope_end].into_iter().flatten() {
                    collect_from_selectors(&list.0, out);
                }
                collect_class_names(&scope.rules, out);
            }
            _ => {}
        }
    }
}

/// The classes in a style rule's selectors, and in the rules nested in it.
fn collect_from_style_rule(style_rule: &StyleRule, out: &mut Vec<String>) {
    collect_from_selectors(&style_rule.selectors.0, out);
    collect_class_names(&style_rule.rules, out);
}

/// The classes in `selectors`, including those inside the selector lists
/// that pseudo-classes take: `:is(..)`, `:where(..)`, `:not(..)`,
/// `:has(..)`, `:nth-child(.. of ..)`, `::slotted(..)`, `:host(..)`.
fn collect_from_selectors(selectors: &[Selector], out: &mut Vec<String>) {
    for selector in selectors {
        for component in selector.iter_raw_match_order() {
            match component {
                SelectorComponent::Class(class) => out.push(class.to_string()),
                SelectorComponent::Is(list)
                | SelectorComponent::Where(list)
                | SelectorComponent::Negation(list)
                | SelectorComponent::Has(list)
                | SelectorComponent::Any(_, list) => collect_from_selectors(list, out),
                SelectorComponent::NthOf(nth) => collect_from_selectors(nth.selectors(), out),
                SelectorComponent::Slotted(inner) | SelectorComponent::Host(Some(inner)) => {
                    collect_from_selectors(std::slice::from_ref(inner), out)
                }
                _ => {}
            }
        }
    }
}

/// Rewrites every class (and id) selector in `css` from `.name` to
/// `.{scope}-name`, and minifies the result.
///
/// This is what makes `style!`'s scoping real: the constants the macro
/// generates (`scope::name == "{scope}-name"`) and the CSS that reaches the
/// browser are produced from the same rule, so they always match.
///
/// Only selectors are renamed. Animation names, grid areas, container names
/// and custom properties are left alone, so a scoped rule can still refer to
/// things defined elsewhere (for instance one of Pico's `--pico-*` variables).
pub(crate) fn scope_css(scope: &str, source: &Path, css: &str) -> Result<String, StyleError> {
    let err = |message: String| StyleError::CssParse {
        scope: scope.to_string(),
        declared_in: source.to_path_buf(),
        message,
    };
    let pattern_src = format!("{scope}-[local]");
    let pattern = Pattern::parse(&pattern_src).map_err(|e| err(e.to_string()))?;
    let options = ParserOptions {
        css_modules: Some(CssModulesConfig {
            pattern,
            dashed_idents: false,
            animation: false,
            grid: false,
            custom_idents: false,
            container: false,
            pure: false,
        }),
        ..Default::default()
    };
    let stylesheet = StyleSheet::parse(css, options).map_err(|e| err(e.to_string()))?;
    let out = stylesheet
        .to_css(PrinterOptions {
            minify: true,
            ..Default::default()
        })
        .map_err(|e| err(e.to_string()))?;
    Ok(out.code)
}

/// Minifies `css` without renaming anything.
pub(crate) fn minify_css(css: &str) -> Result<String, StyleError> {
    let err = |message: String| StyleError::CssParse {
        scope: "<minify>".to_string(),
        declared_in: PathBuf::from("<in-memory css>"),
        message,
    };
    let stylesheet =
        StyleSheet::parse(css, ParserOptions::default()).map_err(|e| err(e.to_string()))?;
    let out = stylesheet
        .to_css(PrinterOptions {
            minify: true,
            ..Default::default()
        })
        .map_err(|e| err(e.to_string()))?;
    Ok(out.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_css_renames_selectors_only() {
        let css = scope_css(
            "card",
            Path::new("t.rs"),
            "@media (min-width: 10px) { .box:hover > .title { color: var(--pico-color); animation: spin 1s; } }",
        )
        .unwrap();
        assert!(css.contains(".card-box:hover>.card-title"), "{css}");
        assert!(css.contains("var(--pico-color)"), "{css}");
        assert!(css.contains("spin"), "{css}");
        assert!(!css.contains("card-spin"), "{css}");
    }

    #[test]
    fn extract_class_names_looks_inside_media_queries() {
        let names = extract_class_names(
            "x",
            Path::new("t.rs"),
            ".a { color: red; } @media (min-width: 10px) { .b, .a { color: blue; } }",
        )
        .unwrap();
        assert_eq!(names, vec!["a".to_string(), "b".to_string()]);
    }

    fn names(css: &str) -> Vec<String> {
        extract_class_names("x", Path::new("t.rs"), css).unwrap()
    }

    #[test]
    fn extract_class_names_looks_inside_pseudo_class_lists() {
        assert_eq!(
            names(
                ":is(.a, .b) .c {} :where(.d) {} p:not(.e) {} .f:has(> .g) {} \
                 li:nth-child(2 of .h) {} ::slotted(.i) {} :host(.j) {}"
            ),
            ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]
        );
        // Lists inside lists.
        assert_eq!(names(":is(.a:not(.b), :where(.c)) {}"), ["a", "b", "c"]);
    }

    #[test]
    fn extract_class_names_looks_inside_every_block_that_holds_rules() {
        assert_eq!(
            names(
                "@container (min-width: 1px) { .a {} } @layer base { .b {} } \
                 @starting-style { .c {} } @scope (.d) to (.e) { .f {} } \
                 .g { & .h {} @media (min-width: 1px) { .i {} } }"
            ),
            ["a", "b", "c", "d", "e", "f", "g", "h", "i"]
        );
    }

    #[test]
    fn scope_css_renames_inside_pseudo_class_lists() {
        let css = scope_css(
            "s",
            Path::new("t.rs"),
            ":is(.a, .b) .c:not(.d):has(.e) { color: red }",
        )
        .unwrap();
        for name in ["a", "b", "c", "d", "e"] {
            assert!(css.contains(&format!(".s-{name}")), "{name} in {css}");
        }
    }
}

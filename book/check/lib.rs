//! Checks the Dappr book: its code compiles and runs, and its links lead
//! somewhere.
//!
//! Each chapter (`../src/*.md`) is the documentation of one item below, so
//! `cargo test` compiles every Rust block in it as a doc test, and runs the
//! ones not marked `no_run`. A chapter that falls behind the API fails the
//! test suite.
//!
//! Paths in the chapters' code resolve from `book/`, as they would from an
//! app's crate root: `include_str!("../orders.csv")` reads `book/orders.csv`.

macro_rules! chapters {
    ($($name:ident: $file:literal,)*) => {
        $(
            #[cfg(doctest)]
            #[doc = include_str!(concat!("../src/", $file))]
            pub struct $name;
        )*

        /// Every chapter, in the order of `SUMMARY.md`.
        pub const CHAPTERS: &[&str] = &[$($file),*];
    };
}

chapters! {
    Introduction: "introduction.md",
    GettingStarted: "getting-started.md",
    HowItWorks: "how-it-works.md",
    Text: "text.md",
    Signals: "signals.md",
    Inputs: "inputs.md",
    Buttons: "buttons.md",
    Notices: "notices.md",
    Layout: "layout.md",
    Data: "data.md",
    Transform: "transform.md",
    Loading: "loading.md",
    Charts: "charts.md",
    Metric: "metric.md",
    Drawing: "drawing.md",
    MarkdownLatex: "markdown-latex.md",
    Html: "html.md",
    Styling: "styling.md",
    Dynamic: "dynamic.md",
    CompleteApp: "complete-app.md",
    Recipes: "recipes.md",
    CratePulse: "crate-pulse.md",
    Features: "features.md",
    Reference: "reference.md",
    Versions: "versions.md",
    Benchmarks: "benchmarks.md",
}

#[cfg(test)]
mod links;

# Charts from other crates

When Dappr's own charts are not enough, bring a plotting crate: SVG text goes through `dapp.svg`, canvas drawing through `dapp.canvas`.

**[Try it live](https://dappr.dev/examples/chart_crates/)**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshot-dark.png">
  <img alt="Charts from other crates: a poloto bell curve on the left and a plotters curve on a canvas on the right, each under its own slider" src="screenshot-light.png">
</picture>

## What it shows

- [poloto](https://crates.io/crates/poloto) renders a bell curve as SVG text, shown with `dapp.svg`.
- [plotters](https://crates.io/crates/plotters) draws on a `<canvas>` through `dapp.canvas`.
- Both are reactive: each drawing is redone when its slider moves.
- Both follow light and dark. These crates draw in colours of their own, so
  each drawing also follows `dapp.dark_mode()`, a `Signal<bool>`: poloto
  switches to its dark theme, and plotters draws on the page's background
  in its text colour.
- The button in the nav bar, which every app has, turns the page light or
  dark, and both drawings follow.

## The heart of it

From [`src/lib.rs`](src/lib.rs):

```rust
// true while the page is dark: the nav bar's button, or the system
// setting, turns it. The drawings below follow it.
let dark = dapp.dark_mode();

// SVG text: poloto -> dapp.svg, redrawn when sigma or the theme changes.
let sigma = left.slider("Sigma", 0.3, 2.0, 1.0).step(0.1).value();
let curve = sigma.zip(&dark);
left.svg(curve.map(|(sigma, dark)| bell_curve_svg(*sigma, *dark)));

// A canvas: plotters -> dapp.canvas.
let power = right.slider("Power", 1.0, 6.0, 2.0).value();
let curve = power.zip(&dark);
right
    .canvas(640, 480)
    .draw_on(&curve, |canvas, (power, dark)| {
        let _ = draw_power_curve(canvas, *power as i32, *dark);
    });
```

## Run it

From the repository root:

```bash
just example-chart-crates
```

Or from this folder, with [Trunk](https://trunkrs.dev/):

```bash
trunk serve --release
```

Then open <http://127.0.0.1:8080>. You need the `wasm32-unknown-unknown`
target (`rustup target add wasm32-unknown-unknown`) and Trunk.

---

Next: [Charts](../charts/) · [Markdown and LaTeX](../prose/) · [All examples](../)

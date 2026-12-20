# Bring your own drawing

For anything the built-in charts cannot do, Dappr gives you two ways to show a
drawing made by other code — most often a plotting crate.

## SVG text: `dapp.svg`

Crates such as [poloto](https://crates.io/crates/poloto) produce SVG as a
`String`. `dapp.svg` shows it, and with a `Signal<String>` redraws it:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let radius = dapp.slider("Radius", 5.0, 40.0, 20.0).value();
dapp.svg(radius.map(|r| format!(
    r#"<svg viewBox="0 0 100 100" width="200"><circle cx="50" cy="50" r="{r}" fill="steelblue"/></svg>"#
)));
# }
```

> The text is inserted as markup. Use `svg` for SVG your own code produced,
> **never** for text that came from a user or a file.

### With poloto

```toml
[dependencies]
poloto = "19"
```

```rust
# use dappr::prelude::*;
fn bell_curve_svg(sigma: f64) -> String {
    let curve = move |x: f64| {
        let k = (sigma * std::f64::consts::TAU).sqrt().recip();
        [x, (-0.5 * x.powi(2) / sigma.powi(2)).exp() * k]
    };
    let xs = poloto::util::range_iter([-5.0, 5.0], 200);
    let plot = poloto::build::plot(format!("sigma = {sigma}")).line(xs.map(curve));

    poloto::frame_build()
        .data(poloto::plots!(poloto::build::origin(), plot))
        .build_and_label(("Bell curve", "x", "y"))
        .append_to(poloto::header().light_theme())
        .render_string()
        .unwrap_or_default()
}

# fn demo(dapp: &Dapp) {
let sigma = dapp.slider("Sigma", 0.3, 2.0, 1.0).step(0.1).value();
dapp.svg(sigma.map(|s| bell_curve_svg(*s)));
# }
```

## A canvas: `dapp.canvas`

Other crates draw on an HTML `<canvas>`. `dapp.canvas(width, height)` adds one:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let canvas = dapp.canvas(300, 120);
canvas.draw(|canvas| {
    let context = canvas.context_2d();
    context.set_fill_style_str("#2a78d6");
    context.fill_rect(10.0, 10.0, 120.0, 80.0);
});
# }
```

`draw_on` redraws from scratch whenever a Signal changes, handing your code its
value:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let width = dapp.slider("Width", 10.0, 280.0, 120.0).value();
dapp.canvas(300, 120).draw_on(&width, |canvas, width| {
    let context = canvas.context_2d();
    context.set_fill_style_str("#2a78d6");
    context.fill_rect(10.0, 10.0, *width, 80.0);
});
# }
```

`canvas.canvas()` is the `<canvas>` element itself and `canvas.id()` its
(unique) id, for libraries that want one or the other.

The context and the element are `web-sys` types. To name them in your own
functions, use the `web_sys` that comes with Dappr, so the versions match:

```rust
# use dappr::prelude::*;
use dappr::web_sys::CanvasRenderingContext2d;

fn draw_box(context: &CanvasRenderingContext2d, width: f64) {
    context.set_fill_style_str("#2a78d6");
    context.fill_rect(10.0, 10.0, width, 80.0);
}
```

### With plotters

```toml
[dependencies]
plotters = { version = "0.3", default-features = false, features = ["line_series"] }
plotters-canvas = "0.3"
```

```rust
# use dappr::prelude::*;
use plotters::prelude::*;
use plotters_canvas::CanvasBackend;

fn draw_power(canvas: &Canvas, power: i32) -> Option<()> {
    let root = CanvasBackend::with_canvas_object(canvas.canvas().clone())?.into_drawing_area();
    root.fill(&WHITE).ok()?;
    let mut chart = ChartBuilder::on(&root)
        .caption(format!("y = x^{power}"), ("sans-serif", 22))
        .margin(10)
        .x_label_area_size(30)
        .y_label_area_size(40)
        .build_cartesian_2d(-1f32..1f32, -1.1f32..1.1f32)
        .ok()?;
    chart.configure_mesh().draw().ok()?;
    chart
        .draw_series(LineSeries::new(
            (-50..=50).map(|x| x as f32 / 50.0).map(|x| (x, x.powi(power))),
            &RED,
        ))
        .ok()?;
    root.present().ok()
}

# fn demo(dapp: &Dapp) {
let power = dapp.slider("Power", 1.0, 6.0, 2.0).value();
dapp.canvas(640, 480).draw_on(&power, |canvas, power| {
    let _ = draw_power(canvas, *power as i32);
});
# }
```

![poloto and plotters, each following a slider](images/chart-crates.png)

## Light and dark

Everything Dappr draws changes with the page's theme by itself. These crates
draw in colours of their own, so the drawing has to be redone when the page
turns light or dark. `dapp.dark_mode()` is a `Signal<bool>`, `true` while the
page is dark: zip it with the inputs, and pass it on.

```rust
# use dappr::prelude::*;
# fn bell_curve_svg(sigma: f64, dark: bool) -> String { String::new() }
# fn demo(dapp: &Dapp) {
let sigma = dapp.slider("Sigma", 0.3, 2.0, 1.0).step(0.1).value();
let curve = sigma.zip(&dapp.dark_mode());
dapp.svg(curve.map(|(sigma, dark)| bell_curve_svg(*sigma, *dark)));
# }
```

Then draw for the theme:

- **poloto** has a theme for each: `poloto::header().dark_theme()` instead of
  `light_theme()`.
- **plotters** takes colours: fill with the page's background (`#13171f`
  when dark, as Pico's) instead of `WHITE`, and draw the caption, axes and
  labels in a light colour.

The [`chart_crates` example](https://github.com/davidedelpapa/dappr/tree/main/examples/chart_crates)
does both, and turns with the nav bar's light/dark button. More on the
theme in [Styling](styling.md#light-and-dark).

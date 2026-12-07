# Headline figures

When the point is one number — a total, a count, a rate — a chart with one bar
says it badly. `metric` shows a label and a large value:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let [a, b, c] = dapp.columns();
a.metric("Orders", "1,284");
b.metric("Revenue", format_compact(48_250.0))     // "48.3K"
    .delta(12.5, "% vs last month");
c.metric("Avg. delivery", "2.4 days")
    .delta(-0.3, " days vs last month")
    .lower_is_better();                           // falling is good news here
# }
```

![Three metrics above a chart](images/metrics.png)

## The value

The value is text, so format it the way it should be read. Two helpers:

| Helper | Gives |
|---|---|
| `format_compact(48_250.0)` | `48.3K` (also `M`, `B`; in full below 10,000) |
| `format_value(1234.5)` | `1,234.5` |

A `Signal<String>` makes it follow the data, and so does a `Signal<f64>`
(shown with `format_value`):

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, selected: Signal<DTable>) {
let revenue = selected.map(|t| t.column("revenue").map_or(0.0, DColumn::sum));
dapp.metric("Revenue", revenue.map(|r| format_compact(*r)));
dapp.metric("Orders", selected.map(|t| t.n_rows().to_string()));
# }
```

## The change: `delta`

`.delta(change, suffix)` shows how much the value moved. The change is a number
or a `Signal<f64>`; the suffix says the unit and what it is compared with.

- A rise shows `▲ +12.5`, a fall `▼ -3`, no change `– 0`: the arrow and sign
  carry the direction, not colour alone.
- A rise is coloured as good news and a fall as bad news, unless you add
  `.lower_is_better()` — for costs, errors or waiting times.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp, selected: Signal<DTable>, all_orders_average: f64) {
let average = selected.map(|t| t.column("revenue").and_then(DColumn::mean).unwrap_or(0.0));
dapp.metric("Average order", average.map(|a| format!("{a:.2}")))
    .delta(
        average.map(move |a| (a / all_orders_average - 1.0) * 100.0),
        "% vs all products",
    );
# }
```

# Dappr examples

Thirteen small apps, each one `src/lib.rs`, from a hello-world to a filterable
orders explorer with charts. Every one compiles to WebAssembly and
runs entirely in the browser: no server, no JavaScript to write.

**[Try them live on dappr.dev](https://dappr.dev/#examples)**

Each folder has its own README with a screenshot, what the example shows, and
the code that matters. The screenshots follow your light or dark theme, as the
apps do.

## Run one

You need Rust with the `wasm32-unknown-unknown` target,
[Trunk](https://trunkrs.dev/) to build and serve the app, and optionally
[just](https://just.systems/):

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

Then, from the repository root:

```bash
just example-data
```

or, from an example's folder, `trunk serve --release`, and open
<http://127.0.0.1:8080>. `just --list` shows every example recipe.

## Start here

Your first page, typed inputs, and how to lay a page out.

<table>
<tr>
<td width="50%" valign="top">
<a href="hello_dappr/"><picture><source media="(prefers-color-scheme: dark)" srcset="hello_dappr/screenshot-dark.png"><img alt="Hello Dappr: a text box holding &quot;Ada&quot; and the line &quot;Hello, Ada!&quot; below it" src="hello_dappr/screenshot-light.png" width="400"></picture></a>

<b><a href="hello_dappr/">Hello Dappr</a></b><br>
A title, a text box and a greeting that follows it. The smallest Dappr app.<br>
<code>just example-hello</code>
</td>
<td width="50%" valign="top">
<a href="inputs/"><picture><source media="(prefers-color-scheme: dark)" srcset="inputs/screenshot-dark.png"><img alt="Pizza order: name, size, topping, extras picked as chips, how many and extra cheese on the left; a card with the order and its total on the right" src="inputs/screenshot-light.png" width="400"></picture></a>

<b><a href="inputs/">Inputs: a pizza order</a></b><br>
A pizza order: every kind of input, typed, driving a live total.<br>
<code>just example-inputs</code>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="layout/"><picture><source media="(prefers-color-scheme: dark)" srcset="layout/screenshot-dark.png"><img alt="Layout example: a nav bar with the links Cards, Tabs, Columns and More, a sidebar holding &quot;Ada&quot; and &quot;Rome&quot;, two cards greeting Ada in Rome, two tabs with Notes picked and showing &quot;Notes for Ada in Rome.&quot;, a wide column with three nested cards, and a narrow one with a click counter" src="layout/screenshot-light.png" width="400"></picture></a>

<b><a href="layout/">Layout</a></b><br>
Sidebar, columns, cards, tabs and expanders, nested as deep as you like.<br>
<code>just example-layout</code>
</td>
<td width="50%"></td>
</tr>
</table>

## Data and charts

Tables you can filter, data that arrives at runtime, and charts that follow your inputs.

<table>
<tr>
<td width="50%" valign="top">
<a href="data/"><picture><source media="(prefers-color-scheme: dark)" srcset="data/screenshot-dark.png"><img alt="Orders explorer: filters in the sidebar, with the order picked below them, three headline figures (60 orders, 211 units, 15.2K revenue) and the first page of the orders table, sorted by units" src="data/screenshot-light.png" width="400"></picture></a>

<b><a href="data/">Data: an orders explorer</a></b><br>
An orders explorer: filter a table from the sidebar, sort it by a header, and click an order to see it.<br>
<code>just example-data</code>
</td>
<td width="50%" valign="top">
<a href="loading/"><picture><source media="(prefers-color-scheme: dark)" srcset="loading/screenshot-dark.png"><img alt="Loading data: a sidebar to choose a URL or a file, showing the URL box and a Fetch button, and the fetched table of bike-share numbers" src="loading/screenshot-light.png" width="400"></picture></a>

<b><a href="loading/">Loading data</a></b><br>
Fetch a table from a URL, or read a file the user picks.<br>
<code>just example-loading</code>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="charts/"><picture><source media="(prefers-color-scheme: dark)" srcset="charts/screenshot-dark.png"><img alt="Charts: a line chart of units sold per month in three regions, with the read-out open on August, above a stacked bar chart" src="charts/screenshot-light.png" width="400"></picture></a>

<b><a href="charts/">Charts</a></b><br>
Line, area, bar, scatter and histogram charts, with read-outs and time axes.<br>
<code>just example-charts</code>
</td>
<td width="50%" valign="top">
<a href="chart_crates/"><picture><source media="(prefers-color-scheme: dark)" srcset="chart_crates/screenshot-dark.png"><img alt="Charts from other crates: a poloto bell curve on the left and a plotters curve on a canvas on the right, each under its own slider" src="chart_crates/screenshot-light.png" width="400"></picture></a>

<b><a href="chart_crates/">Charts from other crates</a></b><br>
Bring poloto or plotters when you need a chart of your own, in light or dark.<br>
<code>just example-chart-crates</code>
</td>
</tr>
</table>

## Words around the numbers

Reports with Markdown and math, headings and paragraphs, and HTML.

<table>
<tr>
<td width="50%" valign="top">
<a href="prose/"><picture><source media="(prefers-color-scheme: dark)" srcset="prose/screenshot-dark.png"><img alt="Markdown and LaTeX: a compound-interest report with an equation and a table, inputs for the sum, rate and years, and the formula filled in with the result" src="prose/screenshot-light.png" width="400"></picture></a>

<b><a href="prose/">Markdown and LaTeX</a></b><br>
A compound-interest report: Markdown, math, and a live preview.<br>
<code>just example-prose</code>
</td>
<td width="50%" valign="top">
<a href="text/"><picture><source media="(prefers-color-scheme: dark)" srcset="text/screenshot-dark.png"><img alt="Dappr text examples: a title and muted subtitle, headings, a paragraph and a caption, and a text box holding &quot;Ada&quot; with lines that follow it" src="text/screenshot-light.png" width="400"></picture></a>

<b><a href="text/">Text</a></b><br>
Titles, headings, paragraphs and captions, fixed or following an input.<br>
<code>just example-text</code>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="html/"><picture><source media="(prefers-color-scheme: dark)" srcset="html/screenshot-dark.png"><img alt="Raw HTML example: injected headings and paragraphs, two sanitized lines, and typed HTML shown with its tags removed" src="html/screenshot-light.png" width="400"></picture></a>

<b><a href="html/">Raw and sanitized HTML</a></b><br>
Your own HTML as it is, and HTML from elsewhere, sanitized.<br>
<code>just example-html</code>
</td>
<td width="50%"></td>
</tr>
</table>

## Under the hood

Click handlers, the mouse and the keyboard, and components that come and go
while the app runs.

<table>
<tr>
<td width="50%" valign="top">
<a href="button/"><picture><source media="(prefers-color-scheme: dark)" srcset="button/screenshot-dark.png"><img alt="Dappr buttons: a &quot;Press me!&quot; button, the line &quot;Pressed 2 times&quot;, and the lines &quot;Press number 1&quot; and &quot;Press number 2&quot;" src="button/screenshot-light.png" width="400"></picture></a>

<b><a href="button/">Buttons</a></b><br>
A button, the count of its presses, and a callback.<br>
<code>just example-button</code>
</td>
<td width="50%" valign="top">
<a href="lifecycle/"><picture><source media="(prefers-color-scheme: dark)" srcset="lifecycle/screenshot-dark.png"><img alt="Component lifecycle: &quot;Post notification&quot; and &quot;Clear all&quot; buttons above three notification chips, one of four already dismissed" src="lifecycle/screenshot-light.png" width="400"></picture></a>

<b><a href="lifecycle/">Component lifecycle</a></b><br>
Notifications that come and go, with nothing left behind.<br>
<code>just example-lifecycle</code>
</td>
</tr>
<tr>
<td width="50%" valign="top">
<a href="events/"><picture><source media="(prefers-color-scheme: dark)" srcset="events/screenshot-dark.png"><img alt="Pins on a map: a street map with orange café pins and blue library pins, beside their counts and a table of the pins" src="events/screenshot-light.png" width="400"></picture></a>

<b><a href="events/">Events: pins on a map</a></b><br>
Pins on a map from the mouse and the keyboard, read from each event.<br>
<code>just example-events</code>
</td>
<td width="50%"></td>
</tr>
</table>

## Where to look

| I want to… | Look at |
|---|---|
| filter a table with inputs in a sidebar | [Data: an orders explorer](data/) |
| chart data, and redraw it when an input changes | [Charts](charts/) |
| load a CSV or JSON file at runtime, or let users upload one | [Loading data](loading/) |
| show a sentence that follows an input, like "Hello, Ada!" (`text!`, `live!`) | [Text](text/) |
| show an error, a warning, a note or a success (`dapp.error` and the others) | [Text](text/#notices) |
| use `?` in the app, and show the error on the page if it fails | [Data: an orders explorer](data/) |
| compute something from several inputs | [Inputs: a pizza order](inputs/) |
| suggest values as someone types, or pick several as chips (`suggest`, `multiselect`) | [Inputs: a pizza order](inputs/) |
| arrange the page in columns, cards and a sidebar | [Layout](layout/) |
| put parts of the page in tabs, and link to one tab | [Layout](layout/) |
| add links and dropdowns to the nav bar | [Layout](layout/) |
| write a report with equations | [Markdown and LaTeX](prose/) |
| use a plotting crate I already know | [Charts from other crates](chart_crates/) |
| draw in colours that suit light and dark (`dark_mode`) | [Charts from other crates](chart_crates/) |
| add and remove things while the app runs | [Component lifecycle](lifecycle/) |
| react to clicks, keys and where the pointer is (`add_event_listener`, `Event`) | [Events: pins on a map](events/) |

---

[Back to the Dappr README](../README.md)

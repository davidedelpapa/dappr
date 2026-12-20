# Benchmarks: Dappr and the Python data-app frameworks

The same small app, written in five frameworks, measured in the same
browser on the same machine:

| | Runs | Language |
|---|---|---|
| Dappr | in the browser (WebAssembly) | Rust |
| [stlite](https://github.com/whitphx/stlite) | in the browser (Pyodide: Python in WebAssembly) | Python, the Streamlit app below unchanged |
| [Streamlit](https://streamlit.io) | on a server | Python |
| [Shiny for Python](https://shiny.posit.co/py/) | on a server | Python |
| [Dash](https://dash.plotly.com) | on a server | Python |

The results, with what they mean, are in the book's
[How Dappr compares](../book/src/benchmarks.md). The run it quotes is in
`results/`: the tables, and every sample with the versions and the machine.

## The app

A list of made-up crates (`make_data.py` writes 10,000, 50,000 and 200,000
rows: name, category, downloads, versions, last update). The page has:

1. a title;
2. a text box, *Filter by name*: crates whose name contains what is typed,
   ignoring case;
3. a bar chart of the matching crates' downloads per category;
4. a table of the matching crates, most downloaded first, the first 1,000;
5. a line: *Showing N of M crates*.

Each framework's app is in `apps/`, written the way its documentation
shows: Streamlit caches the data with `st.cache_data`; Shiny and Dash read it
once, when the server starts; Dappr and stlite fetch it with the page. Each
uses its own table and chart: Streamlit's and Shiny's tables draw only the
rows in view, Dash's and Dappr's draw all 1,000.

## Running it

On Linux, with Python 3, Node, [Trunk](https://trunkrs.dev) and Playwright
for Node (`npm install playwright`, then `npx playwright install chromium`):

```bash
bench/setup.sh
```

```bash
node bench/measure.js
```

`setup.sh` puts everything in `target/bench`: a Python environment with the
frameworks, stlite and Pyodide (about 600 MB, downloaded once), the data, and
the Dappr app built for release. `measure.js` takes about ten minutes; it
prints each sample as it goes, then the tables, and writes them with every
sample, the versions and the machine to `target/bench/results/`. Options:

```bash
node bench/measure.js --runs 5 --rows 10000,50000 --apps dappr,streamlit
```

## What is measured

Each number is the median of `--runs` samples (3 by default).

- **Time to first use, first visit.** A browser just started, nothing
  cached, and for the server apps a server just started. From the moment the
  page is asked for until it shows *Showing M of M crates* and then stops
  changing: the time is the last change to the page before it went quiet for
  750 ms.
- **Time to first use, visiting again.** The same, in the same browser, with
  its cache filled, and the server running.
- **Reaction to a new filter.** From the moment the app is told the new
  filter until the page shows the new *Showing N of M crates* and stops
  changing. Dappr reacts as the visitor types; the others are set to react
  on Enter (Streamlit's text box always does; Dash's with `debounce=True`,
  Shiny's with `update_on="blur"`, which spares them a request per
  keystroke), so for them the time starts at Enter.
- **Memory of the browser tab.** After the first visit: the proportional set
  size of the tab's process, where the page and its workers run (Pyodide
  runs in one). The results also give what a tab showing a plain page takes,
  for scale.
- **Memory of the server.** The same, for the server's processes.
- **Server start.** For the server apps: from starting the server until it
  answers (asked every 0.2 s). Shiny and Dash read the data then, so a first
  visit does not wait for it.

Everything runs on one machine, so there is no network between the browser
and a server: on a real network, every server round trip and every download
adds time. stlite and Pyodide are served from this machine too, and so are
the two small packages Streamlit needs that Pyodide does not ship
(`setup.sh` names them), so that nothing is fetched from the internet while
measuring.

## Updating the versions

Every version is pinned, because a new release can change the results:
`requirements.txt` for the Python frameworks and their libraries,
`setup.sh` for stlite and Pyodide. To measure newer ones, change the pins by
hand, run `setup.sh` again, then `measure.js`; the results name every
version, so old and new can be told apart.

stlite is built for one Pyodide release: when changing `STLITE_VERSION`,
set `PYODIDE_VERSION` to the release it expects. Its default address names
it: search stlite's `build/` for `cdn.jsdelivr.net/pyodide/v`.

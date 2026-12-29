# How Dappr compares

Dappr does what Streamlit made popular: a data app written as one function,
with inputs, tables and charts that follow each other. The difference is
where it runs. A Dappr app is Rust compiled to WebAssembly and runs entirely
in the visitor's browser, with no server behind it. This page measures what
that changes, with the same small app written in Dappr and in four Python
frameworks:

- **stlite**, which runs Streamlit in the browser on Pyodide (Python
  compiled to WebAssembly). Like Dappr, it has no server, so it is the
  closest comparison.
- **Streamlit**, **Shiny for Python** and **Dash**, which run the app on a
  server, and send the browser what to show.

Speed is one part of choosing. The Python frameworks have many more
components than Dappr's first release, and the whole Python data ecosystem
behind them. What follows is what the same page costs in each.

## The app

It has a list of made-up crates (10,000, 50,000 or 200,000 rows) and five
parts: a title, a *Filter by name* box, a bar chart of downloads per
category, a table of the matching crates (most downloaded first, the first
1,000), and a line, *Showing N of M crates*. Each framework's version is
written the way its documentation shows. The code, and the script that
measures it, are in the repository's
[`bench/`](https://github.com/davidedelpapa/dappr/tree/main/bench) folder.

## The results

Measured on 20 December 2026, on a 4-core Intel Xeon at 2.3 GHz with 16 GiB,
Linux, in Chromium 158. Each number is the median of 3 runs.

| Framework | Version |
|---|---|
| Dappr | 0.1.0, a build from before its release |
| stlite | 1.14.0, which runs Streamlit 1.65.0 on Pyodide 314.0.3 |
| Streamlit | 1.68.0 |
| Shiny for Python | 1.11.0 |
| Dash | 4.5.2 |

The server frameworks ran on Python 3.13, with pandas 3.1.2, numpy 2.5.5,
pyarrow 26.0.1, plotly 7.2.0 and matplotlib 3.11.2. Measured side by side
with that earlier build, Dappr's release is faster at every size, and uses a
fifth less memory with 200,000 rows.

### Time to first use

From asking for the page until it shows every part of the app and stops
changing. On a first visit, the browser has nothing cached, and the server
has just started:

| | 10,000 rows | 50,000 rows | 200,000 rows |
|---|---:|---:|---:|
| Dappr | 115 ms | 194 ms | 638 ms |
| stlite | 9.4 s | 9.6 s | 9.7 s |
| Streamlit | 1.8 s | 1.8 s | 1.7 s |
| Shiny | 322 ms | 317 ms | 319 ms |
| Dash | 950 ms | 977 ms | 968 ms |

Visiting again, with the browser's cache filled and the server running:

| | 10,000 rows | 50,000 rows | 200,000 rows |
|---|---:|---:|---:|
| Dappr | 97 ms | 192 ms | 621 ms |
| stlite | 9.3 s | 9.4 s | 9.8 s |
| Streamlit | 655 ms | 685 ms | 636 ms |
| Shiny | 214 ms | 204 ms | 255 ms |
| Dash | 951 ms | 940 ms | 952 ms |

### Reaction to a new filter

From the moment the app gets the new filter until the page shows the result
and stops changing: filtering, sorting, summing per category, and drawing the
chart and the table again.

| | 10,000 rows | 50,000 rows | 200,000 rows |
|---|---:|---:|---:|
| Dappr | 7 ms | 24 ms | 71 ms |
| stlite | 351 ms | 373 ms | 390 ms |
| Streamlit | 309 ms | 307 ms | 299 ms |
| Shiny | 100 ms | 183 ms | 200 ms |
| Dash | 118 ms | 212 ms | 224 ms |

### Memory

The browser tab, after the first visit (a tab showing a plain page takes
44 MB of this):

| | 10,000 rows | 50,000 rows | 200,000 rows |
|---|---:|---:|---:|
| Dappr | 115 MB | 154 MB | 306 MB |
| stlite | 759 MB | 772 MB | 820 MB |
| Streamlit | 133 MB | 132 MB | 134 MB |
| Shiny | 93 MB | 93 MB | 93 MB |
| Dash | 205 MB | 206 MB | 205 MB |

The server, for the three that have one:

| | 10,000 rows | 50,000 rows | 200,000 rows |
|---|---:|---:|---:|
| Streamlit | 187 MB | 194 MB | 266 MB |
| Shiny | 186 MB | 191 MB | 247 MB |
| Dash | 169 MB | 175 MB | 228 MB |

## Reading the numbers

**Against stlite, the other app with no server**, Dappr is ready about 15 to
80 times sooner, reacts 5 to 50 times faster, and takes less than half the
memory. stlite starts a Python interpreter in the page, then loads
pandas and Streamlit into it, at every visit. A Dappr app is already compiled
code when it arrives.

**Against the server frameworks**, the comparison depends on the data:

- **Reacting** takes Dappr from a few milliseconds to 71 ms, and the server
  frameworks 100 to 300 ms. Those were measured with the server on the same
  machine as the browser. On a real network, each change also waits for a
  round trip to the server and back, typically 20 to 200 ms more, and the
  wait grows when many visitors share the server. Dappr's never does.
- **Starting** is quicker in Dappr up to tens of thousands of rows. With
  200,000 rows, Dappr has to download the whole 9 MB file and read it in the
  page, and Shiny is ready sooner. Shiny and Dash read the data once, when
  their server starts, and send the browser only what it shows.
- **Memory** follows the same split. Dappr's tab holds the data, so it grows
  with it: from 115 MB to 306 MB here. The server frameworks' tabs stay the
  same size, and their servers hold the data, for every visitor at once.

So Dappr suits data that can travel to the browser: up to a few hundred
thousand rows, or more once summed up (see
[How much data fits](data.md#how-much-data-fits)). Data too large or too
private to send belongs on a server, where the Python frameworks run.

A few things differ between the apps and are worth knowing:

- **The tables.** Streamlit's and Shiny's draw only the rows in view;
  Dash's and Dappr's draw all 1,000.
- **When the filter is applied.** Dappr applies it as the visitor types.
  The others are set to apply it on Enter, which is how their text boxes are
  usually used: otherwise each keystroke would send a request. Their times
  start at Enter.
- **The server's start.** Shiny and Dash read the data as their server
  starts (in 0.6 to 0.8 s here), so their first visit does not wait for it.
  Streamlit reads it at the first visit, and keeps it in its cache.
- **Downloads** are not timed separately. Everything is served from the same
  machine, so they cost almost nothing here; on a real network they add to
  the first visit, most for stlite (Pyodide and its packages).

## Measuring for yourself

On Linux, with Python 3, Node, Trunk and Playwright, from the repository:

```bash
just bench
```

It downloads the frameworks into `target/bench` (about 600 MB, once) and
takes about ten minutes. Every framework's version is pinned, so the
numbers change only when someone updates them on purpose; the results name
each version, the date and the machine. The
[`bench/` README](https://github.com/davidedelpapa/dappr/tree/main/bench)
says exactly how each number is measured, and how to update the versions.

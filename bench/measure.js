// Measures the benchmark's app in each framework: time to first use, the
// time to react to a new filter, and memory, at each size of data. See
// README.md for what each number means. Run bench/setup.sh first.
//
//   node bench/measure.js [--runs 3] [--rows 10000,50000,200000]
//                         [--apps dappr,stlite,streamlit,shiny,dash]
//
// Writes target/bench/results/results-DATE.json (every sample, the versions
// and the machine) and results-DATE.md (the medians, as tables), and prints
// the tables. Needs Playwright for Node, with its Chromium, and Linux: memory
// is read from /proc.
"use strict";

const { chromium } = require("playwright");
const { spawn, execFileSync } = require("child_process");
const fs = require("fs");
const os = require("os");
const path = require("path");
const http = require("http");

const ROOT = path.resolve(__dirname, "..");
const OUT = path.join(ROOT, "target", "bench");
const WWW = path.join(OUT, "www");
const PYTHON = path.join(OUT, "venv", "bin", "python");
const APPS_DIR = path.join(__dirname, "apps");

// How long the page must stay unchanged before it counts as done.
const QUIET_MS = 750;
// The filters typed in turn, one per reaction sample.
const FILTERS = ["web", "tokio", "json-", "data", "zip", "rand", "sql"];

const args = parseArgs(process.argv.slice(2), {
  runs: "3",
  rows: "10000,50000,200000",
  apps: "dappr,stlite,streamlit,shiny,dash",
});
const RUNS = Number(args.runs);
const SIZES = args.rows.split(",").map(Number);

// How each framework is started, and how its filter is committed: Dappr
// reacts as the visitor types; the others when Enter is pressed (the
// filter's `debounce` / `update_on` set so, as a visitor would expect from
// a search box). The time is measured from that moment.
const STATIC_PORT = 8770;
const APPS = {
  dappr: { label: "Dappr", url: () => `http://127.0.0.1:${STATIC_PORT}/dappr/`, commit: "input" },
  stlite: { label: "stlite", url: () => `http://127.0.0.1:${STATIC_PORT}/stlite/`, commit: "enter" },
  streamlit: {
    label: "Streamlit",
    port: 8771,
    commit: "enter",
    url: () => "http://127.0.0.1:8771/",
    command: () => [PYTHON, ["-m", "streamlit", "run", path.join(APPS_DIR, "streamlit", "app.py"),
      "--server.port", "8771", "--server.address", "127.0.0.1", "--server.headless", "true",
      "--browser.gatherUsageStats", "false", "--server.fileWatcherType", "none",
      "--global.developmentMode", "false"]],
  },
  shiny: {
    label: "Shiny",
    port: 8772,
    commit: "enter",
    url: () => "http://127.0.0.1:8772/",
    command: () => [PYTHON, ["-m", "shiny", "run", "--host", "127.0.0.1", "--port", "8772",
      path.join(APPS_DIR, "shiny", "app.py")]],
  },
  dash: {
    label: "Dash",
    port: 8773,
    commit: "enter",
    url: () => "http://127.0.0.1:8773/",
    command: () => [PYTHON, [path.join(APPS_DIR, "dash", "app.py")]],
    env: { PORT: "8773" },
  },
};
const CHOSEN = args.apps.split(",").filter((name) => {
  if (!APPS[name]) throw new Error(`No app named ${name}: ${Object.keys(APPS).join(", ")}`);
  return true;
});

// Runs in the page before its own scripts: notes when the page last
// changed, and when it first showed the text the run waits for.
const WATCH = `
  (() => {
    const b = window.__bench = { last: 0, found: 0, expected: null, t0: 0, dirty: true };
    const watch = () => new MutationObserver(() => { b.last = performance.now(); b.dirty = true; })
      .observe(document.documentElement, { subtree: true, childList: true, attributes: true, characterData: true });
    if (document.documentElement) watch(); else document.addEventListener("readystatechange", watch, { once: true });
    const check = (now) => {
      if (b.dirty && b.expected && !b.found && document.body
          && document.body.textContent.includes(b.expected)) b.found = now;
      b.dirty = false;
      requestAnimationFrame(check);
    };
    requestAnimationFrame(check);
    const start = () => { b.t0 = performance.now(); };
    document.addEventListener("input", (e) => { if (b.commit === "input") start(); }, true);
    document.addEventListener("keydown", (e) => {
      if (b.commit === "enter" && e.key === "Enter") start();
    }, true);
  })();
`;

// Waits until the expected text is shown and the page has stopped changing,
// and returns when it was done, on the page's clock (milliseconds since the
// page began loading).
async function settled(page, timeout = 180000) {
  const handle = await page.waitForFunction((quiet) => {
    const b = window.__bench;
    const now = performance.now();
    if (!b.found || now - b.last < quiet || now - b.found < quiet) return false;
    return Math.max(b.last, b.found);
  }, QUIET_MS, { polling: 100, timeout });
  return handle.jsonValue();
}

async function main() {
  const data = {};
  for (const rows of SIZES) data[rows] = readCrates(path.join(WWW, "data", `crates-${rows}.csv`));

  const server = startProcess("static server", PYTHON,
    ["-m", "http.server", String(STATIC_PORT), "--bind", "127.0.0.1", "--directory", WWW], {});
  let browser = null;
  let results = null;
  try {
    await waitForHttp(`http://127.0.0.1:${STATIC_PORT}/dappr/`);
    browser = await launch();
    results = {
      date: new Date().toISOString(),
      machine: machine(),
      versions: await versions(browser),
      settings: { runs: RUNS, sizes: SIZES, quietMs: QUIET_MS, filters: FILTERS },
      samples: [],
    };
    // What a tab takes with nothing in it, for scale.
    const blank = await browser.newPage();
    await blank.goto(`http://127.0.0.1:${STATIC_PORT}/data/`);
    results.blankTabMemory = await tabMemory(browser);
    await browser.close();
    browser = null;
    for (const name of CHOSEN) {
      for (const rows of SIZES) {
        await measure(name, rows, data[rows], results.samples);
      }
    }
  } finally {
    if (browser) await browser.close();
    await stopProcess(server);
  }

  fs.mkdirSync(path.join(OUT, "results"), { recursive: true });
  const stamp = results.date.slice(0, 19).replace(/[:T]/g, "-");
  const base = path.join(OUT, "results", `results-${stamp}`);
  fs.writeFileSync(`${base}.json`, JSON.stringify(results, null, 2));
  const tables = report(results);
  fs.writeFileSync(`${base}.md`, tables);
  console.log(`\n${tables}\nWritten: ${base}.json and .md`);
}

// Every sample for one framework at one size of data.
async function measure(name, rows, crates, samples) {
  const app = APPS[name];
  const url = `${app.url()}?rows=${rows}`;
  const shown = (filter) => crates.filter((c) => c.includes(filter.toLowerCase())).length;
  const expect = (filter) => `Showing ${shown(filter)} of ${crates.length} crates`;
  const record = (kind, value) => {
    samples.push({ app: name, rows, kind, value });
    console.log(`${app.label.padEnd(9)} ${String(rows).padStart(6)} rows  ${kind.padEnd(13)} ${fmt(kind, value)}`);
  };

  let server = null;
  let browser = null;
  try {
    // Cold: a server just started, and a browser just started, with nothing
    // cached. Memory is measured then, with the app's page the only one.
    for (let run = 0; run < RUNS; run++) {
      if (browser) await browser.close();
      if (server) await stopProcess(server);
      const starting = Date.now();
      server = await startApp(app, rows);
      if (server) record("server start", Date.now() - starting);
      browser = await launch();
      const page = await open(browser, app, url, expect(""));
      record("cold load", await settled(page));
      record("tab memory", await tabMemory(browser));
      if (server) record("server memory", processMemory(server.pid));
      if (run === RUNS - 1) await page.close();
    }

    // Warm: the same browser again, its cache filled, the server running.
    for (let run = 0; run < RUNS; run++) {
      const page = await open(browser, app, url, expect(""));
      record("warm load", await settled(page));
      await page.close();
    }

    // Reaction: a new filter, until the page shows its result.
    const page = await open(browser, app, url, expect(""));
    await settled(page);
    const box = page.getByLabel("Filter by name");
    for (let run = 0; run < RUNS; run++) {
      const filter = FILTERS[run % FILTERS.length];
      await page.evaluate(([expected, commit]) => {
        Object.assign(window.__bench, { expected, commit, found: 0, t0: 0, dirty: true });
      }, [expect(filter), app.commit]);
      await box.fill(filter);
      if (app.commit === "enter") await box.press("Enter");
      const done = await settled(page);
      const t0 = await page.evaluate(() => window.__bench.t0);
      record("reaction", done - t0);
    }
  } finally {
    if (browser) await browser.close();
    if (server) await stopProcess(server);
  }
}

// Chromium as Playwright starts it, without the spare page process it keeps
// ready for the next tab: the only page process is then the app's.
function launch() {
  return chromium.launch({ args: ["--disable-features=SpareRendererForSitePerProcess"] });
}

async function open(browser, app, url, expected) {
  const context = browser.contexts()[0] || await browser.newContext();
  const page = await context.newPage();
  await page.addInitScript(WATCH);
  await page.addInitScript(([expected, commit]) => {
    const set = () => Object.assign(window.__bench, { expected, commit });
    if (window.__bench) set(); else queueMicrotask(set);
  }, [expected, app.commit]);
  await page.goto(url, { waitUntil: "commit" });
  return page;
}

// The memory of the browser's page processes (where the app and its
// workers run), as proportional set size: shared libraries counted once.
async function tabMemory(browser) {
  const cdp = await browser.newBrowserCDPSession();
  const { processInfo } = await cdp.send("SystemInfo.getProcessInfo");
  await cdp.detach();
  const pages = processInfo.filter((p) => p.type === "renderer");
  if (pages.length !== 1) console.warn(`  (${pages.length} page processes; memory is their sum)`);
  return pages.reduce((sum, p) => sum + pss(p.id), 0);
}

function processMemory(pid) {
  let total = pss(pid);
  for (const child of children(pid)) total += processMemory(child);
  return total;
}

function children(pid) {
  try {
    return fs.readFileSync(`/proc/${pid}/task/${pid}/children`, "utf8").trim().split(/\s+/).filter(Boolean).map(Number);
  } catch {
    return [];
  }
}

function pss(pid) {
  try {
    const rollup = fs.readFileSync(`/proc/${pid}/smaps_rollup`, "utf8");
    return Number(/^Pss:\s+(\d+) kB/m.exec(rollup)[1]) * 1024;
  } catch {
    return 0;
  }
}

async function startApp(app, rows) {
  if (!app.command) return null;
  const [command, argv] = app.command();
  const child = startProcess(app.label, command, argv, { BENCH_ROWS: String(rows), ...(app.env || {}) });
  await waitForHttp(app.url());
  return child;
}

const RUNNING = new Set();
for (const signal of ["SIGINT", "SIGTERM"]) {
  process.on(signal, () => {
    for (const child of RUNNING) stopProcess(child);
    process.exit(130);
  });
}

function startProcess(label, command, argv, env) {
  const child = spawn(command, argv, {
    cwd: WWW, // the apps read data/crates-ROWS.csv from here
    env: { ...process.env, ...env },
    stdio: ["ignore", "ignore", "pipe"],
    detached: true,
  });
  let errors = "";
  child.stderr.on("data", (chunk) => { errors = (errors + chunk).slice(-4000); });
  child.on("exit", (code) => {
    RUNNING.delete(child);
    if (code && !child.stopping) console.error(`${label} exited with ${code}:\n${errors}`);
  });
  RUNNING.add(child);
  return child;
}

// Stops a process and what it started, and waits until it is gone, so that
// the next server can have its port.
async function stopProcess(child) {
  child.stopping = true;
  if (child.exitCode !== null || child.signalCode !== null) return;
  const gone = new Promise((resolve) => child.once("exit", resolve));
  try { process.kill(-child.pid, "SIGTERM"); } catch { return; }
  const timer = setTimeout(() => {
    try { process.kill(-child.pid, "SIGKILL"); } catch { /* already gone */ }
  }, 10000);
  await gone;
  clearTimeout(timer);
}

async function waitForHttp(url, timeout = 60000) {
  const start = Date.now();
  while (Date.now() - start < timeout) {
    const ok = await new Promise((resolve) => {
      http.get(url, (res) => { res.resume(); resolve(res.statusCode < 500); }).on("error", () => resolve(false));
    });
    if (ok) return;
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`Nothing answered at ${url}`);
}

// The crates' names, lower case: enough to know what each filter shows.
function readCrates(file) {
  return fs.readFileSync(file, "utf8").trim().split("\n").slice(1).map((line) => line.split(",")[0].toLowerCase());
}

function machine() {
  return {
    cpu: os.cpus()[0].model,
    cores: os.cpus().length,
    memoryGiB: Math.round(os.totalmem() / 2 ** 30),
    os: `${os.type()} ${os.release()}`,
    node: process.version,
  };
}

async function versions(browser) {
  const py = execFileSync(PYTHON, ["-c",
    "import importlib.metadata as m, platform; print(platform.python_version()); " +
    "[print(p, m.version(p)) for p in ['streamlit','dash','shiny','pandas','numpy','pyarrow','plotly','matplotlib']]"],
  { encoding: "utf8" }).trim().split("\n");
  const pkg = (file) => JSON.parse(fs.readFileSync(file, "utf8")).version;
  const dappr = /^version = "([^"]+)"/m.exec(fs.readFileSync(path.join(ROOT, "Cargo.toml"), "utf8"))[1];
  let commit = "";
  try { commit = execFileSync("git", ["-C", ROOT, "rev-parse", "--short", "HEAD"], { encoding: "utf8" }).trim(); } catch { /* not a checkout */ }
  return {
    dappr: `${dappr} (${commit})`,
    stlite: pkg(path.join(path.dirname(fs.realpathSync(path.join(WWW, "stlite", "stlite"))), "package.json")),
    pyodide: pkg(path.join(WWW, "pyodide", "package.json")),
    python: py[0],
    ...Object.fromEntries(py.slice(1).map((line) => line.split(" "))),
    chromium: browser.version(),
  };
}

// ---- The report --------------------------------------------------------

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

function fmt(kind, value) {
  if (value == null) return "–";
  if (kind.includes("memory")) return `${Math.round(value / 2 ** 20)} MB`;
  return value >= 1000 ? `${(value / 1000).toFixed(1)} s` : `${Math.round(value)} ms`;
}

function report(results) {
  const kinds = [
    ["cold load", "Time to first use, first visit"],
    ["warm load", "Time to first use, visiting again"],
    ["reaction", "Reaction to a new filter"],
    ["tab memory", "Memory of the browser tab"],
    ["server memory", "Memory of the server"],
    ["server start", "Server start, until it answers"],
  ];
  const apps = [...new Set(results.samples.map((s) => s.app))];
  const v = results.versions;
  const m = results.machine;
  let out = `Measured ${results.date.slice(0, 10)} on ${m.cpu} (${m.cores} cores, ${m.memoryGiB} GiB), ` +
    `${m.os}, Chromium ${v.chromium}. Medians of ${results.settings.runs} runs.\n\n` +
    `Versions: Dappr ${v.dappr}; Streamlit ${v.streamlit} (stlite ${v.stlite} on Pyodide ${v.pyodide}); ` +
    `Shiny ${v.shiny}; Dash ${v.dash}; Python ${v.python}, pandas ${v.pandas}, numpy ${v.numpy}, ` +
    `pyarrow ${v.pyarrow}, plotly ${v.plotly}, matplotlib ${v.matplotlib}.\n` +
    (results.blankTabMemory ? `\nA tab showing a plain page takes ${fmt("memory", results.blankTabMemory)} on this machine.\n` : "");
  for (const [kind, title] of kinds) {
    const rowsSeen = results.settings.sizes;
    const relevant = apps.filter((a) => results.samples.some((s) => s.app === a && s.kind === kind));
    if (!relevant.length) continue;
    out += `\n### ${title}\n\n| | ${rowsSeen.map((r) => `${r.toLocaleString("en")} rows`).join(" | ")} |\n`;
    out += `|---|${rowsSeen.map(() => "---:").join("|")}|\n`;
    for (const app of relevant) {
      const cells = rowsSeen.map((rows) => {
        const values = results.samples
          .filter((s) => s.app === app && s.rows === rows && s.kind === kind)
          .map((s) => s.value);
        return values.length ? fmt(kind, median(values)) : "–";
      });
      out += `| ${APPS[app].label} | ${cells.join(" | ")} |\n`;
    }
  }
  return out;
}

function parseArgs(argv, defaults) {
  const out = { ...defaults };
  for (let i = 0; i < argv.length; i += 2) {
    const key = argv[i].replace(/^--/, "");
    if (!(key in defaults)) throw new Error(`Unknown option --${key}`);
    out[key] = argv[i + 1];
  }
  return out;
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});

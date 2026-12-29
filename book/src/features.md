# Cargo features

Each heavy part of Dappr is a Cargo feature, so an app only carries the code it
uses.

| Feature | Default | Gives |
|---|---|---|
| `csv` | yes | `DTable::from_csv`, `from_tsv`, `CsvOptions` |
| `json` | yes | `DTable::from_json` |
| `markdown` | yes | `dapp.markdown`, `markdown!(..)` |
| `latex` | yes | `dapp.latex`, `latex!(..)`, math in Markdown |
| `ndarray` | no | `DTable::from_ndarray`, for arrays of `ndarray` 0.17 |
| `sanitize` | no | `sanitized_html`, `Sanitize` |
| `all` | no | all of the above |

To pick features yourself:

```toml
[dependencies]
dappr = { version = "0.1", default-features = false, features = ["csv"] }
```

## What it costs

An app pays (in WebAssembly size) only for what it calls, whatever features are
on. Turning features off mostly saves compile time. As a guide, the release
builds of the examples:

| App | Size of the `.wasm` | Downloaded, gzipped |
|---|---:|---:|
| `hello_dappr` | about 165 KiB | 42 KiB |
| `inputs` | about 300 KiB | 90 KiB |
| `data`: CSV, a table, figures | about 355 KiB | 125 KiB |
| `charts` | about 575 KiB | 200 KiB |
| `prose`: Markdown and LaTeX | about 615 KiB | 220 KiB |
| `html`: it sanitizes | about 1,675 KiB | 590 KiB |

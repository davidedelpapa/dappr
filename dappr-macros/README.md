# dappr-macros

The procedural macros behind [Dappr](https://crates.io/crates/dappr), the
crate for data apps in Rust that run in the browser.

You do not need to depend on this crate: `dappr` re-exports everything in it.
Use it through `dappr`:

- `#[dappr::main]` makes a function the app, run when the page loads.
- `style!` and `style_file!` scope and minify CSS at compile time, and give
  you the class names as constants.

It also carries Dappr's built-in stylesheets: [Pico CSS](https://picocss.com)
and Dappr's own rules.

See the [`dappr` documentation](https://docs.rs/dappr) and the
[repository](https://github.com/davidedelpapa/dappr).

## License

MIT. Pico CSS is MIT-licensed too; its licence is in
`src/assets/vendor/pico.license`.

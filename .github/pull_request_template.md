## What this does

<!-- One concern per PR. Say what changes and why in a few lines, and name
the plan item or issue it closes. A short code sample helps when the API
changes. -->

### What changes

<!-- Grouped, starting with what someone using Dappr sees. -->

### Breaking

<!-- Delete this section if nothing breaks. Otherwise, fill in the table.
The same table goes in CHANGELOG.md under "Changed", marked **Breaking**,
and the commit message gets a `BREAKING CHANGE:` footer with before and
after lines. -->

| Before | After |
|---|---|
| | |

### Docs, examples and screenshots

<!-- Everything besides the code that the change reaches. Tick what was
updated, strike out what does not apply, and say what changed where it is
not obvious. -->

- [ ] `CHANGELOG.md`: an entry under Added, Changed or Removed, with this PR's link
- [ ] Rustdoc of the changed items, with an example
- [ ] The book (`book/src/`): the chapters that use it, the quick reference, `features.md`
- [ ] `README.md`
- [ ] Examples: the code, each README's excerpt and "What it shows", and `examples/README.md`
- [ ] Screenshots retaken where the page looks different: `examples/*/screenshot-{light,dark}.png` and `book/src/images/`
- [ ] `roadmap.md` and `backburner.md`

### Checks

<!-- What ran before opening the PR. CI runs the same on every push. -->

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets --features all -- -D warnings`, and `cargo clippy -p dappr --all-targets --no-default-features -- -D warnings`
- [ ] `cargo doc --no-deps` with `RUSTDOCFLAGS=-D warnings`, with all features and with none
- [ ] `cargo test --workspace --features all` (it checks the book's code and links too), and `cargo test -p dappr --no-default-features --lib --tests`
- [ ] Browser tests: `wasm-pack test --headless --firefox --features all`
- [ ] The examples build for `wasm32-unknown-unknown`
- [ ] `mdbook build book`
- [ ] When the packages or the documentation's setup change: `just release-check`

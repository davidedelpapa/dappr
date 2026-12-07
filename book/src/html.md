# Raw HTML

When nothing else fits, you can put HTML on the page yourself.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.html_static("<p>Made with <strong>Dappr</strong>.</p>");

// or with text!
text!("<em>Also</em> raw HTML", _html);
# }
```

And following a Signal, with a template, like reactive text:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let level = dapp.slider("Level", 1.0, 6.0, 2.0).value();
let tag = level.map(|l| format!("<h{l}>A heading of level {l}</h{l}>"));
dapp.html("{}", tag, Some("<h2>A heading of level 2</h2>"));
# }
```

> Raw HTML is inserted as it is. **Never** give it text from a user, a file or
> an API: that text could run script in your app. For text from outside,
> use [`markdown`](markdown-latex.md), which is safe, or sanitize it.

## Sanitizing

With the `sanitizehtml` feature (see [Cargo features](features.md)), HTML can be
cleaned before it is inserted:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let comment = "<b>Nice!</b> <script>alert('gotcha')</script> <a href='https://example.com'>link</a>";
dapp.sanitized_html_static(comment, Sanitize::Basic);
# }
```

| Level | Keeps |
|---|---|
| `Sanitize::Basic` | formatting, links and lists |
| `Sanitize::Relaxed` | also images and tables |
| `Sanitize::Restricted` | only simple inline formatting |
| `Sanitize::Untrusted` | emphasis and links |
| `Sanitize::RemoveAll` | text only |

`text!("…", _html, Sanitize::Basic)` and `dapp.sanitized_html(template, signal,
initial, level)` do the same.

For most "show what the user wrote" needs, Markdown is simpler: it is safe
without any feature, and users can still format their text.

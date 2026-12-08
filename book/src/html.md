# Raw HTML

When nothing else fits, you can put HTML on the page yourself.

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
dapp.html("<p>Made with <strong>Dappr</strong>.</p>");
# }
```

Like text, it can follow a Signal: give it one, or write one from a
template with [`live!`](signals.md#text-from-a-template-live).

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let level = dapp.slider("Level", 1.0, 6.0, 2.0).value();
let tag = level.map(|l| format!("<h{l}>A heading of level {l}</h{l}>"));
dapp.html(tag);

dapp.html(live!("<p>Level <strong>{}</strong></p>", level));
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
dapp.sanitized_html(comment, Sanitize::Basic);
# }
```

| Level | Keeps |
|---|---|
| `Sanitize::Basic` | formatting, links and lists |
| `Sanitize::Relaxed` | also images and tables |
| `Sanitize::Restricted` | only simple inline formatting |
| `Sanitize::Untrusted` | emphasis and links |
| `Sanitize::RemoveAll` | text only |

It takes a Signal too, and cleans each new value as it comes:

```rust
# use dappr::prelude::*;
# fn demo(dapp: &Dapp) {
let comment = dapp.textarea("Your comment");
dapp.sanitized_html(comment.value(), Sanitize::Basic);
# }
```

For most "show what the user wrote" needs, Markdown is simpler: it is safe
without any feature, and users can still format their text.

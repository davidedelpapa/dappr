# Security

## Reporting a vulnerability

Please report it privately, with GitHub's
[private report form](https://github.com/davidedelpapa/dappr/security/advisories/new),
and not in a public issue. Say what an attacker could do, and how to see it
happen: a small app or a piece of input is best.

You get a first answer within two working days. Once there is a fix, it is
released as a new 0.1.x version and described in the
[CHANGELOG](CHANGELOG.md), with credit to you if you would like it.

## Supported versions

Fixes go into the latest release. Every 0.1.x is compatible with the ones
before it, so `cargo update -p dappr` is enough to get them.

## What Dappr promises

Data can come from anywhere, so these are safe with any text:

- Every label, text, table cell and chart shows what it is given as text, never
  as HTML.
- `markdown` shows HTML as text and drops links that would run a script, and
  LaTeX cannot add markup.
- `link`, and the links in a table, open only web, mail and same-site addresses.
- `sanitized_html` keeps only the tags and attributes of its level, except with
  `Sanitize::None`, which keeps everything.

A way around any of these is a vulnerability.

These show what they are given as it is, and are for content that is part of
your app: `html`, `markdown_with_html`, `svg`, `style`, and the links of the nav
bar.

A Dappr app is a web page, and all of it can be read by whoever opens it. A key
or a password compiled into an app, or fetched by it, is not a secret.

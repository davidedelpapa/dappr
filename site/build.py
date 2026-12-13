#!/usr/bin/env python3
"""Builds dappr.dev into site/dist.

- The front page, with the demo app's source written into it (highlighted),
  the two marks it picks from, and the examples gallery taken from
  examples/README.md;
- the stylesheets every Dappr app gets (Pico and dappr.css), which the page
  uses too;
- the demo app, at /demo/;
- each example, live at /examples/<name>/, with its screenshots, a bar
  leading back to the site and to its source, and a title, description and
  preview image for links to it;
- the book, at /book/;
- a 404 page, and the _headers file Cloudflare reads (see wrangler.toml).

Needs Trunk and mdBook. Run from anywhere:

    python3 site/build.py             # everything
    python3 site/build.py --page      # the front page and the demo only
"""
import html
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
DIST = SITE / "dist"
ASSETS = ROOT / "dappr-macros" / "src" / "assets"

KEYWORDS = {
    "as", "break", "const", "continue", "crate", "else", "enum", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
    "pub", "ref", "return", "self", "Self", "static", "struct", "super",
    "trait", "true", "type", "use", "where", "while",
}

TOKEN = re.compile(
    r"(?P<com>//[^\n]*)"
    r"|(?P<str>\"(?:\\.|[^\"\\])*\")"
    r"|(?P<attr>#\[[^\]]*\])"
    r"|(?P<mac>[a-z_][a-z0-9_]*!)"
    r"|(?P<num>\b\d[\d_]*(?:\.\d+)?\b)"
    r"|(?P<word>\b[A-Za-z_][A-Za-z0-9_]*\b)"
)


def highlight(source: str) -> str:
    """Rust source as HTML, with spans for the code colours in site.css."""
    out, last = [], 0
    for match in TOKEN.finditer(source):
        out.append(html.escape(source[last:match.start()], quote=False))
        text = html.escape(match.group(), quote=False)
        kind = match.lastgroup
        if kind == "word":
            word = match.group()
            if word in KEYWORDS:
                kind = "kw"
            elif word[0].isupper():
                kind = "ty"
            else:
                kind = None
        css = {"com": "com", "str": "lit", "num": "lit", "attr": "mac",
               "mac": "mac", "kw": "kw", "ty": "ty"}.get(kind)
        out.append(f'<span class="tok-{css}">{text}</span>' if css else text)
        last = match.end()
    out.append(html.escape(source[last:], quote=False))
    return "".join(out).rstrip("\n")


def examples() -> list[dict]:
    """The examples, in the order and words of examples/README.md."""
    readme = (ROOT / "examples" / "README.md").read_text()
    found = re.finditer(
        r'<a href="(\w+)/"><picture>.*?<img alt="([^"]*)".*?'
        r'<b><a href="\w+/">([^<]*)</a></b><br>\n([^<]*)<br>',
        readme,
        re.S,
    )
    return [
        {"name": m[1], "alt": m[2], "title": m[3], "text": m[4].strip()}
        for m in found
    ]


def gallery(items: list[dict]) -> str:
    cards = []
    for item in items:
        name = item["name"]
        cards.append(
            f'<li><a href="/examples/{name}/">'
            f'<picture><source media="(prefers-color-scheme: dark)" '
            f'srcset="/examples/{name}/screenshot-dark.png">'
            f'<img src="/examples/{name}/screenshot-light.png" alt="{item["alt"]}" '
            f'loading="lazy" width="800" height="500"></picture>'
            f'<strong>{html.escape(item["title"])}</strong>'
            f'<span>{html.escape(item["text"])}</span></a></li>'
        )
    return "\n      ".join(cards)


REPO = "https://github.com/davidedelpapa/dappr"
SITE_URL = "https://dappr.dev"

# The bar at the top of each example. It has its own small stylesheet: the
# app's (Pico's) arrives with the app, after the page has drawn. Next to a
# sidebar the page is a grid, which the bar spans.
EXAMPLE_BAR_STYLE = """<style>
.dappr-site-bar{grid-column:1/-1;display:flex;flex-wrap:wrap;align-items:center;gap:6px 22px;
padding:10px 20px;border-bottom:1px solid #e7eaf0;background:#fff;
font:15px/1.4 system-ui,-apple-system,"Segoe UI",Roboto,sans-serif}
.dappr-site-bar a{color:#0172ad;text-decoration:none}
.dappr-site-bar a:hover{text-decoration:underline}
.dappr-site-bar .home{display:inline-flex;align-items:center;gap:7px;color:#2d3138;
font-size:17px;font-weight:700;letter-spacing:-.02em}
.dappr-site-bar .home:hover{text-decoration:none}
.dappr-site-bar img{width:24px;height:24px}
.dappr-site-bar .source{margin-left:auto}
@media (prefers-color-scheme:dark){:root:not([data-theme=light]) .dappr-site-bar{background:#13171f;border-color:#202632}
:root:not([data-theme=light]) .dappr-site-bar a{color:#01aaff}
:root:not([data-theme=light]) .dappr-site-bar .home{color:#f0f1f3}}
[data-theme=dark] .dappr-site-bar{background:#13171f;border-color:#202632}
[data-theme=dark] .dappr-site-bar a{color:#01aaff}
[data-theme=dark] .dappr-site-bar .home{color:#f0f1f3}
</style>"""


def wrap_example(page: str, item: dict) -> str:
    """An example's built page, with the site's bar, and a title,
    description and preview image of its own."""
    name, title, text = item["name"], html.escape(item["title"]), html.escape(item["text"])
    url = f"{SITE_URL}/examples/{name}/"
    head = f"""<title>{title} | Dappr examples</title>
<meta name="description" content="{text}">
<meta property="og:title" content="{title} | Dappr examples">
<meta property="og:description" content="{text}">
<meta property="og:url" content="{url}">
<meta property="og:image" content="{url}screenshot-light.png">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
{EXAMPLE_BAR_STYLE}
"""
    bar = f"""<div class="dappr-site-bar" role="navigation" aria-label="Dappr site">
<a class="home" href="/"><img src="/favicon.svg" alt="">dappr</a>
<a href="/#examples">All examples</a>
<a class="source" href="{REPO}/tree/main/examples/{name}">Source on GitHub</a>
</div>
"""
    page = re.sub(r"<title>.*?</title>\s*", "", page, count=1, flags=re.S)
    if page.count("</head>") != 1 or len(re.findall(r"<body[^>]*>", page)) != 1:
        raise SystemExit(f"examples/{name}: unexpected index.html from Trunk")
    page = page.replace("</head>", head + "</head>")
    return re.sub(r"(<body[^>]*>)", lambda m: m.group(1) + "\n" + bar, page, count=1)


def run(*command: str, cwd: Path) -> None:
    print("+", " ".join(command), flush=True)
    subprocess.run(command, cwd=cwd, check=True)


def main() -> None:
    page_only = "--page" in sys.argv[1:]
    if DIST.exists():
        shutil.rmtree(DIST)
    (DIST / "css").mkdir(parents=True)

    marks = "".join((SITE / f"mark-{name}.svg").read_text().strip() for name in ("tie", "gentleman"))
    page = (SITE / "index.html").read_text()
    page = page.replace("<!-- demo-source -->", highlight((SITE / "demo" / "src" / "lib.rs").read_text()))
    page = page.replace("<!-- marks -->", marks)
    items = examples()
    page = page.replace("<!-- examples -->", gallery(items))
    (DIST / "index.html").write_text(page)
    (DIST / "404.html").write_text((SITE / "404.html").read_text().replace("<!-- marks -->", marks))

    for name in ("site.css", "favicon.svg", "_headers"):
        shutil.copy(SITE / name, DIST / name)
    shutil.copy(ASSETS / "vendor" / "pico.min.css", DIST / "css")
    shutil.copy(ASSETS / "dappr.css", DIST / "css")

    run("trunk", "build", "--release", "--dist", str(DIST / "demo"), "--public-url", "/demo/",
        cwd=SITE / "demo")

    for item in items:
        name = item["name"]
        target = DIST / "examples" / name
        if not page_only:
            run("trunk", "build", "--release", "--dist", str(target),
                "--public-url", f"/examples/{name}/", cwd=ROOT / "examples" / name)
            index = target / "index.html"
            index.write_text(wrap_example(index.read_text(), item))
        target.mkdir(parents=True, exist_ok=True)
        for shot in (ROOT / "examples" / name).glob("screenshot-*.png"):
            shutil.copy(shot, target)

    if not page_only:
        run("mdbook", "build", "book", "-d", str(DIST / "book"), cwd=ROOT)
    print(f"Built {DIST}")


if __name__ == "__main__":
    main()

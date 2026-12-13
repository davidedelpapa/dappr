#!/usr/bin/env python3
"""Builds dappr.dev into site/dist.

- The front page, with the demo app's source written into it (highlighted),
  the two marks it picks from, and the examples gallery taken from
  examples/README.md;
- the stylesheets every Dappr app gets (Pico and dappr.css), which the page
  uses too;
- the demo app, at /demo/;
- each example, live at /examples/<name>/, with its screenshots;
- the book, at /book/.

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

    for name in ("site.css", "favicon.svg"):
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
        target.mkdir(parents=True, exist_ok=True)
        for shot in (ROOT / "examples" / name).glob("screenshot-*.png"):
            shutil.copy(shot, target)

    if not page_only:
        run("mdbook", "build", "book", "-d", str(DIST / "book"), cwd=ROOT)
    print(f"Built {DIST}")


if __name__ == "__main__":
    main()

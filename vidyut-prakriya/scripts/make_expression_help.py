#!/usr/bin/env python3
"""Converts examples/lisp_expression.md to the self-contained www/expression_help.html.

The web app links to the result from its Advanced tab with a relative URL, so the page lives next
to www/index.html.

Usage (from vidyut-prakriya/):

    pip install markdown
    python3 scripts/make_expression_help.py

Run it again whenever examples/lisp_expression.md changes.
"""
import html
import re
import sys
import unicodedata
from pathlib import Path

try:
    import markdown
except ImportError:
    sys.exit("This script needs the `markdown` package: pip install markdown")

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "examples" / "lisp_expression.md"
OUTPUT = ROOT / "www" / "expression_help.html"

CSS = """
:root {
  /* The colors of www/static/vidyut-theme.css, which the page links, so the light and the dark look
     (and the choice made in the demo page) come from that file. Each fallback is the light value,
     so the page also looks right without the file. */
  --bg: var(--vt-page-bg, #fbf7ea); --fg: var(--vt-card-head-fg, #3b2f14); --muted: var(--vt-muted, #64748b);
  --border: var(--vt-pill-line, #e2d3a6); --head: var(--vt-card-head-bg, #e6d9b8);
  --code-bg: var(--vt-pill-bg, #f6eed6); --link: var(--vt-prose-link, #7a5a24);
  --accent: var(--vt-card-head-fg, #3b2f14); --zebra: var(--vt-pill-bg, #f6eed6);
  --rule: var(--vt-btn-ring, #d8c693);
}
* { box-sizing: border-box; }
html { scroll-behavior: smooth; }
body {
  margin: 0; background: var(--bg); color: var(--fg); line-height: 1.6; font-size: 17px;
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, "Noto Sans", "Noto Sans Devanagari",
    sans-serif;
}
header.bar {
  position: sticky; top: 0; z-index: 10; background: var(--head);
  border-bottom: 1px solid var(--border); padding: 0.6rem 1rem; font-size: 0.95rem;
}
header.bar a { color: var(--link); text-decoration: none; font-weight: 600; }
header.bar a:hover { text-decoration: underline; }
main { max-width: 62rem; margin: 0 auto; padding: 1rem 1.25rem 4rem; }
h1 { font-size: 2rem; font-weight: 600; margin: 1.2rem 0 0.8rem; color: var(--accent); }
h2 {
  font-size: 1.5rem; font-weight: 500; margin: 2.4rem 0 0.8rem; padding-bottom: 0.25rem;
  border-bottom: 2px solid var(--rule); color: var(--accent);
}
h3 { font-size: 1.2rem; font-weight: 500; margin: 1.8rem 0 0.6rem; color: var(--accent); }
h2, h3 { scroll-margin-top: 3.5rem; }
a { color: var(--link); text-decoration: underline; }
.headerlink { visibility: hidden; margin-left: 0.4rem; text-decoration: none; color: var(--muted); }
h2:hover .headerlink, h3:hover .headerlink { visibility: visible; }
p, li { max-width: 52rem; }
code, pre {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, "Noto Sans Mono", "Noto Sans Devanagari",
    monospace;
}
code {
  background: var(--code-bg); border: 1px solid var(--border); border-radius: 4px;
  padding: 0.05em 0.35em; font-size: 0.9em; overflow-wrap: anywhere;
}
pre {
  background: var(--code-bg); border: 1px solid var(--border); border-radius: 6px;
  padding: 0.8rem 1rem; overflow-x: auto; font-size: 0.9rem; line-height: 1.45;
}
a code { color: var(--link); }
pre code { background: none; border: 0; padding: 0; font-size: inherit; overflow-wrap: normal; }
table {
  border-collapse: collapse; margin: 1rem 0; display: block; overflow-x: auto; max-width: 100%;
}
th, td { border: 1px solid var(--border); padding: 0.4rem 0.7rem; text-align: left; vertical-align: top; }
th { background: var(--head); }
tbody tr:nth-child(even) { background: var(--zebra); }
ul, ol { padding-left: 1.5rem; }
li { margin: 0.25rem 0; }
@media (max-width: 40rem) { body { font-size: 16px; } main { padding: 0.5rem 0.8rem 3rem; } }
"""

# Sets data-theme from the choice of the demo page (www/static/theme-mode.js, THEME_BOOT_SCRIPT, which
# a test keeps equal to this), before the page is drawn.
BOOT_SCRIPT = (
    'try{var m=localStorage.getItem("vidyut-theme");'
    'if(m==="light"||m==="dark")document.documentElement.setAttribute("data-theme",m)}catch(e){}'
)

TEMPLATE = """<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <meta name="color-scheme" content="light dark">
  <title>{title}</title>
  <script>{boot}</script>
  <link rel="stylesheet" href="static/vidyut-theme.css">
  <style>{css}</style>
</head>
<body>
<header class="bar"><a href="index.html">&larr; Back to Vidyullekha</a></header>
<main>
{body}
</main>
</body>
</html>
"""


def github_slug(value, separator="-"):
    """Makes heading ids the way GitHub does, so that the document's own contents list works.

    Lowercases, drops everything except letters, digits, spaces, hyphens and underscores (and
    combining marks, so that `kṛdantas` keeps its dot), and turns spaces into hyphens.
    """
    value = unicodedata.normalize("NFC", value).lower()
    kept = []
    for ch in value:
        category = unicodedata.category(ch)
        if ch in " -_" or category[0] in "LN" or category[0] == "M":
            kept.append(ch)
    return "".join(kept).strip().replace(" ", separator)


def main():
    text = SOURCE.read_text(encoding="utf-8")
    md = markdown.Markdown(
        extensions=["tables", "fenced_code", "toc", "sane_lists"],
        extension_configs={"toc": {"slugify": github_slug, "permalink": "¶"}},
    )
    body = md.convert(text)

    # Every in-page link should have a target.
    ids = set(re.findall(r'id="([^"]+)"', body))
    for href in re.findall(r'href="#([^"]+)"', body):
        if href not in ids:
            print(f"warning: no heading for link #{href}", file=sys.stderr)

    title_match = re.search(r"<h1[^>]*>(.*?)</h1>", body, re.S)
    title = html.unescape(re.sub(r"<[^>]+>", "", title_match.group(1))) if title_match else "Help"
    # The permalink glyph is part of the heading text, so remove it from the title.
    title = title.replace("¶", "").strip()

    OUTPUT.write_text(
        TEMPLATE.format(title=html.escape(title), css=CSS, body=body, boot=BOOT_SCRIPT), encoding="utf-8"
    )
    print(f"wrote {OUTPUT.relative_to(ROOT)} ({OUTPUT.stat().st_size} bytes)")


if __name__ == "__main__":
    main()

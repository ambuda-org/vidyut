#!/usr/bin/env python3
"""Writes the sutra coverage table into the About tab of www/index.html.

A sutra is counted if the derivation code in src/ cites it, or one of its varttikas, by number.
This doesn't mean that the sutra is fully implemented, and some sutras work without being cited.
Comments, tests, and files that only list words or describe arguments don't count. Neither do
numbers from other texts, such as `Kashika("...")`.

This is stricter than scripts/check_rule_coverage.py, so their numbers differ.

Usage (from vidyut-prakriya/):

    python3 scripts/make_coverage_table.py

Run it again whenever rules are added.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "src"
SUTRAPATHA = ROOT / "data" / "sutrapatha.tsv"
OUTPUT = ROOT / "www" / "index.html"

BEGIN = "<!-- BEGIN coverage table (scripts/make_coverage_table.py) -->"
END = "<!-- END coverage table -->"

# Files that name sutras without deriving anything with them.
SKIPPED_FILES = {"args/taddhita.rs", "ganapatha.rs", "vyakarana_lisp_wrap.rs"}
# `Rule` variants whose numbers don't refer to the Ashtadhyayi.
OTHER_TEXTS = r"(?:Dhatupatha|Unadipatha|UP|Linganushasana|Phit|Kashika|Kaumudi)\s*\(\s*$"


def read_sutras():
    """Returns the codes of all sutras in the Ashtadhyayi."""
    codes = set()
    for line in SUTRAPATHA.read_text(encoding="utf-8").splitlines():
        code = line.split("\t")[0]
        if re.fullmatch(r"\d\.\d\.\d+", code):
            codes.add(code)
    return codes


def read_cited_codes():
    """Returns the codes that the derivation code cites."""
    codes = set()
    for path in SRC.rglob("*.rs"):
        if path.relative_to(SRC).as_posix() in SKIPPED_FILES:
            continue
        text = path.read_text(encoding="utf-8")
        # Remove the test module and comments.
        tests = re.search(r"#\[cfg\(test\)\]\s*\n\s*(?:pub )?mod ", text)
        if tests:
            text = text[: tests.start()]
        text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
        text = re.sub(r"(^|\s)//.*$", r"\1", text, flags=re.M)

        for m in re.finditer(r'"(\d\.\d\.\d+)(?:\.\d+)*[a-z]?"', text):
            if not re.search(OTHER_TEXTS, text[max(0, m.start() - 40) : m.start()]):
                codes.add(m.group(1))
    return codes


def percent(part, whole):
    return f"{100 * part / whole:.1f}%"


def make_table(sutras, cited):
    cell = '<td class="border border-vt-line px-2 py-1 text-right whitespace-nowrap">'
    head = '<th class="border border-vt-line px-2 py-1 text-right whitespace-nowrap">'
    label = '<th scope="row" class="border border-vt-line px-2 py-1 text-left">'

    rows = []
    for adhyaya in range(1, 9):
        counts = []
        for pada in range(1, 5):
            prefix = f"{adhyaya}.{pada}."
            in_pada = {c for c in sutras if c.startswith(prefix)}
            counts.append((len(in_pada & cited), len(in_pada)))
        done = sum(c for c, _ in counts)
        total = sum(t for _, t in counts)
        cells = "".join(f"{cell}{c}/{t}</td>" for c, t in counts)
        rows.append(
            f"<tr>{label}{adhyaya}</th>{cells}"
            f"{cell}{done}/{total}</td>{cell}{percent(done, total)}</td></tr>"
        )

    done = len(sutras & cited)
    foot = (
        f'<tr class="font-bold bg-vt-pill-hover text-vt-card-head-fg">{label}Total</th>'
        f'<td class="border border-vt-line px-2 py-1" colspan="4"></td>'
        f"{cell}{done}/{len(sutras)}</td>{cell}{percent(done, len(sutras))}</td></tr>"
    )

    names = ["Adhyaya", "Pada 1", "Pada 2", "Pada 3", "Pada 4", "Total", "Coverage"]
    header = "".join(f'{head}{n}</th>' for n in names).replace("text-right", "text-left", 1)

    lines = [
        '<div class="overflow-x-auto">',
        '  <table class="w-full border-collapse text-sm">',
        f'    <thead class="bg-vt-card-head-bg text-vt-card-head-fg"><tr>{header}</tr></thead>',
        "    <tbody>",
        *(f"      {row}" for row in rows),
        "    </tbody>",
        f"    <tfoot>{foot}</tfoot>",
        "  </table>",
        "</div>",
    ]
    return lines


def main():
    page = OUTPUT.read_text(encoding="utf-8")
    pattern = re.compile(
        rf"^([ \t]*){re.escape(BEGIN)}\n.*?^[ \t]*{re.escape(END)}$", flags=re.S | re.M
    )
    match = pattern.search(page)
    if not match:
        sys.exit(f"Could not find the coverage table markers in {OUTPUT}")

    sutras = read_sutras()
    cited = read_cited_codes()
    indent = match.group(1)
    block = "\n".join(indent + line for line in [BEGIN, *make_table(sutras, cited), END])
    OUTPUT.write_text(page[: match.start()] + block + page[match.end() :], encoding="utf-8")

    done = len(sutras & cited)
    print(f"{done}/{len(sutras)} sutras ({percent(done, len(sutras))}) written to {OUTPUT}")


if __name__ == "__main__":
    main()

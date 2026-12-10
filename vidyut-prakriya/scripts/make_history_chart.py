#!/usr/bin/env python3
"""Writes the coverage history charts into the About tab of www/index.html.

The data is scripts/coverage-test-stats.csv: one row for each snapshot of the `main` branch, and a
last row for a working branch. The charts are two stacked line charts in one inline SVG, with the
sutras covered on top and the tests passed below. The last point is drawn hollow because it is a
branch that is not merged.

Usage (from vidyut-prakriya/):

    python3 scripts/make_history_chart.py

Run it again after the CSV changes. The block goes between two markers, which must already be in
www/index.html.
"""
import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CSV = ROOT / "scripts" / "coverage-test-stats.csv"
OUTPUT = ROOT / "www" / "index.html"

BEGIN = "<!-- BEGIN history chart (scripts/make_history_chart.py) -->"
END = "<!-- END history chart -->"

MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split()

# Geometry of the SVG, in its own units.
WIDTH = 760
LEFT, RIGHT = 56, 24
PLOT_H = 130
TOP_PAD = 26
GAP = 62
X_LABELS_H = 58

# The colors are CSS classes (hc-*) whose rules, in the `<style>` of the SVG, read the variables of
# www/static/vidyut-theme.css, so the chart follows the light and dark look. The fallback of each
# variable is its light value in that file. A line of the first chart is `a` and of the second `b`.
STYLE = """<style>
.hc-text { fill: var(--vt-fg, #000000); }
.hc-muted { fill: var(--vt-muted, #64748b); }
.hc-grid { stroke: var(--vt-line, #e2e8f0); }
.hc-surface { fill: var(--vt-surface, #ffffff); }
.hc-line-a { stroke: var(--vt-chart-a, #2563eb); fill: none; }
.hc-line-b { stroke: var(--vt-chart-b, #059669); fill: none; }
.hc-dot-a { fill: var(--vt-chart-a, #2563eb); stroke: var(--vt-chart-a, #2563eb); }
.hc-dot-b { fill: var(--vt-chart-b, #059669); stroke: var(--vt-chart-b, #059669); }
.hc-hollow-a { fill: var(--vt-surface, #ffffff); stroke: var(--vt-chart-a, #2563eb); }
.hc-hollow-b { fill: var(--vt-surface, #ffffff); stroke: var(--vt-chart-b, #059669); }
.hc-ring-c { fill: none; stroke: var(--vt-chart-c, #dc2626); }
.hc-text-c { fill: var(--vt-chart-c, #dc2626); }
</style>"""


def read_rows():
    rows = []
    with CSV.open(encoding="utf-8", newline="") as f:
        for r in csv.DictReader(f):
            rows.append(
                {
                    "label": label(r["snapshot"], r["branch"]),
                    "branch": r["branch"],
                    "covered": int(r["sutras_covered"]),
                    "total": int(r["sutras_total"]),
                    "percent": r["coverage_percent"],
                    "passed": int(r["tests_passed"]),
                    "failed": int(r["tests_failed"]),
                }
            )
    return rows


def label(snapshot, branch):
    """Returns the x-axis label of a row, such as `Jan 2023`."""
    m = re.match(r"(\d{4})-(\d\d)", snapshot)
    if not m:
        # The branch that is being worked on. The CSV has its name, but the chart says WIP.
        return "WIP"
    if "head" in snapshot:
        return "main head"
    return f"{MONTHS[int(m.group(2)) - 1]} {m.group(1)}"


def nice_max(value):
    """Returns a round number at or above `value`, and its step."""
    for step in (100, 200, 250, 500, 1000, 2000, 5000):
        top = -(-value // step) * step
        if top / step <= 5:
            return top, step
    return value, value


def chart(rows, key, y0, color, title, fmt, sub):
    """Returns the SVG parts of one line chart whose plot starts at `y0`."""
    n = len(rows)
    x = lambda i: LEFT + i * (WIDTH - LEFT - RIGHT) / (n - 1)
    top, step = nice_max(max(r[key] for r in rows))
    y = lambda v: y0 + PLOT_H - v / top * PLOT_H

    out = [f'<text x="{LEFT}" y="{y0 - 12}" font-weight="bold" font-size="14" class="hc-text">{title}</text>']
    for v in range(0, top + 1, step):
        out.append(f'<line x1="{LEFT}" y1="{y(v):.1f}" x2="{WIDTH - RIGHT}" y2="{y(v):.1f}" class="hc-grid"/>')
        out.append(
            f'<text x="{LEFT - 8}" y="{y(v) + 4:.1f}" text-anchor="end" font-size="11" class="hc-muted">{v}</text>'
        )

    # The `main` rows are joined by a line. The branch point is joined by a dashed line.
    main = [i for i, r in enumerate(rows) if r["branch"] == "main"]
    pts = " ".join(f"{x(i):.1f},{y(rows[i][key]):.1f}" for i in main)
    out.append(f'<polyline points="{pts}" class="hc-line-{color}" stroke-width="2"/>')
    if len(main) < n:
        a, b = main[-1], n - 1
        out.append(
            f'<line x1="{x(a):.1f}" y1="{y(rows[a][key]):.1f}" x2="{x(b):.1f}" y2="{y(rows[b][key]):.1f}" '
            f'class="hc-line-{color}" stroke-width="2" stroke-dasharray="4 3"/>'
        )

    for i, r in enumerate(rows):
        cx, cy = x(i), y(r[key])
        dot = f"hc-dot-{color}" if r["branch"] == "main" else f"hc-hollow-{color}"
        out.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="4" class="{dot}" stroke-width="2"/>')
        # The first and last labels are kept inside the chart.
        anchor, lx, ly = "middle", cx, cy - 9
        if i == 0:
            anchor, lx = "start", cx - 4
        elif i == n - 1:
            # Below the point, so that it clears the label of the point before it.
            anchor, lx, ly = "end", cx + 4, cy + 18
        out.append(
            f'<text x="{lx:.1f}" y="{ly:.1f}" text-anchor="{anchor}" font-size="10" class="hc-text">'
            f"{fmt(r)}</text>"
        )
        if key == "passed" and r["failed"]:
            out.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="8" class="hc-ring-c" stroke-width="2"/>')
            out.append(
                f'<text x="{cx:.1f}" y="{cy + 22:.1f}" text-anchor="middle" font-size="10" class="hc-text-c">'
                f"{r['failed']} failed</text>"
            )
    out.append(f'<text x="{WIDTH - RIGHT}" y="{y0 - 12}" text-anchor="end" font-size="11" class="hc-muted">{sub}</text>')
    return out


def make_chart(rows):
    n = len(rows)
    y1 = TOP_PAD + 14
    y2 = y1 + PLOT_H + GAP
    height = y2 + PLOT_H + X_LABELS_H
    x = lambda i: LEFT + i * (WIDTH - LEFT - RIGHT) / (n - 1)

    first, last = rows[0], rows[-1]
    desc = (
        f"Sutras covered rose from {first['covered']} ({first['percent']}%) in {first['label']} to "
        f"{rows[-2]['covered']} ({rows[-2]['percent']}%) on the main branch. Tests passed rose from "
        f"{first['passed']} to {rows[-2]['passed']}. The work in progress (WIP, an unmerged branch) has {last['covered']} sutras "
        f"({last['percent']}%) and {last['passed']} tests."
    )
    parts = [
        f'<svg viewBox="0 0 {WIDTH} {height}" xmlns="http://www.w3.org/2000/svg" role="img" '
        f'aria-labelledby="history-title history-desc" class="w-full h-auto" '
        f'font-family="ui-sans-serif, system-ui, sans-serif">',
        '<title id="history-title">Sutra coverage and tests over time</title>',
        f'<desc id="history-desc">{desc}</desc>',
        STYLE,
    ]
    parts += chart(
        rows, "covered", y1, "a", "Sutras covered",
        lambda r: f"{r['covered']} ({r['percent']}%)", f"of {rows[0]['total']}",
    )
    parts += chart(
        rows, "passed", y2, "b", "Tests passed", lambda r: str(r["passed"]), "not ignored"
    )

    base = y2 + PLOT_H
    for i, r in enumerate(rows):
        lab = r["label"]
        parts.append(
            f'<text x="{x(i):.1f}" y="{base + 16}" text-anchor="end" font-size="11" class="hc-muted" '
            f'transform="rotate(-30 {x(i):.1f} {base + 16})">{lab}</text>'
        )
    parts.append("</svg>")
    return parts


def main():
    page = OUTPUT.read_text(encoding="utf-8")
    pattern = re.compile(
        rf"^([ \t]*){re.escape(BEGIN)}\n.*?^[ \t]*{re.escape(END)}$", flags=re.S | re.M
    )
    match = pattern.search(page)
    if not match:
        sys.exit(f"Could not find the history chart markers in {OUTPUT}")

    rows = read_rows()
    indent = match.group(1)
    body = [
        '<div class="my-4">',
        *["  " + p for p in make_chart(rows)],
        '  <p class="text-sm text-vt-muted mt-1">Snapshots of the <code>main</code> branch (solid '
        "points), and the working branch, which is not merged (hollow point, dashed line). Tests "
        "are those that are not ignored.</p>",
        "</div>",
    ]
    block = "\n".join(indent + line for line in [BEGIN, *body, END])
    OUTPUT.write_text(page[: match.start()] + block + page[match.end() :], encoding="utf-8")
    print(f"{len(rows)} rows written to {OUTPUT}")


if __name__ == "__main__":
    main()

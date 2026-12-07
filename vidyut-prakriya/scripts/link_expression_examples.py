#!/usr/bin/env python3
"""Links the expressions in the example tables of examples/lisp_expression.md to the web app.

In every table headed `| Expression | Forms |`, the expression in the first column becomes a link
to `index.html?tab=advanced&lisp=<escaped expression>`. The link is relative because
www/expression_help.html lives next to www/index.html. Rows that are already links are left
alone, so the script can be run again whenever the examples change.

Usage (from vidyut-prakriya/):

    python3 scripts/link_expression_examples.py
    python3 scripts/make_expression_help.py
"""
import re
import sys
from pathlib import Path
from urllib.parse import quote

SOURCE = Path(__file__).resolve().parent.parent / "examples" / "lisp_expression.md"
HEADER = "| Expression | Forms |"
ROW = re.compile(r"^\| `(\([^`]*)` \|(.*)$")


def link(expr):
    # `quote` with no safe characters escapes spaces, parentheses, `~`, `\`, `^`, `&`, `+`, `#`.
    return f"[`{expr}`](index.html?tab=advanced&lisp={quote(expr, safe='')})"


def main():
    lines = SOURCE.read_text(encoding="utf-8").split("\n")
    in_table = False
    linked = 0
    for i, line in enumerate(lines):
        if line.strip() == HEADER:
            in_table = True
        elif not line.startswith("|"):
            in_table = False
        elif in_table:
            m = ROW.match(line)
            if m:
                lines[i] = f"| {link(m.group(1))} |{m.group(2)}"
                linked += 1
            elif re.match(r"^\| `\(", line):
                print(f"warning: line {i + 1} not linked: {line}", file=sys.stderr)
    SOURCE.write_text("\n".join(lines), encoding="utf-8")
    print(f"linked {linked} expressions")


if __name__ == "__main__":
    main()

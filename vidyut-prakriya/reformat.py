#!/usr/bin/env python3
"""Turns a side-by-side `diff` of the tinanta/krdanta reports into Markdown tables.

Usage: reformat.py all-krt-tin-anta-diff.txt > diffs.md

The input has a `Tinantas` line and a `Krdantas` line, each followed by the lines of a
`diff -y` of two reports. Each report line is `value,upadesha,gana,number,...`. The output has one
table per section with the columns "Derivation for", "After" and "Before".

A derivation is paired by its place in the dhatupatha (the gana and the number) and by the
remaining fields, not by the spelling of its upadesha. So a dhatu whose upadesha was changed
(`qIN` to `qI\\N`) still gets one row, which shows both spellings.
"""
import sys

SECTIONS = ("Tinantas", "Krdantas")


def openfile(fname):
    try:
        with open(fname, "r", encoding="utf-8") as file:
            return file.readlines()
    except FileNotFoundError:
        print("File not found.", file=sys.stderr)
    except IOError as e:
        print(f"I/O error occurred: {e}", file=sys.stderr)
    return []


def parse_report_line(text):
    """Returns `(value, fields)` for `value,upadesha,gana,...`, or `None` if it is too short.

    `fields` starts with the upadesha.
    """
    flds = text.replace(" ", "").split(",")
    if len(flds) <= 2:
        return None
    value = flds[0].replace("|", " , ")
    return value, flds[1:]


class Section:
    """The rows of one section, each with the value that each side has for it."""

    def __init__(self, name):
        self.name = name
        # The derivations in the order that they were first seen, by key.
        self.rows = {}

    def add(self, side, parsed, line_number):
        """Records the value of `parsed` for `side` (`"A"` for After, `"B"` for Before`)."""
        if parsed is None:
            return
        value, fields = parsed
        # The upadesha is not part of the key. Its spelling can differ between the two sides.
        key = tuple(fields[1:])
        row = self.rows.setdefault(key, {"line": line_number, "A": [], "B": []})
        row[side].append((value, fields[0]))

    def table(self):
        lines = [
            f"#### {self.name}",
            "|Derivation for | After | Before |",
            "|---------------|---------|-------|",
        ]
        for key, row in sorted(self.rows.items(), key=lambda kv: kv[1]["line"]):
            rest = ", ".join(key)
            # A key that is in the input more than once pairs up in the order it appears.
            for i in range(max(len(row["A"]), len(row["B"]))):
                a = row["A"][i] if i < len(row["A"]) else None
                b = row["B"][i] if i < len(row["B"]) else None
                upadesha = (a or b)[1]
                if a and b and a[1] != b[1]:
                    upadesha = f"{a[1]} (was {b[1]})"
                a_value = a[0] if a else "-"
                b_value = b[0] if b else "-"
                lines.append(f"| {upadesha}, {rest} | {a_value} | {b_value} |")
        return lines


def reformat(lines):
    """Returns the lines of the Markdown for the lines of a side-by-side diff."""
    out = []
    section = None

    def finish():
        if section is not None:
            out.extend(section.table())

    for number, line in enumerate(lines):
        line = line.replace("\t", " ").replace("\n", "")
        if line in SECTIONS:
            finish()
            section = Section(line)
        elif section is None:
            out.append(line)
        elif " > " in line:
            # Only in the Before file.
            section.add("B", parse_report_line(line.replace(">", "")), number)
        elif " < " in line:
            # Only in the After file.
            section.add("A", parse_report_line(line.replace("<", "")), number)
        elif " | " in line:
            sides = line.split(" | ")
            if len(sides) != 2:
                out.append(line)
                continue
            section.add("A", parse_report_line(sides[0]), number)
            section.add("B", parse_report_line(sides[1]), number)
        else:
            out.append(line)
    finish()
    return out


def process_file(fname):
    for line in reformat(openfile(fname)):
        print(line)


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(f"usage: {sys.argv[0]} <diff file>")
    process_file(sys.argv[1])

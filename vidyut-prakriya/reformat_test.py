#!/usr/bin/env python3
"""Tests for reformat.py. Run with `python3 -m unittest reformat_test`."""
import unittest

from reformat import reformat

PAD = "\t" * 6


def changed(a, b):
    return f"{a}{PAD}      |\t{b}"


def only_after(a):
    return f"{a}{PAD}      <\t"


def only_before(b):
    return f"{PAD}      >\t{b}"


class ReformatTest(unittest.TestCase):
    def run_lines(self, lines):
        return reformat(lines)

    def test_sections_have_a_header_and_a_table(self):
        out = self.run_lines(["Tinantas", "Krdantas"])
        self.assertEqual(out.count("#### Tinantas"), 1)
        self.assertEqual(out.count("#### Krdantas"), 1)
        self.assertIn("|Derivation for | After | Before |", out)

    def test_a_changed_line_is_one_row(self):
        out = self.run_lines(
            [
                "Tinantas",
                changed(
                    "भवति,BU,BvAdi,1,,Kartari,Lat,Prathama,Eka",
                    "भवते,BU,BvAdi,1,,Kartari,Lat,Prathama,Eka",
                ),
            ]
        )
        self.assertEqual(
            out[-1], "| BU, BvAdi, 1, , Kartari, Lat, Prathama, Eka | भवति | भवते |"
        )

    def test_a_changed_upadesha_is_still_one_row(self):
        out = self.run_lines(
            [
                "Tinantas",
                changed(
                    "डीयते,qI\\N,divAdi,30,,Kartari,Lat,Prathama,Eka",
                    "डीयते,qIN,divAdi,30,,Kartari,Lat,Prathama,Eka",
                ),
                changed(
                    "डीयेते,qI\\N,divAdi,30,,Kartari,Lat,Prathama,Dvi",
                    "डीयेते,qIN,divAdi,30,,Kartari,Lat,Prathama,Dvi",
                ),
            ]
        )
        rows = [x for x in out if x.startswith("| ")]
        self.assertEqual(len(rows), 2)
        self.assertEqual(
            rows[0],
            "| qI\\N (was qIN), divAdi, 30, , Kartari, Lat, Prathama, Eka | डीयते | डीयते |",
        )
        self.assertNotIn("-", [r.split(" | ")[1] for r in rows])

    def test_the_two_halves_of_a_derivation_pair_up_wherever_they_are(self):
        # A pair that `diff` put in different places, and with a different upadesha.
        out = self.run_lines(
            [
                "Krdantas",
                only_after("धा,De\\w,BvAdi,1050,,,,kvip"),
                changed(
                    "गा,gE\\,BvAdi,1065,,,,kvip",
                    "गी,gE\\,BvAdi,1065,,,,kvip",
                ),
                only_before("धी,De,BvAdi,1050,,,,kvip"),
            ]
        )
        rows = [x for x in out if x.startswith("| ")]
        self.assertEqual(
            rows,
            [
                "| De\\w (was De), BvAdi, 1050, , , , kvip | धा | धी |",
                "| gE\\, BvAdi, 1065, , , , kvip | गा | गी |",
            ],
        )

    def test_a_line_in_one_file_only_has_a_dash(self):
        out = self.run_lines(
            [
                "Tinantas",
                only_after("जोगुप्यते,gupU~,BvAdi,461,yaN,Kartari,Lat,Prathama,Eka"),
                only_before("पुपुषे,puza~,divAdi,68,,Karmani,Lit,Prathama,Eka"),
            ]
        )
        self.assertIn(
            "| gupU~, BvAdi, 461, yaN, Kartari, Lat, Prathama, Eka | जोगुप्यते | - |", out
        )
        self.assertIn(
            "| puza~, divAdi, 68, , Karmani, Lit, Prathama, Eka | - | पुपुषे |", out
        )

    def test_several_forms_are_joined(self):
        out = self.run_lines(
            [
                "Tinantas",
                changed(
                    "अनशद्|अनशत्,Ra\\Sa~,divAdi,91,,Kartari,Lun,Prathama,Eka",
                    "अनशत्,Ra\\Sa~,divAdi,91,,Kartari,Lun,Prathama,Eka",
                ),
            ]
        )
        self.assertEqual(
            out[-1],
            "| Ra\\Sa~, divAdi, 91, , Kartari, Lun, Prathama, Eka | अनशद् , अनशत् | अनशत् |",
        )

    def test_rows_stay_in_the_order_of_the_input(self):
        out = self.run_lines(
            [
                "Tinantas",
                only_after("क,a,BvAdi,1,,Kartari,Lat,Prathama,Eka"),
                only_after("ख,b,BvAdi,2,,Kartari,Lat,Prathama,Eka"),
                only_before("ग,a,BvAdi,1,,Kartari,Lat,Prathama,Eka"),
            ]
        )
        rows = [x for x in out if x.startswith("| ")]
        self.assertTrue(rows[0].startswith("| a,"))
        self.assertTrue(rows[1].startswith("| b,"))
        self.assertTrue(rows[0].endswith("| क | ग |"))


if __name__ == "__main__":
    unittest.main()

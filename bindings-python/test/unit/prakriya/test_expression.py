import pytest

from vidyut.prakriya import (
    Data,
    Dhatu,
    Gana,
    Krt,
    Linga,
    Pada,
    Pratipadika,
    Source,
    Vacana,
    Vibhakti,
    Vyakarana,
    completions,
    decode_expression,
    encode_expression,
    rule_text,
)

v = Vyakarana()

RAJAPURUSHA = (
    "(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) "
    "(:sup (:prAtipadika puruza) puM praTamA eka))"
)


def _forms(evaluation):
    ret = []
    for block in evaluation.blocks:
        for section in block.sections:
            if section.table:
                for row in section.table.cells:
                    for cell in row:
                        ret.extend(cell)
            else:
                ret.extend(d.text for d in section.derivations)
    return ret


def _derivation(expression):
    return v.evaluate(expression).blocks[0].sections[0].derivations[0]


def test_evaluate_table():
    result = v.evaluate("(tiN (:DAtu (BU BvAdi)) (la~w kartari))")
    table = result.blocks[0].sections[0].table
    assert table.row_labels == ["praTama", "maDyama", "uttama"]
    assert table.cells[0] == [["Bavati"], ["BavataH"], ["Bavanti"]]

    derivation = table.derivations[0][0][0]
    assert derivation.text == "Bavati"
    assert [(d.upadesha, d.artha) for d in derivation.dhatus] == [("BU", "sattAyAm")]
    assert result.vigraha == []


@pytest.mark.parametrize(
    "expression,expected",
    [
        ("(kft (:DAtu (BU BvAdi)) tfc)", "Bavitf"),
        (RAJAPURUSHA, "rAjapuruza"),
        (
            f"(sup {RAJAPURUSHA.replace('(samAsa', '(:samAsa')} puM tftIyA eka)",
            "rAjapuruzeRa",
        ),
    ],
)
def test_evaluate(expression, expected):
    assert set(_forms(v.evaluate(expression))) == {expected}


def test_evaluate_history():
    history = _derivation("(kft (:DAtu (BU BvAdi)) tfc)").history
    assert history[0].source == Source.Ashtadhyayi
    assert history[0].code == "1.3.1"
    assert history[0].result[0].text == "BU"
    assert "DAtu" in history[0].result[0].samjnas


def test_evaluate_elided_terms():
    history = _derivation("(kft (:DAtu (BU BvAdi)) kvip)").history
    assert "v" in [e.text for step in history for e in step.elided]


def test_evaluate_vigraha():
    (step,) = v.evaluate(RAJAPURUSHA).vigraha
    assert step.samasa == ["rAjapuruza"]
    assert step.vigrahas == ["rAjYaH puruzaH"]


def test_evaluate_without_steps():
    quiet = Vyakarana(log_steps=False)
    result = quiet.evaluate("(kft (:DAtu (BU BvAdi)) tfc)")
    assert result.blocks[0].sections[0].derivations[0].history == []


@pytest.mark.parametrize("expression", ["", "(tiN", "(nonsense)"])
def test_evaluate_invalid(expression):
    with pytest.raises(ValueError):
        v.evaluate(expression)


def test_encode_expression():
    expression = "(kft (:DAtu (BU BvAdi)) tfc)"
    assert decode_expression(encode_expression(expression)) == expression

    with pytest.raises(ValueError):
        encode_expression("(")
    with pytest.raises(ValueError):
        decode_expression("junk")


def test_completions():
    c = completions()
    assert "ktvA" in c.krts
    assert "la~w" in c.lakaras
    assert ("antar", "1.4.65") in c.gati_padas


def test_rule_text():
    assert rule_text(Source.Ashtadhyayi, "1.1.1") == "vfdDirAdEc"
    assert rule_text(Source.Ashtadhyayi, "9.9.9") is None
    for step in _derivation("(kft (:DAtu (BU BvAdi)) tfc)").history:
        if step.code:
            assert rule_text(step.source, step.code), step


def test_stryanta():
    aja = Pratipadika.stryanta(Pratipadika.basic("aja"))
    assert [p.text for p in v.derive(aja)] == ["ajA"]

    dual = Pada.Subanta(
        pratipadika=aja,
        linga=Linga.Stri,
        vibhakti=Vibhakti.Prathama,
        vacana=Vacana.Dvi,
    )
    assert [p.text for p in v.derive(dual)] == ["aje"]


def test_invalid_upapada():
    kf = Dhatu.mula("qukf\\Y", Gana.Tanadi)
    with pytest.raises(ValueError):
        Pratipadika.krdanta(kf, Krt.aR, upapada="कुम्भ")


def test_bundled_data():
    codes = {e.code: e.dhatu.aupadeshika for e in Data().load_dhatu_entries()}
    assert codes["01.0001"] == "BU"

    sutras = Data().load_sutras()
    assert {s.source for s in sutras} == set(Source.choices()) - {Source.Anyatra}


def test_data_names_the_missing_file(tmp_path):
    with pytest.raises(FileNotFoundError, match="sutrapatha.tsv"):
        Data(tmp_path).load_sutras()

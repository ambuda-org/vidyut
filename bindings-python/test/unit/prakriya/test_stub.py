"""Checks that `vidyut/prakriya.pyi` matches the module."""

import ast
from pathlib import Path

import vidyut.prakriya as prakriya

STUB = Path(prakriya.__file__).with_name("prakriya.pyi")


def _names(body):
    """Returns the names that the statements of `body` define."""
    ret = set()
    for node in body:
        if isinstance(node, (ast.ClassDef, ast.FunctionDef)):
            ret.add(node.name)
        elif isinstance(node, ast.AnnAssign):
            ret.add(node.target.id)
        elif isinstance(node, ast.Assign):
            ret.update(t.id for t in node.targets)
    return {n for n in ret if not n.startswith("_")}


def _public(obj):
    return {n for n in vars(obj) if not n.startswith("_")}


def test_stub_has_every_name():
    tree = ast.parse(STUB.read_text())
    assert _names(tree.body) == _public(prakriya)


def test_stub_has_every_member():
    tree = ast.parse(STUB.read_text())
    for node in tree.body:
        if not isinstance(node, ast.ClassDef) or node.name.startswith("_"):
            continue
        expected = _public(getattr(prakriya, node.name))
        # Enums get these from `_Enum`.
        if any(getattr(b, "id", None) == "_Enum" for b in node.bases):
            expected -= {"name", "value"}
        assert _names(node.body) == expected, node.name

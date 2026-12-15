`vidyut` uses `Semantic Versioning`_. This versioning also applies to data
releases. That is, versions 0.x.a and 0.x.b will be able to use the same data.

.. _`Semantic Versioning`: https://semver.org/


Unreleased
----------

vidyut.prakriya:

- Add `Vyakarana.evaluate`, which evaluates Lisp-style expressions, and the
  functions `completions`, `encode_expression` and `decode_expression`.
- Add `Pratipadika.stryanta` to derive stems with a feminine suffix.
- Add `rule_text` to look up the text of a rule.
- Build the Dhatupatha and rule files into the package. `Data()` uses them, and
  `Data(path)` still reads a directory of your own.
- `Pratipadika.krdanta` now raises `ValueError` for an `upapada` that is not
  SLP1, instead of ignoring it.
- Rewrite the type stubs in `prakriya.pyi`, which listed methods and classes
  that do not exist.
- Add `Krt.Rac` (3.3.43).
- Add the `Taddhita` variants `qAc`, `urac`, `va` and `zac`, and the `Agama`
  variants `kuk`, `wuk`, `Nuw`, `Ruw`, `Duk` and `guk`.
- Add the `Taddhita` variants `qa` and `tamaw`, and the `Agama` variants
  `tiTuk` and `iTuk` (5.2.45 - 5.2.58).
- Rename `Unadi.sTan` to `Unadi.Tan`.
- `Krt.kvip` is labelled `kvp` by the engine, so `str(Krt.kvip)` is now `"kvp"`
  and `Krt.from_string("kvp")` replaces `Krt.from_string("kvi~p")`.
- Add a test that fails if `Krt`, `Unadi`, `Taddhita` or `Agama` lacks a
  variant that `vidyut-prakriya` has.


0.4.0
-----

Released 2025-01-21.

vidyut.kosha:

- Include dhatus that never use upasargas. These were previously omitted due
  to a bug.
- Add more metadata, including dhatu meanings in Sanskrit, Hindi, and English.
- Use a more space-efficient storage approach for tinantas.

vidyut.lipi:

- Add basic support for Grantha pluta.

vidyut.prakriya:

- Fix some buggy behavior for nāmadhātus.
- Add `drshya` and `anubandhas` methods to most types.
- Add `nyap` constructor and bindings.


0.3.1
-----

Released 2025-01-12.

- Fix a `PanicException` when making many calls to `transliterate`.
- Fix a `PanicException` when using the ``YiWa`` pratyaya.
- Add `Kosha.dhatus` and `Kosha.pratipadikas`.
- Update all `vidyut.prakriya` enums to use SLP1 strings for `as_str`.
- Update Python enums to use SLP1 strings for `__str__`.
- Add stronger compatibility with Python enums, including `__new__` and `value`.
- Minor bug fixes to `vidyut.prakriya` (`vAnta`, etc.)


0.3.0
-----

Released 2025-01-06.

- Add `vidyut-chandas` and `vidyut.lipi`.
- Add various improvements and API changes for `vidyut.prakriya`. For details,
  see https://crates.io/crates/vidyut-prakriya.
- Substantially improve `vidyut.kosha` on multiple fronts, including coverage,
  storage size, and ease of use.
- Enums define many more helper methods, including `__hash__` and `__str__`.
- `vidyut.__version__` is defined.
- Substantial regressions to `vidyut.cheda`. We strongly recommend the Dharmamitra
  tools instead: https://github.com/dharmamitra


0.2.0
-----

Released 2023-01-22.

- Add `vidyut.prakriya`, `vidyut.sandhi`, `vidyut.kosha`, and `vidyut.cheda`.
- Add bindings for most of Vidyut's core logic.
- Add more documentation.
- Move `Parser` to `vidyut.cheda.Chedaka` and tweak its API.
- Use `Pada` struct instead of a simple hashmap.


0.1.0
-----

Released 2022-10-25.

- Proof-of-concept release with support for basic bindings.

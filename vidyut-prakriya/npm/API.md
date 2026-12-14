# API

All Sanskrit text that the methods take and return is in SLP1; see
[Devanagari](#devanagari). Types are in `lib/index.d.ts`.

## Setup

```js
import { Vidyut, loadBundledData } from "@ambuda/vidyut-prakriya";

const vidyut = new Vidyut();
loadBundledData(vidyut); // only needed for evaluateLisp
```

`initWasm()` does nothing in Node. It exists so that code written for the web build also runs here.

## Errors

- A missing or wrongly typed argument throws a `TypeError` that names it.
- So does an unknown field, such as `artha`. A field that is `null` or `undefined` is ignored.
- Arguments that are well formed but that the grammar does not accept give an empty array, or for
  `evaluateLisp` a result with `error` or `warnings` set. The module may also print a message to the
  console.
- The checks cannot rule out every failure inside the engine. A `WebAssembly.RuntimeError` is a bug:
  please report it, and create a new `Vidyut` before continuing.

## Arguments

Enum values are members of the exported enums, such as `Gana.Bhvadi`: `Gana`, `Antargana`,
`Lakara`, `Prayoga`, `Purusha`, `Vacana`, `DhatuPada`, `Linga`, `Vibhakti`, `Sanadi`, `Krt`,
`Unadi` and `Taddhita`.

### Dhatu

A root of the dhatupatha:

| Field | Required | Meaning |
|---|---|---|
| `aupadeshika` | yes | The root as taught, such as `BU` or `qukf\\Y` (double the backslash in a JS string) |
| `gana` | yes | A `Gana` |
| `antargana` | no | An `Antargana` |
| `sanadi` | no | A list of `Sanadi`, such as `[Sanadi.san]` |
| `prefixes` | no | Upasargas and gatis, such as `["pra"]`. For the upasarga `A`, pass `AN` |

A nama-dhatu has `pratipadika` instead of `aupadeshika` and `gana`: `{ basic: "putra" }`,
`{ nyap: ... }` or `{ krdanta: createWasmKrdanta(krdantaArgs) }`. `namaSanadi` (a `Sanadi`)
optionally names the suffix that follows it.

```js
{ pratipadika: { basic: "putra" }, namaSanadi: Sanadi.kyac }
```

## Derivations

Each `derive*` method returns a list of `Prakriya`, one for each way to derive a form. It is empty
if there is none. Two prakriyas can have the same `text`.

### `deriveTinantas({ dhatu, lakara, prayoga, purusha, vacana, pada?, skipAtAgama? })`

Finite verbs. `pada` (a `DhatuPada`) restricts the result. `skipAtAgama` leaves out the augment
`a`, as after `mAN`.

```js
vidyut.deriveTinantas({ dhatu: { aupadeshika: "BU", gana: Gana.Bhvadi }, lakara: Lakara.Lat,
    prayoga: Prayoga.Kartari, purusha: Purusha.Prathama, vacana: Vacana.Eka }); // Bavati
```

### `deriveSubantas({ pratipadika, linga, vibhakti, vacana })`

Nominal forms. `pratipadika` has exactly one of:

- `basic`: a stem, such as `rAma`
- `nyap`: a feminine stem in `A` or `I`
- `krdanta`: krdanta arguments (below)
- `taddhitanta`: `{ stem, taddhita }`

```js
vidyut.deriveSubantas({ pratipadika: { basic: "rAma" }, linga: Linga.Pum,
    vibhakti: Vibhakti.Trtiya, vacana: Vacana.Eka }); // rAmeRa
```

### `deriveKrdantas({ dhatu, krt?, unadi?, lakara?, prayoga?, upapada? })`

Primary derivatives. One of `krt` and `unadi` is required. `lakara` and `prayoga` are for `Satf`
and `SAnac`. `upapada` is `{ stem, linga?, vibhakti?, vacana? }`; the defaults are puM, prathama,
eka. The result is the stem, not an inflected form.

```js
vidyut.deriveKrdantas({ dhatu: { aupadeshika: "BU", gana: Gana.Bhvadi }, krt: Krt.tavya }); // Bavitavya
```

### `deriveTaddhitantas({ pratipadika, taddhita })`

Secondary derivatives. `pratipadika` is `{ basic }`, `{ nyap }` or `{ krdanta }`.

```js
vidyut.deriveTaddhitantas({ pratipadika: { basic: "upagu" }, taddhita: Taddhita.aR }); // Opagava
```

### `deriveStryantas(pratipadika)`

Feminine stems. The argument is `{ basic }` or `{ krdanta }`.

```js
vidyut.deriveStryantas({ basic: "aja" }); // ajA
```

### `deriveDhatus(dhatu)`

The derivation of a root itself, such as a desiderative or a nama-dhatu.

```js
vidyut.deriveDhatus({ aupadeshika: "BU", gana: Gana.Bhvadi, sanadi: [Sanadi.san] }); // buBUza
```

### `krdantaLingas(krdantaArgs)`

The genders in which a krdanta is inflected: some of `puM`, `strI`, `napuMsaka`. Empty for an
indeclinable such as `ktvA`.

### `krdantaSubantaLisp(krdantaArgs, linga)`

The expression for the inflected forms of a krdanta in `linga` (`"puM"`, `"strI"` or
`"napuMsaka"`), to pass to `evaluateLisp`. `null` if it cannot be written.

## Expressions

See [EXPRESSIONS.md](EXPRESSIONS.md) for the language. The build adds that file to the package
from `vidyut-prakriya/examples/lisp_expression.md`.

### `loadDhatupatha(tsv)`

Loads the text of a dhatupatha, which `evaluateLisp` uses to resolve a root written without its
accent marks. The first line is taken to be a header. Returns false if a later row has fewer than
three tab-separated columns. `loadBundledData(vidyut)` loads the bundled one.

### `evaluateLisp(input)`

Returns `{ error, warnings, blocks, vigraha }`. A block has `sections`; a section is a `table`
(`rowLabels`, `colLabels`, `cells[row][col]`, `derivations`) or a list of `derivations`, as its
`kind` says.

```js
vidyut.evaluateLisp("(sup (:prAtipadika rAma) puM tftIyA eka)");
```

### `lispCompletions()`

The names that expressions accept: `krts`, `taddhitas`, `lakaras`, `ganas` and so on.

### `encodeLisp(expression)` and `decodeLisp(encoded)`

A short URL-safe form of an expression, as in the links of the web demo. Both return
`{ value, error }`. The tag in the string detects damage; it is not protection against forgery.

## Compounds, sentences and chaining

The typed methods cannot express everything. Use `evaluateLisp` for the rest;
[examples/chaining.mjs](examples/chaining.mjs) runs each expression below.

| To derive | Expression | Result |
|---|---|---|
| A samasa | `(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka))` | `rAjapuruza` |
| A subanta of a samasa | `(sup (:samAsa tatpuruza ...) puM tftIyA eka)` | `rAjapuruzeRa` |
| A sentence | `(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))` | `rAmo Bavati` |
| A taddhita on a taddhita | `(tadDita (:tadDita (:prAtipadika upagu) aR) tva)` | `Opagavatva` |
| A subanta on a longer chain | `(sup (:tadDita (:kft (:DAtu (qukf\\Y tanAdi)) tfc) tva) napuMsaka praTamA eka)` | `kartftvam` |
| A subanta on a feminine stem | `(sup (:strI (:prAtipadika nara)) strI tftIyA eka)` | `narayA` |
| An avyaya | `(sup (:avyaya svar))` | `svaH` |

In a JavaScript string, double each backslash. A samasa also returns its vigraha-vakya in `vigraha`.

### What the typed methods can be built on

| Method | Stem |
|---|---|
| `deriveSubantas` | plain, nyap, krdanta, or a taddhita on a plain stem |
| `deriveTaddhitantas` | plain, nyap or krdanta |
| `deriveStryantas` | plain or krdanta |
| A nama-dhatu | plain, nyap or krdanta |
| A krdanta `upapada` | plain only |

They also lack the sense (`arTa`), every taddhita for a sense (`*`), `gati cvi` and `gati qAc`,
`vyatyAsa`, `BAzitapuMska` and avyaya stems. `{ basic: "svar" }` treats `svar` as an ordinary stem
and gives wrong forms, with no error.

### Chaining is not the same as passing the text on

A `krdanta` stem keeps its derivation, which later rules depend on. Its text alone does not. For
`BU` with `Satf` in the nominative singular:

```js
const krdanta = { dhatu: { aupadeshika: "BU", gana: Gana.Bhvadi }, krt: Krt.Satf,
    lakara: Lakara.Lat, prayoga: Prayoga.Kartari };
const slot = { linga: Linga.Pum, vibhakti: Vibhakti.Prathama, vacana: Vacana.Eka };

vidyut.deriveSubantas({ pratipadika: { krdanta }, ...slot });         // Bavan
vidyut.deriveSubantas({ pratipadika: { basic: "Bavat" }, ...slot });  // Bavat, Bavad
```

In an expression, this is the difference between `(:kft ...)` and `(:prAtipadika (kft ...))`.

## Rules and steps

A prakriya is `{ text, history }`. A step is `{ rule: { source, code }, result, ... }`, where
`result` lists the terms after the rule, each with its `text` and, if any, its `samjnas`.

### `ruleText(rule)`

The text of a rule, such as `ruleText(step.rule)`, or `null` if it is not bundled.

### `dataPath(name)`

The path of a bundled file: `dhatupatha`, `sutrapatha`, `varttikas`, `kaumudi`, `unadipatha`,
`linganushasanam`, `phit-sutras`, `kashika` or `dhatupatha-ganasutras`. The files can also be
imported as `@ambuda/vidyut-prakriya/data/<name>.tsv`.

### `logPrakriya(prakriyas)`

Returns the steps as readable text. `vidyut.logger` is the `CircularBufferLogger` it writes to,
which holds the last 200 lines.

## Devanagari

### `toDevanagari(text)` and `toSlp1(text)`

Convert between SLP1 and Devanagari with `vidyut-lipi`, as the command line does.

```js
import { toDevanagari, toSlp1 } from "@ambuda/vidyut-prakriya";

toDevanagari("Bavati");  // भवति
toSlp1("भवति");          // Bavati
```

- `toSlp1` keeps ASCII as it is, so it can be applied to a whole expression that has Devanagari in
  it: `toSlp1("(sup (:prAtipadika राम) puM तृतीया ३)")` gives
  `(sup (:prAtipadika rAma) puM tftIyA 3)`. Use it before `evaluateLisp` or `encodeLisp`.
- `toDevanagari` converts every letter, digit and full stop, so apply it only to Sanskrit text: not
  to an expression or a rule code.
- Vedic accents are converted: `\\` is the anudatta and `^` the svarita.

## Not supported

- The embeddable browser widget and the web demo.
- Scripts other than Devanagari.
- The WebAssembly bindings of `vidyut-sandhi` and `vidyut-chandas`.
- Typed methods for samasas and sentences; see
  [Compounds, sentences and chaining](#compounds-sentences-and-chaining).
- Browsers and bundlers: this build loads its `.wasm` file from disk.

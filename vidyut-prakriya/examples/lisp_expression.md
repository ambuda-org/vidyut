<!-- The web app shows this file as www/expression_help.html. After editing it, run
     python3 scripts/make_expression_help.py (needs `pip install markdown`). -->

# Lisp expressions for `vidyut_cli`

`examples/vidyut_cli.rs` derives Sanskrit words from a short Lisp-style expression
and prints the full *prakriyā* (step-by-step derivation) for each result.

```sh
cargo run --example vidyut_cli -- "(tiN (:DAtu (BU BvAdi)) (la~w kartari Prathama eka))"
```

All Sanskrit text is in **SLP1** (`kf` = कृ, `A` = ा, `S` = श, `zW` = ष्ठ).

Debug builds also print debug information. Use `--release` to leave it out.

## Contents

1. [Interactive mode](#interactive-mode)
2. [In the browser](#in-the-browser)
3. [Scripts: Devanagari and SLP1](#scripts-devanagari-and-slp1)
4. [Using the library](#using-the-library)
5. [Expression types](#expression-types)
6. [Values and quoting](#values-and-quoting)
7. [`tiN`: verbs](#tin-verbs)
8. [`kft`: kṛdantas](#kft-kṛdantas)
9. [`tadDita`: taddhitāntas](#taddita-taddhitāntas)
10. [`sup`: subantas](#sup-subantas)
11. [`samAsa`: compounds](#samasa-compounds)
12. [`strI`: feminine stems](#stri-feminine-stems)
13. [`vAkya`: sentences](#vakya-sentences)
14. [Chaining](#chaining)
15. [Errors and limits](#errors-and-limits)
16. [Compact form](#compact-form)

## Interactive mode

With no arguments, the tool starts a prompt with line editing and history (saved in
`~/.vidyut_lisp_history`):

```sh
cargo run --example vidyut_cli
```

- `help` prints example expressions, and `help krt` (or any other head) prints only that head.
- `quit`, `exit` and Ctrl-D leave. Ctrl-C discards the current line.
- An expression with unbalanced parentheses continues on the next line.
- Errors are reported and the prompt continues. Piped input works too, without a prompt.

## In the browser

The web app (`www/index.html`) has an **Advanced** tab with a text area. **Evaluate** (or Ctrl-Enter)
runs the expression, and **Clear** empties the text area and the results. Tables are shown as HTML
tables, and each full derivation is shown with the same history table as the subanta tab (a base's
derivation comes first, under a "Base:" caption). Text may be SLP1 or Devanagari, and results use
the script selected on the page. The expression is kept in the `lispz` URL parameter (see [Compact form](#compact-form)), so "Copy
URL" shares it. A link that opens successfully shows the expression laid
out, as if **Format** had been pressed. A link with the older `lisp` parameter, which holds the text,
still opens, and its text is shown as it is.

From JavaScript, `vidyut.loadDhatupatha(tsvText)` (optional) and `vidyut.evaluateLisp(input)` return
`{ error, warnings, blocks }`. See `Vidyut.evaluateLisp` in `www/static/vidyut-prakriya.js`.

## Scripts: Devanagari and SLP1

**Input** can be SLP1, Devanagari, or a mix. Any atom with a Devanagari character is converted to
SLP1 before it is read, so this works:

```text
(sup (:prAtipadika राम) puM तृतीया ३)
(tiN (:DAtu (भू भ्वादि)) (la~w kartari))
(kft (:DAtu (डुकृञ् तनादि)) ण्वुल्)
```

Devanagari digits `१`-`७` work as the numeric vibhakti and vacana aliases. Option names and Rust
variant names (`sanAdi`, `arTa`, `la~w`) stay ASCII. Values are written in Devanagari in the editor (`tasya-apatyam` is `तस्य-अपत्यम्`).

A dhatu's upadesha may leave out its svara and anunasika markers (`\`, `^`, `~`). If the text is
not in the dhatupatha for that gana, it is compared with the markers removed, and a single match is
used: `(:DAtu (ज्ञा क्र्यादि))` finds `jYA\`. If several dhatus match, the tool lists them and asks
for the full upadesha. If none match, the text is used as written. Other it-markers (`Y`, `w`,
`q`, ...) are not ignored, so write `डुकृञ्` (`qukfY`) in full.

**Output** is SLP1 by default. In the interactive prompt:

```text
vidyut> output devanagari
vidyut> output slp1
vidyut> output
output: slp1
```

For a single expression, set `VIDYUT_OUTPUT=devanagari` in the environment. Only forms, terms and
table labels are converted. Rule codes, debug annotations and messages stay in ASCII. Tables are
aligned by display width, which can still look uneven in terminals that render conjuncts as one
cell.

## Using the library

The grammar and the evaluation are in the library module `vidyut_prakriya::vyakarana_lisp_wrap`
(`src/vyakarana_lisp_wrap.rs`), which returns the results as plain data (`Evaluation`) and does no
printing. `examples/vidyut_cli.rs` is the command line front end: it reads input, transliterates,
and prints. To use expressions from your own program:

```rust
use vidyut_prakriya::vyakarana_lisp_wrap::*;
use vidyut_prakriya::{Dhatupatha, Vyakarana};

let v = Vyakarana::new();
let dhatupatha = Dhatupatha::from_path("data/dhatupatha.tsv")?;
let lisp = LispEvaluator::new(&v, &dhatupatha);
let result = lisp.evaluate_str("(sup (:prAtipadika rAma) puM tftIyA eka)")?;
```

## Expression types

```text
(tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]) TIN_OPTION*)
(kft DHATU KRT KRT_OPTION*)
(tadDita PRATIPADIKA TADDHITA TADDHITA_OPTION*)
(sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA] [BAzitapuMska])
(sup PRATIPADIKA)                        ; PRATIPADIKA is an avyaya
(samAsa SAMASA_TYPE SUP SUP+ SAMASA_OPTION*)
(strI PRATIPADIKA STRI_OPTION*)
(vAkya PADA PADA+)
```

Building blocks:

```text
DHATU       := (:DAtu (UPADESHA GANA) OPTION*)
             | (:nAmaDAtu PRATIPADIKA [NAMA_SANADI] OPTION*)

OPTION      := (sanAdi SANADI+)        ; e.g. (sanAdi Ric san)
             | (upasarga PREFIX+)      ; e.g. (upasarga pra upa)
             | (gati WORD)             ; :DAtu only: a UryAdi word or antar, e.g. (gati antar)
             | (gati cvi WORD)         ; :DAtu only: 5.4.50, with kf, BU or as
             | (gati qAc WORD)         ; :DAtu only: 5.4.57 with kf, BU or as; 5.4.58 - 5.4.67.1 with kf
             | (antargana ANTARGANA)   ; :DAtu only, e.g. (antargana Kutadi)
             | (arTa DHATU_ARTHA)      ; :DAtu only: the sense, e.g. (arTa hetuBaye)
             | (vyatyAsa)              ; :DAtu only: use the upadesha as written (what-if)

PRATIPADIKA := (:prAtipadika TEXT)
             | (:avyaya TEXT)
             | (:nyAp TEXT)
             | (:kft DHATU KRT KRT_OPTION*)
             | (:tadDita PRATIPADIKA TADDHITA TADDHITA_OPTION*)
             | (:samAsa SAMASA_TYPE SUP SUP+ SAMASA_OPTION*)       ; a samasa as a base
             | (:strI PRATIPADIKA STRI_OPTION*)                   ; a stem with a strI-pratyaya

TIN_OPTION      := (mANyoge true)      ; 6.4.74: skip the aT and AT agamas (mA BUt)
KRT_OPTION      := (arTa KRT_ARTHA)    ; e.g. (arTa kartA)
                 | (lakAra LAKARA)      ; Satf and SAnac only
                 | (prayoga PRAYOGA)    ; Satf and SAnac only
                 | (upapada TEXT)       ; a basic pratipadika used as puM prathama ekavacana
                 | (upapada SUP)        ; a full (:sup ...) component
                 | (upapada (:avyaya TEXT))   ; same as (upapada (:sup (:avyaya TEXT)))
TADDHITA_OPTION := (arTa TADDHITA_ARTHA)   ; e.g. (arTa tasya-apatyam)
STRI_OPTION     := (arTa STRI_ARTHA)       ; e.g. (arTa vayasi-praTame)
SAMASA_OPTION   := (strI true) | (arTa SAMASA_ARTHA)   ; e.g. (arTa saMjYAyAm), (arTa AkroSa)
                 | (anuSatikAdi true)                  ; the samAsa is a word of the anuSatikAdi gaRa (7.3.20)

SUP         := (:sup PRATIPADIKA LINGA VIBHAKTI VACANA [BAzitapuMska])   ; every slot is required except the flag
             | (:sup PRATIPADIKA)                         ; PRATIPADIKA is an avyaya
             | (:avyaya TEXT)                             ; in a samAsa or vAkya: same as (:sup (:avyaya TEXT))
LINGA       := puM | strI | napuMsaka
VIBHAKTI    := praTamA | dvitIyA | tftIyA | caturTI | paYcamI | zazWI | saptamI | samboDanam
             | 1 | 2 | 3 | 4 | 5 | 6 | 7  ; numeric aliases for praTamA ... saptamI
SAMASA_TYPE := avyayIBAva | tatpuruza | karmaDAraya | dvigu | ekadeSin | bahuvrIhi | kevala
             | dvandva | samAhAradvandva | samAhAradvigu
```

A `dvigu` needs a numeral as its first member (2.1.52). A `samAhAradvigu` is a group such as
`trilokam`: it is always neuter and singular (2.4.17, 2.4.1), whatever linga the outer `sup` asks for,
and it has no plural.

Head aliases: `:dhatu` is the same as `:DAtu`; `:krt`, `:kfdanta` and `:krdanta` are the same as
`:kft`; `:taddhita` and `:tadDitAnta` are the same as `:tadDita`; `krt` as `kft`,
`taddhita` as `tadDita`, and `:namadhatu` (or `:nAmaDatu`) as
`:nAmaDAtu`, and `:stri` as `:strI`. The options `sanadi`, `artha` and `lakara` are the same as `sanAdi`, `arTa` and `lakAra`. The pratipadika head is
`:prAtipadika`; the older `:pratipadika` is not accepted. For example, `(krt (:DAtu (BU BvAdi)) tavya)` is
`(kft (:DAtu (BU BvAdi)) tavya)`. In Devanagari, `(कृत् (:धातु (भू भ्वादि)) तव्य)` works through
the same aliases.

Every option is a parenthesized list that starts with its name: `(name value ...)`. The older
`name(value ...)` spelling is not accepted.

## Suggestions in the web app

The Advanced tab suggests what can come next as you type, so you do not have to remember the
aupadeśika form of a dhātu or the spelling of a pratyaya.

- **Dhātus.** After `(:DAtu (`, or after `(:DAtu `, type part of a dhātu (SLP1 or Devanagari,
  without svaras) and pick it from the list. The list matches the aupadeśika form, the form as a
  dhātu (`stu` finds `zwu\Y`) and, for three or more letters, the artha. Picking inserts the
  aupadeśika form with its svaras and the gana, such as `zwu\Y adAdi`, and the `(antargana ...)` that
  a ghaṭādi or curādi dhātu needs. A word typed where a DHATU goes, such as `(tiN aSa`, offers the
  same list and inserts a whole `(:DAtu (aSa~ kryAdi))`.
- **What-if.** A dhātu is looked up in the dhātupāṭha, which also fills in svaras that were left
  out: `aSU~` becomes `aSU~\`, which is Ātmanepada. Add `(vyatyAsa)` to use the text as written:
  `(:DAtu (aSU~ svAdi) (vyatyAsa))` is parasmaipada. A dhātu that is not in the dhātupāṭha with that
  gaṇa gets a warning.
- **The grammar.** Each position offers only what the grammar accepts there: the heads of a list
  (after `(:nAmaDAtu `, only the pratipādika heads), krt and taddhita pratyayas, linga, vibhakti,
  vacana, the `BAzitapuMska` flag of a `sup`, lakāra and prayoga, sanādis, ganas, upasargas and the `(arTa ...)` values of the krt, taddhita or `strI`
  that was chosen. The pratyaya of a `tadDita` command may also be `*`.
- **Long lists.** A list shows at most 30 values, so type to narrow a longer one. The exception
  is the `(arTa ...)` of a taddhita, which shows every value. Each is shown with the sūtra that
  introduces the meaning, which may not be the one that adds your pratyaya. (`svArTe` has none.)
  Typing matches the value, not the sūtra number.
- **Free text.** The text of `(:prAtipadika TEXT)`, `(:avyaya TEXT)` and `(upapada TEXT)`, and a
  stem written straight after `:nAmaDAtu`, have no list to pick from.

The list and what it inserts follow the script chosen in the web app: with Devanagari you see and get
`सुप्`, `(:प्रातिपदिक ` and `तृतीया`, otherwise `sup`, `(:prAtipadika ` and `tftIyA`. Evaluating
converts the Devanagari back to SLP1, so both spellings can be mixed in one expression.

Use the arrow keys to choose, Enter or Tab to insert, Esc to close, and Ctrl-Space to open the list
again. Ctrl-Enter (or Cmd-Enter) still evaluates. The values come from the library
(`vyakarana_lisp_wrap::completions`), so they are exactly the ones that the evaluator accepts.

When no suggestion is open, Enter starts the next line indented by two spaces for each list that is
open at that point, and a `)` typed at the start of a line lines up with its `(`.
**Format** lays out the whole expression: a list that fits within 72 columns stays on one line, and a
longer one puts each sublist on its own line, indented by two spaces. It does nothing if the
parentheses do not balance. The editor then grows to show the whole expression, from 6 lines up to a
maximum of 60. **Format** also writes the whole expression in the chosen script: in Devanagari if that
script is chosen, and otherwise in SLP1, whatever the expression was written in before.

When the caret is next to a parenthesis, that parenthesis and its partner are highlighted. A
parenthesis with no partner is highlighted in red.

The first word of each list is coloured: commands (`tiN`, `kft`, `sup`, ...) in purple, bases (words that
start with a colon, such as `:DAtu` or `:prAtipadika`) in orange, and option names (`sanAdi`, `arTa`,
...) in blue. Aliases are coloured like the names they stand for.

In a table of forms, each form is a link. Clicking it shows that form's prakriya in place of the
table, under a button with the form's name and an "x". Click the button to go back to the table.

## Values and quoting

- **Enum values** (gana, lakAra, prayoga, purusha, vacana, sanAdi, antargana, kft, taddhita) can be
  an SLP1 label (`BvAdi`, `praTama`, `eka`) or the Rust variant name (`Bhvadi`, `Prathama`, `Eka`).
  Variant names are case-insensitive.
- **`LAKARA`** is written as its label with anubandhas: `la~w`, `li~w`, `lu~w`, `lf~w`, `le~w`,
  `lo~w`, `laN`, `viDili~N`, `ASIrli~N`, `lu~N`, `lf~N`. (vidhi-liN and ASIr-liN have their own
  labels because both are `li~N`.) The Rust variant names (`Lat`, `VidhiLin`, ...) still work as
  aliases.
- **`PRAYOGA`** is an SLP1 label only: `kartari`, `karmaRi` or `BAve` (the spellings `Kartari` and
  `Karmani` are not accepted; `Bhave` still is).
- **Artha values** are SLP1 labels in the words of the sūtra, with a hyphen between words (`tasya-apatyam`, `kartA`), and must match exactly. The Rust variant names (`TasyaApatyam`, `Karta`) still work as aliases. The Advanced tab suggests the labels.
- **`UPADESHA`** must be the dhātu's aupadeśika form exactly as in `dhatupatha.tsv`, including the
  accent marks: `jYA\`, not `jYA`.
- **Shell quoting.** Wrap the whole expression in double quotes, as above. Inside double quotes the
  shell keeps a `\` as it is, unless it comes before `$`, `` ` ``, `"` or another `\`. Use single
  quotes if your expression needs one of those.
- **`PURUSHA` and `VACANA` are optional.** An omitted slot expands to all of its values, and
  they are told apart by value: `(la~w kartari Prathama)` gives 3 forms, `(la~w kartari dvi)` gives
  the dual in every purusha, and `(la~w kartari)` gives 9.
  Numbers work too: `1`-`3` for praTama, maDyama, uttama in the first slot and `1`-`3` for eka,
  dvi, bahu in the second, so `(la~w kartari 2 3)` is `maDyama bahu`. A lone number is a purusha;
  to ask for one vacana, use its name (`dvi`).
  **`BAve` takes only praTama puruza and ekavacana**, so `(la~w BAve)` gives 1 form and any other
  purusha or vacana (`(la~w BAve maDyama)`) is an error.
- **Result count.** If an expression derives 50 or more results, the tool prints a warning on
  stderr before the output.
- **Several results.** The output lists every derivation the rules allow. Optional rules and
  both padas give more than one result, and the same form can appear twice when two derivation
  paths lead to it.

## `tiN`: verbs

The examples below come from, or are checked against, the integration tests named on each line.

Click an expression in any example table to open it in the Advanced tab of the web app.

### Basic dhātu

| Expression | Forms |
|---|---|
| [`(tiN (:DAtu (BU BvAdi)) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `Bavati` |
| [`(tiN (:DAtu (BU BvAdi)) (la~w kartari Prathama))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20%28la~w%20kartari%20Prathama%29%29) | `Bavati`, `BavataH`, `Bavanti` |
| [`(tiN (:DAtu (BU BvAdi)) (la~w kartari dvi))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20%28la~w%20kartari%20dvi%29%29) | `BavataH`, `BavaTaH`, `BavAvaH` |
| [`(tiN (:DAtu (BU BvAdi)) (la~w karmaRi Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20%28la~w%20karmaRi%20Prathama%20eka%29%29) | `BUyate` |
| [`(tiN (:DAtu (BU BvAdi) (upasarga pra)) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28BU%20BvAdi%29%20%28upasarga%20pra%29%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `praBavati` |
| [`(tiN (:DAtu (qukf\Y tanAdi)) (li~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20%28li~w%20kartari%20Prathama%20eka%29%29) | `cakAra`, `cakre` |

### Gati

A `(gati ...)` word is added to the dhātu only if a rule makes it a gati. Otherwise, nothing is
derived. (`upasarga` accepts any word.) Write one gati in each `(gati ...)`.

A word without a pratyaya is a UryAdi word (1.4.61) or `antar` (1.4.65). `(gati antar)` takes the
sense of 1.4.65 (aparigraha) as given. `(upasarga antar)` also derives the form without 1.4.65.

`qAc` is added in two ways. For any other word or dhātu, nothing is derived.

- With `kf` only, to a word that 5.4.58 - 5.4.67 name, such as `duHKa` or `dviguRa`, or to
  `Badra` (vArttika 5.4.67.1).
- By 5.4.57, with `kf`, `BU` or `as`, to a word that ends in `t` and has two or more vowels, such
  as `pawat` (not `gat`). The word is doubled (8.1.12.1) and 6.1.100 joins the two halves. That
  the word imitates a sound and that `iti` does not follow it are not checked.

The senses that these sutras require are not checked.

| Expression | Forms |
|---|---|
| [`(kft (:DAtu (ha\na~ adAdi) (gati antar)) ktvA)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28ha%5Cna~%20adAdi%29%20%28gati%20antar%29%29%20ktvA%29) | `antarhatya` |
| [`(tiN (:DAtu (ya\ma~ BvAdi) (sanAdi Ric) (gati antar)) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28ya%5Cma~%20BvAdi%29%20%28sanAdi%20Ric%29%20%28gati%20antar%29%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `antaryamayati`, `antaryamayate` |
| [`(kft (:DAtu (qukf\Y tanAdi) (gati UrI)) ktvA)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%20%28gati%20UrI%29%29%20ktvA%29) | `UrIkftya` |
| [`(kft (:DAtu (qukf\Y tanAdi) (gati cvi Sukla)) ktvA)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%20%28gati%20cvi%20Sukla%29%29%20ktvA%29) | `SuklIkftya` |
| [`(kft (:DAtu (qukf\Y tanAdi) (gati qAc duHKa)) ktvA)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%20%28gati%20qAc%20duHKa%29%29%20ktvA%29) | `duHKAkftya` |
| [`(tiN (:DAtu (qukf\Y tanAdi) (gati qAc duHKa)) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%20%28gati%20qAc%20duHKa%29%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `duHKAkaroti`, `duHKAkurute` |
| [`(kft (:DAtu (qukf\Y tanAdi) (gati qAc pawat)) ktvA)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%20%28gati%20qAc%20pawat%29%29%20ktvA%29) | `pawapawAkftya` |
| [`(tiN (:DAtu (asa~ adAdi) (gati qAc pawat)) (viDili~N kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28asa~%20adAdi%29%20%28gati%20qAc%20pawat%29%29%20%28viDili~N%20kartari%20Prathama%20eka%29%29) | `pawapawAsyAt`, `pawapawAsyAd` |

### Sanādi pratyayas

| Expression | Forms |
|---|---|
| [`(tiN (:DAtu (qukf\Y tanAdi) (sanAdi Ric)) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%20%28sanAdi%20Ric%29%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `kArayati`, `kArayate` |
| [`(tiN (:DAtu (jYA\ kryAdi) (sanAdi san)) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28jYA%5C%20kryAdi%29%20%28sanAdi%20san%29%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `jijYAsate` |

More than one sanādi can be given in order, e.g. `(sanAdi Ric san)`.

### Nāma-dhātus

A `:nAmaDAtu` makes a verb from a pratipādika. Give the pratyaya explicitly (`kyac`, `kyaN`,
`kAmyac` or `Ric`), or leave it out and the rules in 3.1 choose it.
(Tests: `kashika_3_1.rs`, `kashika_1_3.rs`, `kaumudi_57.rs`.)

| Expression | Forms |
|---|---|
| [`(tiN (:nAmaDAtu putra kyac) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20putra%20kyac%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `putrIyati` |
| [`(tiN (:nAmaDAtu putra kAmyac) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20putra%20kAmyac%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `putrakAmyati` |
| [`(tiN (:nAmaDAtu lohita) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20lohita%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `lohitAyati`, `lohitAyate` (3.1.13) |
| [`(tiN (:nAmaDAtu muRqa) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20muRqa%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `muRqayati`, `muRqayate` (3.1.21) |
| [`(tiN (:nAmaDAtu senA (upasarga aBi)) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20senA%20%28upasarga%20aBi%29%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `aBizeRayati`, `aBizeRayate` (3.1.25, 8.3.65) |

`NAMA_SANADI` is only for the pratyaya the nāma-dhātu is made with. To add a sanādi *after* it,
use `(sanAdi ...)`. The library does not yet apply a further sanādi after a nāma-dhātu's own
pratyaya, so such options currently have no effect on the forms.

### `mANyoge`: no `aT` (mā bhūt)

`(mANyoge true)` follows the parameter list and skips the *aṭ* and *āṭ* āgamas, as rule 6.4.74
*na māṅyoge* does after `mA`. It is the same as the "skip aṭ-āgama" box of the Basic tab. The `mA`
itself is not added to the output. `(mANyoge false)` is the same as leaving it out, and the option
changes nothing for a lakāra that has no *aṭ*. It also works in a `(:tiN ...)` pada of a `vAkya`.

| Expression | Forms |
|---|---|
| [`(tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20%28lu~N%20kartari%20praTama%20eka%29%29) | `aBUt`, `aBUd` |
| [`(tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka) (mANyoge true))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20%28lu~N%20kartari%20praTama%20eka%29%20%28mANyoge%20true%29%29) | `BUt`, `BUd` |
| [`(tiN (:DAtu (BU BvAdi)) (laN kartari praTama eka) (mANyoge true))`](index.html?tab=advanced&lisp=%28tiN%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20%28laN%20kartari%20praTama%20eka%29%20%28mANyoge%20true%29%29) | `Bavat`, `Bavad` |

### `Ric` on a pratipādika (ṇāv iṣṭhavat)

With `Ric`, the pratipādika behaves as if `izWan` follows (vārttika 6.4.155.1). Selected examples
from `regressions.rs` (`test_nama_dhatu_Ric`, `kaumudi_2677__test`) and `kaumudi_52.rs`
(`sk_2573`):

| Expression | Forms |
|---|---|
| [`(tiN (:nAmaDAtu priya Ric) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20priya%20Ric%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `prApayati`, `prApayate` |
| [`(tiN (:nAmaDAtu yuvan Ric) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20yuvan%20Ric%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `yavayati`, `kanayati` (and `-te`) |
| [`(tiN (:nAmaDAtu bahu Ric) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20bahu%20Ric%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `bahayati`, `BAvayati` (and `-te`) |
| [`(tiN (:nAmaDAtu bahu Ric (upasarga pra)) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20bahu%20Ric%20%28upasarga%20pra%29%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `prabahayati`, `praBAvayati` |
| [`(tiN (:nAmaDAtu pawu Ric) (lu~N kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20pawu%20Ric%29%20%28lu~N%20kartari%20Prathama%20eka%29%29) | `apapawat`, `apIpawat` (and variants) |

## `kft`: kṛdantas

```text
(kft DHATU KRT [(arTa ..)] [(lakAra ..)] [(prayoga ..)] [(upapada TEXT)])
```

`KRT` is the SLP1 label of a kṛt pratyaya. Base kṛts are tried first, then uṇādi pratyayas.
(Tests: `kashika_1_1.rs`, `kashika_3_2.rs`.)

| Expression | Forms |
|---|---|
| [`(kft (:DAtu (BU BvAdi)) tavya)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20tavya%29) | `Bavitavya` |
| [`(kft (:DAtu (BU BvAdi)) kta)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20kta%29) | `BUta` |
| [`(kft (:DAtu (BU BvAdi)) lyuw)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20lyuw%29) | `Bavana` |
| [`(kft (:DAtu (qukf\Y tanAdi)) tfc)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20tfc%29) | `kartf` |
| [`(kft (:DAtu (BU BvAdi)) Satf (lakAra la~w) (prayoga kartari))`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20Satf%20%28lakAra%20la~w%29%20%28prayoga%20kartari%29%29) | `Bavat` |
| [`(kft (:DAtu (qukf\Y tanAdi)) aR (upapada kumBa))`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20aR%20%28upapada%20kumBa%29%29) | `kumBakAra` |
| [`(kft (:DAtu (qukf\Y tanAdi)) wa (upapada kumBa))`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20wa%20%28upapada%20kumBa%29%29) | `kumBakara` |

`lakAra` and `prayoga` apply only to `Satf` and `SAnac`; they default to `la~w` and `kartari`.

### Uṇādi pratyayas

An uṇādi pratyaya is written in the same slot as any other `KRT`. There is no separate head. Base
kṛts are tried first, so a label that is both a base kṛt and an uṇādi pratyaya always means the
base kṛt. To select the uṇādi pratyaya in such a case, put `uRAdi:` before its label: `Ru` is the
base kṛt `ru`, and `uRAdi:Ru` is the uṇādi `Ru` (the editor suggests these spellings). `unAdi:` is
accepted as an alias of `uRAdi:`.

| Expression | Forms |
|---|---|
| [`(kft (:DAtu (zWA\ BvAdi)) uRAdi:Ru)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28zWA%5C%20BvAdi%29%29%20uRAdi%3ARu%29) | `sTARu` |
| [`(kft (:DAtu (qukf\Y tanAdi)) uR)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20uR%29) | `kAru` |
| [`(kft (:DAtu (jIva~ BvAdi)) radAnuk)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28jIva~%20BvAdi%29%29%20radAnuk%29) | `jIradAnu` |
| [`(kft (:DAtu (ava~ BvAdi)) wizac)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28ava~%20BvAdi%29%29%20wizac%29) | `aviza` |
| [`(kft (:DAtu (maha~ BvAdi)) wizac)`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28maha~%20BvAdi%29%29%20wizac%29) | `mahiza` |

(Tests: `kashika_1_1.rs`, `kashika_1_3.rs`.)

A valid label that does not apply to the dhatu derives nothing and prints `warning: no forms were
derived.` For example, `uR` with `kf\Y` (rather than `qukf\Y`) gives no forms, because the dhatu is
not the one the sutra names. A misspelled label is an error (`invalid krt value`).

An `upapada` is given as plain text, which is used as a masculine, prathamā, singular subanta.
An avyaya upapada can be written `(:avyaya TEXT)`, which means `(:sup (:avyaya TEXT))`. To choose the
linga, vibhakti and vacana, give a full `(:sup ...)` component instead:

| Expression | Forms |
|---|---|
| [`(kft (:DAtu (qukf\Y tanAdi)) aR (upapada (:sup (:prAtipadika kumBa) puM dvitIyA eka)))`](index.html?tab=advanced&lisp=%28kft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20aR%20%28upapada%20%28%3Asup%20%28%3AprAtipadika%20kumBa%29%20puM%20dvitIyA%20eka%29%29%29) | `kumBakAra` |

## `tadDita`: taddhitāntas

```text
(tadDita PRATIPADIKA TADDHITA [(arTa ..)])
(tadDita PRATIPADIKA * (arTa ..))
```

(Tests: `kashika_1_1.rs`, `kashika_3_4.rs`, `kashika_5_3.rs`, `kashika_6_4.rs`.)

| Expression | Forms |
|---|---|
| [`(tadDita (:prAtipadika upagu) aR)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20upagu%29%20aR%29) | `Opagava` |
| [`(tadDita (:prAtipadika upagu) aR (arTa tasya-apatyam))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20upagu%29%20aR%20%28arTa%20tasya-apatyam%29%29) | `Opagava` |
| [`(tadDita (:prAtipadika dUra) izWan)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20dUra%29%20izWan%29) | `davizWa` |
| [`(tadDita (:prAtipadika dUra) Iyasun)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20dUra%29%20Iyasun%29) | `davIyas` |
| [`(tadDita (:prAtipadika yuvan) izWan)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20yuvan%29%20izWan%29) | `yavizWa`, `kanizWa` (5.3.64) |
| [`(tadDita (:prAtipadika vfkza) tva)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20vfkza%29%20tva%29) | `vfkzatva` |
| [`(tadDita (:prAtipadika vfkza) tal)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20vfkza%29%20tal%29) | `vfkzatA` |

`(arTa ...)` restricts the derivation to rules that apply in that sense. Without it, every
sense is allowed.

`tasya-apatyam-tannAmika` is a kind of `tasya-apatyam` for 4.1.113, where the base is the name of a
river or of a woman. That cannot be told from the base, so say it with this value: 4.1.113 is never
used without it. Whether the base really is such a name is not checked. The base must be marked as
feminine, such as `(:nyAp narmadA)`, must not be a vṛddha and must not have two vowels (4.1.121).
Another base is derived as for `tasya-apatyam`. (Tests: `kashika_4_1.rs`.)

| Expression | Forms |
|---|---|
| [`(tadDita (:nyAp narmadA) aR (arTa tasya-apatyam-tannAmika))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AnyAp%20narmadA%29%20aR%20%28arTa%20tasya-apatyam-tannAmika%29%29) | `nArmada` (4.1.113) |
| [`(tadDita (:nyAp narmadA) Qak (arTa tasya-apatyam))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AnyAp%20narmadA%29%20Qak%20%28arTa%20tasya-apatyam%29%29) | `nArmadeya` (4.1.120) |
| [`(tadDita (:nyAp dattA) Qak (arTa tasya-apatyam-tannAmika))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AnyAp%20dattA%29%20Qak%20%28arTa%20tasya-apatyam-tannAmika%29%29) | `dAtteya` (4.1.121) |

`tasya-ISvaraH` (its lord, 5.1.42) and `tatra-viditaH` (known there, 5.1.43) take `sarvaBUmi` with
`aR` and `pfTivI` with `aY`. `tatra-viditaH` also takes `loka` and `sarvaloka` with `WaY` (5.1.44).
No other stem has a pratyaya from these rules. (Tests: `kashika_5_1.rs`.)

| Expression | Forms |
|---|---|
| [`(tadDita (:prAtipadika sarvaBUmi) aR (arTa tasya-ISvaraH))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20sarvaBUmi%29%20aR%20%28arTa%20tasya-ISvaraH%29%29) | `sArvaBOma` (5.1.42) |
| [`(tadDita (:prAtipadika pfTivI) aY (arTa tatra-viditaH))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20pfTivI%29%20aY%20%28arTa%20tatra-viditaH%29%29) | `pArTiva` (5.1.43) |
| [`(tadDita (:prAtipadika sarvaloka) WaY (arTa tatra-viditaH))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20sarvaloka%29%20WaY%20%28arTa%20tatra-viditaH%29%29) | `sArvalOkika` (5.1.44) |

Write `*` for the pratyaya to try each of them. The output has a section for each pratyaya that
derives a form with the sense of `(arTa ...)`, which must be given. `*` is allowed only in a
`(tadDita ...)` command, not in a nested expression such as `(:tadDita ...)` or
`(:prAtipadika (tadDita ...))`. (`bahuc`, whose rule has no sense, is not among the results, and a
request for it with an `(arTa ...)` derives nothing.)

The results are what the rules here accept, which may not be what the sūtras allow. Some
restrictions on the stem are not checked, some general rules are not blocked by their exceptions
(`go` gives `gAva` besides `gavya` of 4.3.160), a rule for a wider sense may apply, and a rule that
is not marked with a sense never applies.

| Expression | Forms |
|---|---|
| [`(tadDita (:prAtipadika go) * (arTa tasya-vikAraH))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20go%29%20%2A%20%28arTa%20tasya-vikAraH%29%29) | `gAva` (`aY`, `aR`), `gomaya` (`mayaw`), `gavya` (`yat`) |
| [`(tadDita (:prAtipadika rAjan) * (arTa tasya-BAvaH))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20rAjan%29%20%2A%20%28arTa%20tasya-BAvaH%29%29) | `rAjatA` (`tal`), `rAjatva` (`tva`), `rAjya` (`zyaY`) |

`vati` (5.1.115 - 5.1.117) takes any stem. That the likeness of `tena-tulyam` is in an action is
not checked. Without `(arTa ...)`, the derivation is labelled 5.1.115. The result is an avyaya.
`tad-arham` (5.1.117) is not `tad-arhati` (5.1.63). (Tests: `kashika_5_1.rs`.)

| Expression | Forms |
|---|---|
| [`(tadDita (:prAtipadika brAhmaRa) vati (arTa tena-tulyam))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20brAhmaRa%29%20vati%20%28arTa%20tena-tulyam%29%29) | `brAhmaRavat` (5.1.115) |
| [`(tadDita (:prAtipadika maTurA) vati (arTa tatra-iva))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20maTurA%29%20vati%20%28arTa%20tatra-iva%29%29) | `maTurAvat` (5.1.116) |
| [`(tadDita (:prAtipadika devadatta) vati (arTa tasya-iva))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20devadatta%29%20vati%20%28arTa%20tasya-iva%29%29) | `devadattavat` (5.1.116) |
| [`(tadDita (:prAtipadika rAjan) vati (arTa tad-arham))`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20rAjan%29%20vati%20%28arTa%20tad-arham%29%29) | `rAjavat` (5.1.117) |

## `sup`: subantas

```text
(sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA] [BAzitapuMska])
```

`LINGA` is required. `VIBHAKTI` and `VACANA` are optional, and an omitted slot expands to all of
its values, so you can ask for one form, one vibhakti, one vacana, or the whole paradigm. They
are told apart by value, and the vibhakti comes first if both are given. Numbers work in both
slots: `1`-`7` for the vibhakti and `1`, `2`, `3` for eka, dvi, bahu. A number is read by position
(first slot vibhakti, second slot vacana), so a lone number is a vibhakti. To ask for one vacana in
all vibhaktis, use its name (`dvi`).
(Tests: `kashika_1_1.rs`, `kashika_2_3.rs`, `kashika_7_3.rs`.)

| Expression | Forms |
|---|---|
| [`(sup (:prAtipadika bahu) puM praTamA bahu)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20bahu%29%20puM%20praTamA%20bahu%29) | `bahavaH` |
| [`(sup (:prAtipadika pawu) puM samboDanam eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20pawu%29%20puM%20samboDanam%20eka%29) | `pawo` |
| [`(sup (:prAtipadika vfkza) puM tftIyA dvi)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20vfkza%29%20puM%20tftIyA%20dvi%29) | `vfkzAByAm` |
| [`(sup (:prAtipadika paTin) puM praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20paTin%29%20puM%20praTamA%20eka%29) | `panTAH` |
| [`(sup (:prAtipadika rAma) puM praTamA)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20rAma%29%20puM%20praTamA%29) | `rAmaH`, `rAmO`, `rAmAH` (the three vacanas) |
| [`(sup (:prAtipadika rAma) puM 3 eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20rAma%29%20puM%203%20eka%29) | same as `tftIyA eka`: `rAmeRa` |
| [`(sup (:prAtipadika rAma) puM 3 1)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20rAma%29%20puM%203%201%29) | the same: numbers are `VIBHAKTI` then `VACANA` (`1` eka, `2` dvi, `3` bahu) |
| [`(sup (:prAtipadika rAma) puM dvi)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20rAma%29%20puM%20dvi%29) | the dual in all 8 vibhaktis |
| [`(sup (:prAtipadika rAma) puM)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20rAma%29%20puM%29) | the full paradigm, as an 8 by 3 table |
| [`(sup (:prAtipadika BUri) napuMsaka caturTI eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20BUri%29%20napuMsaka%20caturTI%20eka%29) | `BUriRe` |
| [`(sup (:prAtipadika BUri) napuMsaka BAzitapuMska caturTI eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20BUri%29%20napuMsaka%20BAzitapuMska%20caturTI%20eka%29) | `BUraye`, `BUriRe` |

### `BAzitapuMska`: words that are also used in the masculine

`BAzitapuMska` is an optional flag, off by default, that goes after the linga (or after the last
slot): `(sup (:prAtipadika BUri) napuMsaka BAzitapuMska caturTI eka)`. It also works in a
`(:sup ...)` component. It applies only to a neuter ik-stem that is also used in the masculine
with the same meaning, such as `BUri`, `suraBi`, `DAtf`, `jYAtf`, `praDI` and `sulU`. For these,
*tṛtīyādiṣu bhāṣitapuṃskam puṃvad gālavasya* (7.1.74) optionally treats the neuter as a masculine
before an ac-initial vibhakti from the instrumental onward (the singular of the instrumental,
dative, ablative, genitive and locative, the genitive and locative dual, and the genitive plural).
So the derivation gives both forms: `BUraye` (masculine) and `BUriRe` (neuter). Words such as
`trapu` and `jatu` are not bhāṣitapuṃska (their neuter and masculine meanings differ), so leave the
flag off for them: the engine has no way to know the meaning, so the flag must be given. An avyaya
cannot take it.
(Tests: `kashika_7_1.rs`.)

### Output shape

`sup` and `tiN` print the full prakriyā history only when both the vibhakti (or purusha) and the
vacana are given. Otherwise they print a table of just the forms, with vacanas as columns:

```text
(sup (:prAtipadika rAma) puM 3)                 (sup (:prAtipadika rAma) puM)
          eka     dvi       bahu                              eka     dvi    bahu
3 tftIyA  rAmeRa  rAmAByAm  rAmEH               1 praTamA     rAmaH   ...    ...
                                                ...
                                                8 samboDanam  rAma    ...    ...
```

- No vibhakti: 8 rows, one per vibhakti. A sarvanāma (`tad`, `yuzmad`, `asmad`, `sarva`, ...) has
  no samboDanam, so its table has 7 rows. (It is detected by rule 1.1.27 in the derivation.)
- A vibhakti but no vacana: one row.
- A vacana but no vibhakti: one column, with all rows.
- Several forms in one cell (variants) are joined with ` / `, and an empty cell is `-`.
- A nested base that derives several forms (such as a `:tadDita`) prints one table per form,
  under a `===== FORM =====` title.
- The same holds for `tiN`, with the three purushas (praTama, maDyama, uttama) as the rows.
- `tiN` derives each pada separately. A dhatu that takes both padas gets two tables, parasmaipada
  first, under `===== parasmEpadam =====` and `===== Atmanepadam =====`. A dhatu with one pada
  (including every karmani and bhAve derivation, which is Atmanepada) gets one table and no
  heading. With a single purusha and vacana, each pada's prakriya is printed under its heading.

```text
(tiN (:DAtu (ci\Y svAdi)) (la~w kartari))
===== parasmEpadam =====
         eka     dvi               bahu
praTama  cinoti  cinutaH           cinvanti
maDyama  cinozi  cinuTaH           cinuTa
uttama   cinomi  cinvaH / cinuvaH  cinmaH / cinumaH

===== Atmanepadam =====
         eka     dvi                 bahu
praTama  cinute  cinvAte             cinvate
maDyama  cinuze  cinvATe             cinuDve
uttama   cinve   cinvahe / cinuvahe  cinmahe / cinumahe
```

### Avyayas

An avyaya takes no linga, vibhakti or vacana. Mark a plain word with `(:avyaya TEXT)`. A
krdanta whose pratyaya makes avyayas (such as `ktvA`) is detected automatically, and so is a
taddhitanta whose pratyaya makes avyayas by 1.1.38 (such as `cvi~`, `tasil`, `Sas`).

| Expression | Forms |
|---|---|
| [`(sup (:avyaya ca))`](index.html?tab=advanced&lisp=%28sup%20%28%3Aavyaya%20ca%29%29) | `ca` |
| [`(sup (:kft (:DAtu (BU BvAdi)) ktvA))`](index.html?tab=advanced&lisp=%28sup%20%28%3Akft%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20ktvA%29%29) | `BUtvA` |
| [`(sup (:tadDita (:prAtipadika Sukla) cvi~))`](index.html?tab=advanced&lisp=%28sup%20%28%3AtadDita%20%28%3AprAtipadika%20Sukla%29%20cvi~%29%29) | `SuklI` |

### nyāp stems

A plain `(:prAtipadika TEXT)` stem is not marked as ending in a nyāp-pratyaya (ṅī, āp, ūṅ), so
rules that need that, such as the su-lopa of 6.1.68, do not apply. Use `(:nyAp TEXT)` for a stem
that ends in one. This is the `nyap(...)` helper in the Kaumudi tests (`kaumudi_09.rs`).

| Expression | Forms |
|---|---|
| [`(sup (:nyAp ramA) strI tftIyA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AnyAp%20ramA%29%20strI%20tftIyA%20eka%29) | `ramayA` |
| [`(sup (:nyAp nadI) strI praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AnyAp%20nadI%29%20strI%20praTamA%20eka%29) | `nadI` |
| [`(sup (:prAtipadika nadI) strI praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20nadI%29%20strI%20praTamA%20eka%29) | `nadIH` (compare `lakzmIH`) |
| [`(sup (:nyAp strI) strI praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AnyAp%20strI%29%20strI%20praTamA%20eka%29) | `strI` |

A stem derived with `(:strI ...)` is already marked this way.

## `samAsa`: compounds

```text
(samAsa SAMASA_TYPE SUP SUP+ SAMASA_OPTION*)
```

Each pada is a full `(:sup ...)` component. An avyaya pada (as the first member of an avyayībhāva,
or a nañ) can be written `(:sup (:avyaya TEXT))` or, as shorthand, `(:avyaya TEXT)`; the two mean the
same. The type is a Rust variant name, matched case-insensitively. `kevala` (2.1.4) is a samāsa of
no other type: the padas are only joined by sandhi, as in `nEka` (`na` + `eka`).
(Tests: `kashika_1_1.rs`, `kashika_2_2.rs`.)

`vidyut_cli` prints the *vigraha-vākya* of a samāsa before its forms, with one line for the samāsa and
one for each compound that it contains (`nEkamAya: nEkaH mAyaH yasya saH`, then `nEka: na ekaH`).
It is written from the padas as they are given, so a different vibhakti gives a different
vigraha. A word with several forms is written once, in parentheses with its forms joined by ` / `
(`sarvayogAH ( viniHsftAH / vinissftAH ) ( yasmAd / yasmAt ) saH`; the spaces keep the mark apart from
Devanagari text, where `/` is a svara mark); the line stands for every sentence that
chooses one form of each word. A type with no vigraha yet (such as `ekadeSin`) prints none.
The samāsa on each line is followed by its linga in parentheses (`navarAtra (napuMsaka)`). The
sūtras decide it for a dvigu and an avyayībhāva (`triloka (strI)`, though `tri` and `loka` are
masculine), and any other samāsa has the linga that the expression gives. A bare `(samAsa ...)` has
no linga to give, so a line shows none unless a sūtra decides it. A `tadDita` or `strI` expression
whose base is a samāsa (and a `sup` of one) shows the vigraha of that samāsa, with no linga:
`(tadDita (:samAsa tatpuruza (:avyaya anu) (:sup (:prAtipadika yoga) puM praTamA eka)) Wak)` shows
`anuyoga: anu yogaH`.
A `kft` expression whose `(upapada ...)` is a samāsa shows the vigraha of that samāsa, in the linga of
the upapada: the upapada `jagadAdi` shows `jagadAdi: jagataH AdiH`.
A `kft` expression with an `(upapada ...)` also shows the vigraha of the compound that the krdanta
makes with its upapada (2.2.19). It is the upapada, in the vibhakti it was given with, and the
dhatu as a `laT` verb: `(kft (:DAtu (qukf\Y tanAdi)) aR (upapada kumBa))` shows
`kumBakAra: kumBaH karoti`, and an ubhayapadī dhatu gives one line for each pada. A krdanta in
karmaṇi or bhāve prayoga, one that is an avyaya, and one with an avyaya upapada show none.
The exception is a `Kal` krdanta with an upapada of 3.3.126. Its vigraha is `kfcCraM` (for `dus` and
`dur`) or `akfcCraM` (for `Izat` and `su`) and the dhatu, with its upasargas, in `tumun`:
`(kft (:DAtu (BU BvAdi) (upasarga anu)) Kal (upapada (:avyaya su)))` shows
`svanuBava: akfcCram anuBavitum`. The first word ends in `m` before a vowel. This is so in any
prayoga, and whether or not the upapada is written as an `(:avyaya ...)`. (Write `su` as one: as
plain text it also gives the wrong forms `suMkara` and `suNkara`.)
A short form that cannot be declined is written as a full word in the vigraha, and the samāsa
itself still uses the short form. `su` is written as `SoBana` (an adjective that agrees with the
next member in linga, vibhakti and vacana) or as the avyaya `suzWu`, `ku` as `kutsita` and `dur`
as `duzwa`. A short form with several senses gives one vigraha for each sense. For example,
`(samAsa tatpuruza (:avyaya su) (:sup (:prAtipadika kfta) puM praTamA eka))` gives `SoBanaH kftaH`
and `suzWu kftaH`, joined by ` / ` on the samāsa's line. A full word that is given as it is stays
as it is, and an avyayībhāva keeps the short form (`madrARAm samfdDiH` for `su` and `madra`).
In code, use `LispEvaluator::derive_vigraha_steps` or `Vyakarana::derive_vigraha_steps`
(`derive_vigraha_steps_with_linga` for a samāsa that was given a linga).

`(anuSatikAdi true)` says that the samāsa is a word of the *anuśatikādi-gaṇa* (7.3.20). Before a
taddhita with a `Yit`, `Rit` or `kit` marker, both its first vowel and the first vowel of its last
member then get vṛddhi: `anu` + `yoga` with `Wak` gives `Anuyogika`, and `AnuyOgika` with the option.
The gaṇa is an *ākṛti-gaṇa*, so the option lets you add a word that the engine does not list. The
words that it lists (`anuSatika`, `sarvaloka`, `aBigama`, ...) need no option, whether they are given
as one pratipādika or as a samāsa of their two members.

`(arTa saMjYAyAm)` (`SamasaArtha::Samjnayam`) says that the samāsa is used as a name. Rule 5.4.155
*na saṃjñāyām* then blocks *kap* (5.4.151 - 5.4.154), so the optional *kap* of 5.4.154 gives only the
plain form. Without an artha, the optional *kap* gives both forms. `artha` is an alias of `arTa`,
and the Rust name `Samjnayam` is accepted as an alias of `saMjYAyAm`.

`(arTa AkroSa)` (`SamasaArtha::Akrosha`) says that the samāsa is used to abuse someone. Rule 6.3.21
*ākrośe* then keeps the ṣaṣṭhī of the first member of a ṣaṣṭhī-tatpuruṣa (`cOrasyakula`), and 6.3.22
makes that optional before `putra` (`dAsyAHputra`, `dAsIputra`). Without an artha the sup is deleted
(`cOrakula`). The Rust name `Akrosha` is accepted as an alias of `AkroSa`. The same `saMjYAyAm`
artha is what 6.3.4 (`manasAdatta`) and 6.3.9 (`araRyetilaka`) need for their aluk.

| Expression | Forms |
|---|---|
| [`(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka))`](index.html?tab=advanced&lisp=%28samAsa%20tatpuruza%20%28%3Asup%20%28%3AprAtipadika%20rAjan%29%20puM%20zazWI%20eka%29%20%28%3Asup%20%28%3AprAtipadika%20puruza%29%20puM%20praTamA%20eka%29%29) | `rAjapuruza` |
| [`(samAsa tatpuruza (:sup (:tadDita (:prAtipadika Sukla) cvi~)) (:sup (:kft (:DAtu (qukf\Y tanAdi)) ktvA)))`](index.html?tab=advanced&lisp=%28samAsa%20tatpuruza%20%28%3Asup%20%28%3AtadDita%20%28%3AprAtipadika%20Sukla%29%20cvi~%29%29%20%28%3Asup%20%28%3Akft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20ktvA%29%29%29) | `SuklIkftya` |
| [`(samAsa bahuvrIhi (:sup (:prAtipadika padma) napuMsaka praTamA eka) (:sup (:prAtipadika nABa) puM praTamA eka))`](index.html?tab=advanced&lisp=%28samAsa%20bahuvrIhi%20%28%3Asup%20%28%3AprAtipadika%20padma%29%20napuMsaka%20praTamA%20eka%29%20%28%3Asup%20%28%3AprAtipadika%20nABa%29%20puM%20praTamA%20eka%29%29) | `padmanABa`, `padmanABaka` |
| [`(samAsa bahuvrIhi (:sup (:prAtipadika padma) napuMsaka praTamA eka) (:sup (:prAtipadika nABa) puM praTamA eka) (arTa saMjYAyAm))`](index.html?tab=advanced&lisp=%28samAsa%20bahuvrIhi%20%28%3Asup%20%28%3AprAtipadika%20padma%29%20napuMsaka%20praTamA%20eka%29%20%28%3Asup%20%28%3AprAtipadika%20nABa%29%20puM%20praTamA%20eka%29%20%28arTa%20saMjYAyAm%29%29) | `padmanABa` |
| [`(samAsa avyayIBAva (:sup (:avyaya upa)) (:sup (:prAtipadika agni) puM praTamA eka))`](index.html?tab=advanced&lisp=%28samAsa%20avyayIBAva%20%28%3Asup%20%28%3Aavyaya%20upa%29%29%20%28%3Asup%20%28%3AprAtipadika%20agni%29%20puM%20praTamA%20eka%29%29) | `upAgni` |
| [`(samAsa bahuvrIhi (:sup (:prAtipadika UQa) puM praTamA eka) (:sup (:prAtipadika raTa) puM praTamA eka))`](index.html?tab=advanced&lisp=%28samAsa%20bahuvrIhi%20%28%3Asup%20%28%3AprAtipadika%20UQa%29%20puM%20praTamA%20eka%29%20%28%3Asup%20%28%3AprAtipadika%20raTa%29%20puM%20praTamA%20eka%29%29) | `UQaraTa` |
| [`(samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka))`](index.html?tab=advanced&lisp=%28samAsa%20kevala%20%28%3Aavyaya%20na%29%20%28%3Asup%20%28%3AprAtipadika%20eka%29%20puM%20praTamA%20eka%29%29) | `nEka` |

## `strI`: feminine stems

```text
(strI PRATIPADIKA STRI_OPTION*)

STRI_OPTION := (arTa STRI_ARTHA)   ; e.g. (arTa vayasi-praTame)
```

Derives the feminine stem (the strī-pratyaya step). (Tests: `kashika_4_1.rs`.)

`(arTa vayasi-praTame)` (`StriArtha::VayasiPrathame`) selects 4.1.20 *vayasi prathame*, which adds
*NIp* to an a-ending stem that denotes the first stage of life, as in *kumārī* and *kiśorī*. Without
an artha, the words `kumAra` and `kizora` give both the *NIp* and the *wAp* form; every other
a-ending stem gives only the *wAp* form. `artha` is an alias of `arTa`, and the Rust name
`VayasiPrathame` is accepted as an alias of `vayasi-praTame`.

| Expression | Forms |
|---|---|
| [`(strI (:prAtipadika nara))`](index.html?tab=advanced&lisp=%28strI%20%28%3AprAtipadika%20nara%29%29) | `narA` |
| [`(strI (:prAtipadika bahu))`](index.html?tab=advanced&lisp=%28strI%20%28%3AprAtipadika%20bahu%29%29) | `bahvI`, `bahu` |
| [`(strI (:prAtipadika kumAra) (arTa vayasi-praTame))`](index.html?tab=advanced&lisp=%28strI%20%28%3AprAtipadika%20kumAra%29%20%28arTa%20vayasi-praTame%29%29) | `kumArI` |
| [`(strI (:prAtipadika kumAra))`](index.html?tab=advanced&lisp=%28strI%20%28%3AprAtipadika%20kumAra%29%29) | `kumArA`, `kumArI` |

## `vAkya`: sentences

```text
(vAkya PADA PADA+)

PADA := SUP                                           ; a full (:sup ...) component
      | (:tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]) TIN_OPTION*)
```

Derives a sentence from two or more padas (`Vyakarana::derive_vakyas`) and joins them in order, applying the sandhi rules between them (here 6.1.114: *rāmaḥ bhavati* → *rāmo bhavati*). A pada is treated as sentence-internal, so only the last pada gets its pausa form (e.g. a final visarga). The result has a space between the padas. The derivation of each pada on its own is shown first (as `bases`), followed by the steps that join the padas. A pada with several forms gives one sentence per form. A vowel sandhi that joins two padas writes them without a separator (*latā* + *indraḥ* is `latendraH`, *latā* + *āgamyamānam* is `latAgamyamAnam`); padas that stay apart (a hiatus, as in *rāma āgacchati*) are separated by a space. When an initial `a` is dropped after `o` (6.1.113), an avagraha replaces the space (*rāmo 'nugacchati* is `rAmo'nugacCati`). The same happens for a final `e` or `o` before `a` (6.1.109: *hare 'tra* is `hare'tra`). A `:sup` needs every slot (an avyaya needs none), as in `samAsa`. A `:tiN` is the
same as `tiN`; if a purusha or vacana is omitted it expands to all of its values, and the result is
the cross product of the forms of every pada.

| Expression | Forms |
|---|---|
| [`(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))`](index.html?tab=advanced&lisp=%28vAkya%20%28%3Asup%20%28%3AprAtipadika%20rAma%29%20puM%20praTamA%20eka%29%20%28%3AtiN%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20%28la~w%20kartari%20praTama%20eka%29%29%29) | `rAmo Bavati` |

## Chaining

A kṛdanta or taddhitānta can be the base of another derivation. Use `(:kft ...)` or
`(:tadDita ...)` where a pratipādika is expected.
(See `create_krdanta` and `create_taddhitanta` in `test_utils`, used by `kashika_1_2.rs`.)

| Expression | Forms |
|---|---|
| [`(tadDita (:tadDita (:prAtipadika upagu) aR) tva)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AtadDita%20%28%3AprAtipadika%20upagu%29%20aR%29%20tva%29) | `Opagavatva` |
| [`(tadDita (:kft (:DAtu (qukf\Y tanAdi)) tfc) tva)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3Akft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20tfc%29%20tva%29) | `kartftva` |
| [`(tiN (:nAmaDAtu (:kft (:DAtu (aSa~ BvAdi)) lyuw) kyac) (la~w kartari Prathama eka))`](index.html?tab=advanced&lisp=%28tiN%20%28%3AnAmaDAtu%20%28%3Akft%20%28%3ADAtu%20%28aSa~%20BvAdi%29%29%20lyuw%29%20kyac%29%20%28la~w%20kartari%20Prathama%20eka%29%29) | `aSanIyati`, `aSanAyati` |

If a nested `:tadDita` derives several forms, the outer derivation is applied to **each** of
them and every result is printed:

| Expression | Forms |
|---|---|
| [`(tadDita (:tadDita (:prAtipadika yuvan) izWan) tva)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AtadDita%20%28%3AprAtipadika%20yuvan%29%20izWan%29%20tva%29) | `yavizWatva`, `kanizWatva` |
| [`(sup (:tadDita (:prAtipadika yuvan) izWan) puM praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AtadDita%20%28%3AprAtipadika%20yuvan%29%20izWan%29%20puM%20praTamA%20eka%29) | `yavizWaH`, `kanizWaH` |

`(:samAsa SAMASA_TYPE SUP SUP+ SAMASA_OPTION*)` is a samāsa used as a pratipādika, with the same
arguments as `samAsa`. Like `:kft` and `:tadDita`, it is a base that another derivation
completes, so tripadi runs once, on the final word, rather than on the samāsa alone. The history
shows the samāsa's own derivation first, then a `base derived` line, then the derivation of the
final word:

| Expression | Forms |
|---|---|
| [`(sup (:samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka)) puM praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AsamAsa%20tatpuruza%20%28%3Asup%20%28%3AprAtipadika%20rAjan%29%20puM%20zazWI%20eka%29%20%28%3Asup%20%28%3AprAtipadika%20puruza%29%20puM%20praTamA%20eka%29%29%20puM%20praTamA%20eka%29) | `rAjapuruzaH` |
| [`(sup (:samAsa tatpuruza (:sup (:prAtipadika yogin) puM zazWI eka) (:sup (:prAtipadika ISvara) puM praTamA eka)) puM praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AsamAsa%20tatpuruza%20%28%3Asup%20%28%3AprAtipadika%20yogin%29%20puM%20zazWI%20eka%29%20%28%3Asup%20%28%3AprAtipadika%20ISvara%29%20puM%20praTamA%20eka%29%29%20puM%20praTamA%20eka%29) | `yogISvaraH` |
| [`(samAsa tatpuruza (:sup (:samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka)) puM zazWI eka) (:sup (:prAtipadika putra) puM praTamA eka))`](index.html?tab=advanced&lisp=%28samAsa%20tatpuruza%20%28%3Asup%20%28%3AsamAsa%20tatpuruza%20%28%3Asup%20%28%3AprAtipadika%20rAjan%29%20puM%20zazWI%20eka%29%20%28%3Asup%20%28%3AprAtipadika%20puruza%29%20puM%20praTamA%20eka%29%29%20puM%20zazWI%20eka%29%20%28%3Asup%20%28%3AprAtipadika%20putra%29%20puM%20praTamA%20eka%29%29) | `rAjapuruzaputra` |

An `avyayIBAva` samāsa is indeclinable, so a `sup` over it ignores the linga and the vacana. After
an a-ending one the sup becomes `am` (2.4.83), so `(sup (:samAsa avyayIBAva (:avyaya upa) (:sup
(:prAtipadika kfzRa) puM praTamA eka)) puM zazWI bahu)` gives `upakfzRam`. The pañcamī keeps its
usual ending (`upakfzRAt`), and the tṛtīyā and saptamī also allow it (2.4.84: `upakfzRam`,
`upakfzRena`). Other avyayībhāvas, such as `yaTASakti`, lose the sup (2.4.82).

`(:strI PRATIPADIKA STRI_OPTION*)` is the feminine stem derived by `strI`, usable where a
pratipādika is expected (`PRATIPADIKA := ... | (:strI PRATIPADIKA STRI_OPTION*)`). It is a
*stryanta* pratipādika (`Pratipadika::Stryanta`): the derivation of the base and of its
strī-pratyaya is carried into the samasa or subanta, so later rules can see it (for example, 5.4.153
and 5.4.156 in a bahuvrīhi). Each distinct base becomes one base:

| Expression | Forms |
|---|---|
| [`(sup (:strI (:prAtipadika nara)) strI tftIyA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AstrI%20%28%3AprAtipadika%20nara%29%29%20strI%20tftIyA%20eka%29) | `narayA` |
| [`(sup (:strI (:prAtipadika kumAra) (arTa vayasi-praTame)) strI tftIyA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AstrI%20%28%3AprAtipadika%20kumAra%29%20%28arTa%20vayasi-praTame%29%29%20strI%20tftIyA%20eka%29) | `kumAryA` |
| [`(sup (:strI (:prAtipadika deva)) strI saptamI eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AstrI%20%28%3AprAtipadika%20deva%29%29%20strI%20saptamI%20eka%29) | `devAyAm` |
| [`(sup (:strI (:kft (:DAtu (BU BvAdi)) tavya)) strI zazWI eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AstrI%20%28%3Akft%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20tavya%29%29%20strI%20zazWI%20eka%29) | `BavitavyAyAH` |
| [`(samAsa karmaDAraya (:sup (:prAtipadika mahat) strI praTamA eka) (:sup (:strI (:prAtipadika nara)) strI praTamA eka))`](index.html?tab=advanced&lisp=%28samAsa%20karmaDAraya%20%28%3Asup%20%28%3AprAtipadika%20mahat%29%20strI%20praTamA%20eka%29%20%28%3Asup%20%28%3AstrI%20%28%3AprAtipadika%20nara%29%29%20strI%20praTamA%20eka%29%29) | `mahAnarA` |

Only `sup` and `samAsa` were checked with this base. Use `strI` as the linga.

A subanta can be a base for a kṛdanta's upapada, and for the padas of a samasa, through the
`(:sup ...)` component (see above). It cannot be the base of a `kft` or `tadDita`, since a subanta
is a finished pada.

### How a base is derived

A `(:kft ...)` or `(:tadDita ...)` base is derived on its own before the expression that
uses it starts:

1. The base's rules run to completion in a separate derivation that contains only the base's own
   terms. Nothing around it can affect it. For example, in a `samAsa` a member is not affected by the
   members next to it.
2. The base's terms are not given sandhi, the rules of 8.1, or the rules of the tripāḍī (8.2 - 8.4),
   since those belong to a finished pada. The base also does not decide the linga of the outer
   derivation.
3. The outer derivation then starts from the base's terms, with all their tags and their
   history, and adds its own pratyaya. The `tadDita`, `sup` or `samAsa` expression is the
   command, and it runs sandhi and the tripāḍī once at the end.

So `(tadDita (:kft (:DAtu (dfha~ BvAdi)) kta) izWan)` first derives `dfh + i + ta`, then adds
`izWan`, and `dfh` becomes `dfQ` only when the tripāḍī runs at the end. Rules that were already
applied inside the base (such as guṇa) are not applied again to the same terms. Rules that the new
pratyaya triggers, such as the ṭi-lopa for `izWan`, still apply to the base's terms.

Chains that work through `sup`:

| Expression | Forms |
|---|---|
| [`(sup (:kft (:DAtu (qukf\Y tanAdi)) tfc) puM praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3Akft%20%28%3ADAtu%20%28qukf%5CY%20tanAdi%29%29%20tfc%29%20puM%20praTamA%20eka%29) | `kartA` |
| [`(sup (:tadDita (:prAtipadika upagu) aR) puM praTamA eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AtadDita%20%28%3AprAtipadika%20upagu%29%20aR%29%20puM%20praTamA%20eka%29) | `OpagavaH` |

### Using a derived text as a plain stem

`(:prAtipadika EXPRESSION)` derives any `tiN`, `kft`, `tadDita`, `sup`, `samAsa` or `strI`
expression and uses each distinct resulting text as a basic stem. This differs from `:kft`
and `:tadDita`, which keep the derivation history, so later rules still see a krdanta:

| Expression | Forms |
|---|---|
| [`(tadDita (:kft (:DAtu (dfha~ BvAdi)) kta) izWan)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3Akft%20%28%3ADAtu%20%28dfha~%20BvAdi%29%29%20kta%29%20izWan%29) | `dfhitezWa`, `dfQezWa` |
| [`(tadDita (:prAtipadika (kft (:DAtu (dfha~ BvAdi)) kta)) izWan)`](index.html?tab=advanced&lisp=%28tadDita%20%28%3AprAtipadika%20%28kft%20%28%3ADAtu%20%28dfha~%20BvAdi%29%29%20kta%29%29%20izWan%29) | `dfhitizWa`, `draQizWa` |
| [`(sup (:prAtipadika (kft (:DAtu (BU BvAdi)) tavya)) puM 1 eka)`](index.html?tab=advanced&lisp=%28sup%20%28%3AprAtipadika%20%28kft%20%28%3ADAtu%20%28BU%20BvAdi%29%29%20tavya%29%29%20puM%201%20eka%29) | `BavitavyaH` |

An expression with several results becomes several stems, and each is derived in turn. Prefer
`:kft` and `:tadDita` when the base's own derivation matters.

When a prakriyā is printed with its history, the derivation of the stem comes first, then a marker
line, then the derivation built on it:

```text
dfhitizWa
---------------------------
3.2.102    | dfh + kta
...
1.2.46     | dfh + i + ta
1.2.45     | dfhita
           | ==== base derived: dfhita ====
1.2.45     | dfhita
5.3.55     | dfhita + izWan
...
```

The history is only expanded in the printed output, so the stem is matched by its text. Tables
(which show only forms) are unaffected.

## Errors and limits

- An unknown enum value, option or head is an error and exits with status 1, e.g.
  `error: invalid krt value: nosuch`.
- If a derivation produces nothing, the tool prints `warning: no forms were derived.` and exits 0.
- A `:nAmaDAtu` base must be a plain pratipadika or a `:kft`. A `:tadDita` base is not
  supported by the library, and the tool reports an error instead of passing it on.
- There is no `require` option. Results are never filtered.
- `kft` and `tadDita` take no `sanAdi` or `upasarga` option. Put them on the `(:DAtu ...)` inside.
- `sup` needs a linga unless the base is an avyaya. In `samAsa` and nested `(:sup ...)`, the
  vibhakti and vacana are required too.
- A `samAsa` needs at least two padas. `(strI true)` marks the samasa as feminine.
- `(:DAtu ...)` always needs a gana. `(antargana ...)` is only for `:DAtu`.

## Compact form

`encode_expression` and `decode_expression` (module `vidyut_prakriya::vyakarana_lisp_codec`, and
`encodeLisp` and `decodeLisp` in JavaScript) turn an expression into a short URL-safe string and
back. The CLI has `encode EXPRESSION` and `decode STRING`:

```sh
cargo run --example vidyut_cli -- encode "(kft (:DAtu (BU BvAdi)) tavya)"
# AQEBBAEKAQICQlU7AAD7AwAbGrD6OJfSmGEa4wel_PPL
cargo run --example vidyut_cli -- decode AQEBBAEKAQICQlU7AAD7AwAbGrD6OJfSmGEa4wel_PPL
# (kft (:DAtu (BU BvAdi)) tavya)
```

- **What it holds.** The string holds the parsed expression, not its text. Each word that the
  grammar knows (a command, base, option, pratyaya, gana, ...) is written as its number in a frozen
  word list. Other words (a stem, the upadesha of a dhatu) are written as bytes. A list is a start
  marker, its items and an end marker. A dhatu is therefore always given by its upadesha and gana.
  The format is described at the top of `src/vyakarana_lisp_codec.rs`.
- **What comes back.** The *canonical* expression: on one line, with the aliases of heads and option
  names replaced (`krt` is `kft`, `:dhatu` is `:DAtu`, `artha` is `arTa`). Whitespace is not kept,
  and nothing else changes. It evaluates to the same result. Use **Format** for a readable layout.
  The expression must be in SLP1 (the browser and the CLI convert Devanagari first).
- **Size.** The header and the 16-byte tag make a short expression about as long as its text, but a
  long one is a little over half the length.
- **Changes are detected.** The string ends in a tag (the first 16 bytes of an HMAC-SHA256 of
  everything before it). A string that was cut, extended, damaged, edited, or made by something
  else is refused with an error, and nothing is decoded. The decoder also refuses input that is not
  in the one form the encoder writes, and expressions over 64 KiB or 64 levels deep.
- **What this does not protect against.** The key is in the source code and so in the web app, so
  it is **not secret**. Someone who reads the source can make a string that decodes. The tag is a
  safeguard against accidents and casual edits, not against a determined forger. The key id in the
  header allows a later version to change the key, and then older strings stop decoding.
- **Stability.** The word list (`src/vyakarana_lisp_vocab.rs`) must never be reordered or edited,
  only appended to, and a test checks this. Other tests hold the encoding of sample expressions.
  A change to the format needs a new format version.
- **The dhatu is not checked.** Decoding does not look up a dhatu in the dhatupatha. A string with
  a dhatu that does not exist decodes, and evaluating the expression reports the error.

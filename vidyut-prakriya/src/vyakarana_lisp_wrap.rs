//! A Lisp-style expression language for the *vyakarana* APIs. (unstable)
//!
//! This module parses expressions such as
//! `(tiN (:DAtu (BU BvAdi)) (la~w kartari Prathama eka))` into the argument types of
//! `Vyakarana` (`Tinanta`, `Krdanta`, `Taddhitanta`, `Subanta`, `Samasa` and `Pratipadika`),
//! derives them, and returns the results as plain data (`Evaluation`). It does no I/O and has no
//! opinion on script: all text is SLP1. A front end (such as `examples/vidyut_cli.rs`) is
//! responsible for reading input, transliterating, and printing.
//!
//! ### Example
//!
//! ```
//! use vidyut_prakriya::vyakarana_lisp_wrap::*;
//! use vidyut_prakriya::{Dhatupatha, Vyakarana};
//!
//! let v = Vyakarana::new();
//! let dhatupatha = Dhatupatha::from_text("code\tdhatu\tartha\n01.0001\tBU\tsattAyAm")?;
//! let lisp = LispEvaluator::new(&v, &dhatupatha);
//! let sexp = parse("(tiN (:DAtu (BU BvAdi)) (la~w kartari Prathama eka))")?;
//! let result = lisp.evaluate(&sexp)?;
//! assert_eq!(result.blocks.len(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ### Grammar
//!
//! ```text
//! (tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]) TIN_OPTION*)
//! (kft DHATU KRT KRT_OPTION*)
//! (tadDita PRATIPADIKA TADDHITA TADDHITA_OPTION*)
//! (tadDita PRATIPADIKA * (arTa TADDHITA_ARTHA))  ; every pratyaya that the sense allows
//! (sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA] [BAzitapuMska])
//! (sup PRATIPADIKA)                          ; PRATIPADIKA is an avyaya
//! (samAsa SAMASA_TYPE SUP SUP+ SAMASA_OPTION*)
//! (strI PRATIPADIKA)
//! (vAkya PADA PADA+)
//!
//! PADA := SUP
//!       | (:tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]) TIN_OPTION*)
//! SUP := (:sup PRATIPADIKA LINGA VIBHAKTI VACANA [BAzitapuMska])   ; all slots required
//!      | (:sup PRATIPADIKA)                         ; PRATIPADIKA is an avyaya
//!      | (:avyaya TEXT)                             ; in a samAsa or vAkya: same as (:sup (:avyaya TEXT))
//! LINGA := puM | strI | napuMsaka
//! VIBHAKTI := praTamA | dvitIyA | tftIyA | caturTI | paYcamI | zazWI | saptamI | samboDanam
//!            | 1 | 2 | 3 | 4 | 5 | 6 | 7       ; numeric aliases for praTamA ... saptamI
//! VACANA := eka | dvi | bahu | 1 | 2 | 3       ; a number is a vacana only in the second slot
//! SAMASA_TYPE := avyayIBAva | tatpuruza | karmaDAraya | dvigu | ekadeSin | bahuvrIhi | kevala
//!              | dvandva | samAhAradvandva | samAhAradvigu
//!
//! DHATU := (:DAtu (UPADESHA GANA) OPTION*)         ; `:dhatu` is an alias of `:DAtu`
//!        | (:nAmaDAtu PRATIPADIKA [NAMA_SANADI] OPTION*)
//! OPTION := (sanAdi SANADI+)         ; e.g. (sanAdi Ric san)
//!         | (upasarga PREFIX+)       ; e.g. (upasarga pra upa)
//!         | (gati WORD)              ; :DAtu only. A UryAdi word or antar, e.g. (gati antar)
//!         | (gati cvi WORD)          ; 5.4.50, with kf, BU or as, e.g. (gati cvi Sukla)
//!         | (gati qAc WORD)          ; 5.4.57 with kf, BU or as, e.g. (gati qAc pawat);
//!                                    ; 5.4.58 - 5.4.67 and 5.4.67.1 with kf, e.g. (gati qAc duHKa)
//!         | (antargana ANTARGANA)     ; :DAtu only, e.g. (antargana Kutadi)
//!
//! PRATIPADIKA := (:prAtipadika TEXT)
//!              | (:prAtipadika EXPRESSION)                            ; its derived text, as a basic stem
//!              | (:avyaya TEXT)
//!              | (:nyAp TEXT)                                         ; a stem that ends in a nyAp-pratyaya
//!              | (:kft DHATU KRT KRT_OPTION*)                         ; a krdanta as a base
//!              | (:tadDita PRATIPADIKA TADDHITA TADDHITA_OPTION*)    ; a taddhitanta as a base
//!              | (:samAsa SAMASA_TYPE SUP SUP+ SAMASA_OPTION*)        ; a samasa as a base
//!              | (:strI PRATIPADIKA)                                  ; the feminine stem
//! TIN_OPTION := (mANyoge true)       ; 6.4.74: skip the aT and AT agamas (mA BUt)
//! KRT_OPTION := (arTa KRT_ARTHA)     ; e.g. (arTa kartA)
//!             | (lakAra LAKARA)       ; Satf and SAnac only
//!             | (prayoga PRAYOGA)     ; Satf and SAnac only
//!             | (upapada TEXT)        ; a basic pratipadika, used as puM prathama ekavacana
//!             | (upapada SUP)         ; a full (:sup ...) component
//!             | (upapada (:avyaya TEXT))  ; same as (upapada (:sup (:avyaya TEXT)))
//! TADDHITA_OPTION := (arTa TADDHITA_ARTHA)  ; e.g. (arTa tasya-apatyam)
//! SAMASA_OPTION := (strI true) | (arTa SAMASA_ARTHA)  ; e.g. (arTa saMjYAyAm), (arTa AkroSa)
//!               | (anuSatikAdi true)                 ; 7.3.20
//!                | (vigraha-pada YAD)         ; a form of `yad` or a vibhakti, e.g. (vigraha-pada yasmin)
//! ```
//!
//! `KRT` is an SLP1 label or variant name of a kRt pratyaya. `BaseKrt` is tried before `Unadi`; the
//! prefix `uRAdi:` selects an `Unadi` only (`uRAdi:Ru`, since `Ru` alone is the `BaseKrt` `ru`).
//! `unAdi:` is accepted as an alias of `uRAdi:`.
//! `TADDHITA` is the same for taddhita pratyayas. In place of a `TADDHITA`, `*` tries each of them
//! and shows those that derive a form with the sense of `(arTa ...)`, which must be given. It is
//! allowed only in a `(tadDita ...)` command, not in a nested one. `KRT_ARTHA` and `TADDHITA_ARTHA` are SLP1
//! labels in the words of the sutra, with a hyphen between words (`kartA`, `tasya-apatyam`). The
//! Rust variant names (`Karta`, `TasyaApatyam`) are accepted as aliases, matched exactly.
//!
//! Chaining: a krdanta or taddhitanta can be the base of another derivation, e.g.
//! `(tadDita (:tadDita (:prAtipadika upagu) aR) tva)`. A `:nAmaDAtu` base may be either a
//! bare text (`putra`) or a pratipadika expression, e.g.
//! `(:nAmaDAtu (:kft (:DAtu (aSa~ BvAdi)) lyuw) kyac)`.
//!
//! In `sup`, an omitted `VIBHAKTI` and/or `VACANA` expands to all of its values, so
//! `(sup (:prAtipadika rAma) puM)` prints the whole paradigm (24 forms). They are told apart by
//! value, and the vibhakti must come first. An avyaya (`(:avyaya TEXT)`, or a krdanta such as
//! `ktvA`) takes no linga, vibhakti or vacana.
//!
//! The tool warns on stderr if an expression derives 50 or more results.
//!
//! A nested `:tadDita` can derive several forms. The outer derivation is applied to each
//! distinct form, and every result is printed (nothing is filtered).
//!
//! Head aliases: `:dhatu` for `:DAtu`, `:krt`, `:kfdanta` and `:krdanta` for `:kft`, `krt` for
//! `kft`, `:taddhita` and `:tadDitAnta` for `:tadDita`, `taddhita` for `tadDita`, `:stri` for `:strI`, and `:namadhatu` for `:nAmaDAtu`. The options `sanadi`, `artha` and
//! `lakara` are aliases of `sanAdi`, `arTa` and `lakAra`.
//!
//! Every option is a parenthesized list that starts with its name, e.g. `(sanAdi san)`. A
//! dhatu's prefixes are `(upasarga pra upa)`.
//!
//! `PURUSHA` and `VACANA` are both optional. Any slot that is omitted expands to all of its values
//! (praTama, maDyama, uttama; eka, dvi, bahu), so `(la~w kartari Prathama)` derives three forms and
//! `(la~w kartari)` derives nine. The two are told apart by value, so `(la~w kartari dvi)` derives
//! the dual in every purusha. If both are given, the purusha must come first.
//!
//! For `:nAmaDAtu`, `NAMA_SANADI` must be one of `kAmyac`, `kyaN`, `kyac` or `Ric`. If it is omitted,
//! the derivation picks the pratyaya using the rules in 3.1 (for example, `(:nAmaDAtu lohita)`
//! gets `kyaN` from 3.1.13). Any `(sanAdi ...)` option is applied *after* the nama-sanadi.
//!
//! Enum values (gana, lakAra, prayoga, purusha, vacana, sanAdi, antargana) may be written either
//! as their SLP1 label (`kryAdi`, `la~w`, `praTama`, `eka`) or as their Rust variant name
//! (`Kryadi`, `Lat`, `Prathama`, `Eka`). Variant names are case-insensitive. The lakaras are
//! `la~w li~w lu~w lf~w le~w lo~w laN viDili~N ASIrli~N lu~N lf~N`, and the prayogas are
//! `kartari`, `karmaRi` and `BAve`.
//!
//! `UPADESHA` must be the dhatu's aupadeshika form exactly as it appears in `dhatupatha.tsv`,
//! including svaras (e.g. `jYA\`, not `jYA`). Mind your shell's quoting rules for `\`.
use crate::args::GatiKind;
use crate::args::*;
use crate::core::{history_samjnas, TermSamjnas};
use crate::core::{Decision, Rule};
use crate::vyakarana_lisp_artha::*;
use crate::{Dhatupatha, Prakriya, Vyakarana};
use std::cell::RefCell;

/// A parsed Lisp expression.
#[derive(Clone, Debug)]
pub enum Sexp {
    /// A bare word.
    Atom(String),
    /// A parenthesized list.
    List(Vec<Sexp>),
}

impl Sexp {
    /// Returns this value as an atom, or an error.
    pub fn as_atom(&self) -> Result<&str, String> {
        match self {
            Sexp::Atom(s) => Ok(s),
            Sexp::List(_) => Err(format!("expected an atom but found a list: {:?}", self)),
        }
    }

    /// Returns this value as a list, or an error.
    pub fn as_list(&self) -> Result<&[Sexp], String> {
        match self {
            Sexp::List(items) => Ok(items),
            Sexp::Atom(s) => Err(format!("expected a list but found `{}`", s)),
        }
    }

    /// Returns a copy of this value with `f` applied to every atom.
    ///
    /// Front ends use this to normalize input, such as by transliterating it to SLP1.
    pub fn map_atoms(self, f: &mut impl FnMut(&str) -> String) -> Sexp {
        match self {
            Sexp::Atom(a) => Sexp::Atom(f(&a)),
            Sexp::List(items) => Sexp::List(items.into_iter().map(|x| x.map_atoms(f)).collect()),
        }
    }
}

/// Splits `input` into `(`, `)`, and atom tokens.
pub fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for c in input.chars() {
        match c {
            '(' | ')' => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
                tokens.push(c.to_string());
            }
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// Parses a single expression starting at `*pos`.
fn parse_sexp(tokens: &[String], pos: &mut usize) -> Result<Sexp, String> {
    let token = tokens
        .get(*pos)
        .ok_or_else(|| "unexpected end of input".to_string())?;
    *pos += 1;
    match token.as_str() {
        "(" => {
            let mut items = Vec::new();
            loop {
                match tokens.get(*pos).map(|s| s.as_str()) {
                    None => return Err("missing closing `)`".to_string()),
                    Some(")") => {
                        *pos += 1;
                        return Ok(Sexp::List(items));
                    }
                    Some(_) => items.push(parse_sexp(tokens, pos)?),
                }
            }
        }
        ")" => Err("unexpected `)`".to_string()),
        atom => Ok(Sexp::Atom(atom.to_string())),
    }
}

/// Parses `input` into a `Sexp`. All text is left as written.
pub fn parse(input: &str) -> Result<Sexp, String> {
    let tokens = tokenize(input);
    let mut pos = 0;
    let sexp = parse_sexp(&tokens, &mut pos)?;
    if pos != tokens.len() {
        return Err(format!(
            "unexpected trailing input starting at `{}`",
            tokens[pos]
        ));
    }
    Ok(sexp)
}

/// Parses an enum value from either its SLP1 label or its (case-insensitive) variant name.
macro_rules! parse_enum {
    ($T:ident, $s:expr) => {{
        let s: &str = $s;
        $T::iter()
            .find(|x| x.as_str() == s)
            .or_else(|| $T::iter().find(|x| format!("{:?}", x).eq_ignore_ascii_case(s)))
            .ok_or_else(|| format!("invalid {} value: `{}`", stringify!($T), s))
    }};
}

/// The spellings of the lakaras in the Lisp grammar. The anubandhas are those of the pratyaya.
///
/// The Rust variant names (`Lat`, ...) are accepted as aliases.
const LAKARA_LABELS: [(Lakara, &str); 11] = [
    (Lakara::Lat, "la~w"),
    (Lakara::Lit, "li~w"),
    (Lakara::Lut, "lu~w"),
    (Lakara::Lrt, "lf~w"),
    (Lakara::Let, "le~w"),
    (Lakara::Lot, "lo~w"),
    (Lakara::Lan, "laN"),
    (Lakara::VidhiLin, "viDili~N"),
    (Lakara::AshirLin, "ASIrli~N"),
    (Lakara::Lun, "lu~N"),
    (Lakara::Lrn, "lf~N"),
];

/// Parses a lakara from its label (`la~w`), its library label (`la~N`) or its variant name
/// (`Lat`, case-insensitive).
fn parse_lakara(s: &str) -> Result<Lakara, String> {
    LAKARA_LABELS
        .iter()
        .find(|(_, label)| *label == s)
        .map(|(l, _)| *l)
        .or_else(|| Lakara::iter().find(|x| x.as_str() == s))
        .or_else(|| Lakara::iter().find(|x| format!("{:?}", x).eq_ignore_ascii_case(s)))
        .ok_or_else(|| {
            let all: Vec<_> = LAKARA_LABELS
                .iter()
                .map(|(_, l)| format!("`{l}`"))
                .collect();
            format!("invalid lakara: `{s}` (expected one of {})", all.join(", "))
        })
}

/// Parses a prayoga: `kartari`, `karmaRi` or `BAve` (SLP1, so case matters). `Bhave` also works.
fn parse_prayoga(s: &str) -> Result<Prayoga, String> {
    Prayoga::iter()
        .find(|x| x.as_str() == s)
        .or_else(|| (s.eq_ignore_ascii_case("Bhave")).then_some(Prayoga::Bhave))
        .ok_or_else(|| format!("invalid prayoga: `{s}` (expected `kartari`, `karmaRi` or `BAve`)"))
}

/// Options shared by `:DAtu` and `:nAmaDAtu`.
#[derive(Default)]
struct DhatuOptions {
    sanadi: Vec<Sanadi>,
    /// The prefixes in the order written, from `upasarga` and `gati` options. A `gati` has a
    /// `GatiKind`.
    prefixes: Vec<(String, Option<GatiKind>)>,
    antargana: Option<Antargana>,
    artha: Option<DhatuArtha>,
    /// `(vyatyAsa)`: use the upadesha as written, without looking it up in the dhatupatha.
    as_written: bool,
}

/// Parses the values of a `gati` option: a word that is a gati as it stands (`UrI`, `antar`), or `cvi` or `qAc`
/// and the word that takes it (`cvi Sukla`).
fn parse_gati(values: &[&str]) -> Result<(String, Option<GatiKind>), String> {
    let usage = "expected `(gati WORD)`, `(gati cvi WORD)` or `(gati qAc WORD)`. Write one gati \
                 in each `(gati ...)`";
    let is_pratyaya = |x: &str| x == "cvi" || x == "qAc";
    match values {
        [word] if !is_pratyaya(word) => Ok((word.to_string(), Some(GatiKind::Pada))),
        ["cvi", word] => Ok((word.to_string(), Some(GatiKind::Cvi))),
        ["qAc", word] => Ok((word.to_string(), Some(GatiKind::DAc))),
        _ => Err(usage.to_string()),
    }
}

/// Adds the prefixes of the `upasarga` and `gati` options to `dhatu`, in order.
fn with_lisp_prefixes(dhatu: Dhatu, prefixes: &[(String, Option<GatiKind>)]) -> Dhatu {
    prefixes.iter().fold(dhatu, |d, (word, gati)| match gati {
        Some(kind) => d.with_gati(*kind, word),
        None => d.with_prefix(word),
    })
}

/// Normalizes trailing options into `(name, values)` pairs, keeping each value as an expression.
///
/// Each option is written as `(name v1 v2 ...)`.
fn collect_raw_options(items: &[Sexp]) -> Result<Vec<(&str, Vec<&Sexp>)>, String> {
    let mut options: Vec<(&str, Vec<&Sexp>)> = Vec::new();
    for item in items {
        match item {
            Sexp::Atom(name) => {
                return Err(format!(
                    "expected an option such as `({} VALUE)`, found `{}`",
                    name, name
                ))
            }
            Sexp::List(list) => {
                let name = list
                    .first()
                    .ok_or_else(|| "empty option list".to_string())?
                    .as_atom()?;
                options.push((name, list[1..].iter().collect()));
            }
        }
    }
    Ok(options)
}

/// Like `collect_raw_options`, but every value must be an atom.
fn collect_options(items: &[Sexp]) -> Result<Vec<(&str, Vec<&str>)>, String> {
    collect_raw_options(items)?
        .into_iter()
        .map(|(name, values)| {
            let values: Result<Vec<_>, _> = values.into_iter().map(|v| v.as_atom()).collect();
            Ok((name, values?))
        })
        .collect()
}

/// Returns the single value of an option, or an error if it has none or several.
fn single_value<'a>(name: &str, values: &[&'a str]) -> Result<&'a str, String> {
    match values {
        [v] => Ok(v),
        _ => Err(format!("`{}` takes exactly one value", name)),
    }
}

/// Returns the single value of an option as an expression.
fn single_expr<'a>(name: &str, values: &[&'a Sexp]) -> Result<&'a Sexp, String> {
    match values {
        [v] => Ok(v),
        _ => Err(format!("`{}` takes exactly one value", name)),
    }
}

/// Checks that `items` starts with the atom `head`.
/// Maps an alias of an expression head to its canonical spelling, and leaves other heads as-is.
///
/// - `:dhatu` is `:DAtu`
/// - `:krt`, `:kfdanta` and `:krdanta` are `:kft`
/// - `krt` is `kft`
/// - `:taddhita` and `:tadDitAnta` are `:tadDita`
/// - `taddhita` is `tadDita`
/// - `:namadhatu` and `:nAmaDatu` are `:nAmaDAtu`
/// - `:stri` is `:strI`
/// The flag of a `sup` for a pratipadika that is also used in the masculine (7.1.74).
const BHASHITA_PUMSKA: &str = "BAzitapuMska";

pub(crate) fn canonical_head(head: &str) -> &str {
    match head {
        ":dhatu" => ":DAtu",
        ":krt" | ":kfdanta" | ":krdanta" => ":kft",
        "krt" => "kft",
        ":taddhita" | ":tadDitAnta" => ":tadDita",
        "taddhita" => "tadDita",
        ":namadhatu" | ":nAmaDatu" => ":nAmaDAtu",
        ":stri" => ":strI",
        other => other,
    }
}

/// Returns the samasa that `pratipadika` is built on, looking through taddhitantas and
/// stryantas (`anuyoga` in `AnuyOgika`).
fn samasa_under(pratipadika: &Pratipadika) -> Option<Samasa> {
    match pratipadika {
        Pratipadika::Samasa(samasa) => Some((**samasa).clone()),
        Pratipadika::Taddhitanta(t) => samasa_under(t.pratipadika()),
        Pratipadika::Stryanta(s) => samasa_under(s.pratipadika()),
        // A samasa in the upapada of a krdanta.
        Pratipadika::Krdanta(k) => k.upapada().and_then(|u| samasa_under(u.pratipadika())),
        _ => None,
    }
}

/// Like `samasa_under`, with the linga and vacana of the samasa if its pada says so: a samasa that
/// is the upapada of a krdanta is in the linga and vacana of that upapada. Another samasa has none.
fn samasa_under_with_agreement(
    pratipadika: &Pratipadika,
) -> Option<(Samasa, Option<(Linga, Vacana)>)> {
    match pratipadika {
        Pratipadika::Krdanta(k) => {
            let upapada = k.upapada()?;
            match upapada.pratipadika() {
                Pratipadika::Samasa(samasa) => {
                    let agreement = Some((upapada.linga(), upapada.vacana()));
                    Some(((**samasa).clone(), agreement))
                }
                other => samasa_under_with_agreement(other),
            }
        }
        other => samasa_under(other).map(|samasa| (samasa, None)),
    }
}

fn expect_head(items: &[Sexp], head: &str) -> Result<(), String> {
    match items.first().map(|x| x.as_atom()) {
        Some(Ok(h)) if canonical_head(h) == head => Ok(()),
        _ => Err(format!("expected `({} ...)`", head)),
    }
}

/// Parses a `DhatuArtha` from its SLP1 label (`hetuBaye`) or its Rust variant name (`Hetubhaya`).
fn parse_dhatu_artha(name: &str, value: &str) -> Result<DhatuArtha, String> {
    match dhatu_artha_from_label(value) {
        Some(artha) => Ok(artha),
        None => parse_artha(name, value),
    }
}

/// Parses a `KrtArtha` from its SLP1 label (`kartA`) or its Rust variant name (`Karta`).
fn parse_krt_artha(name: &str, value: &str) -> Result<KrtArtha, String> {
    match krt_artha_from_label(value) {
        Some(artha) => Ok(artha),
        None => parse_artha(name, value),
    }
}

/// Parses a `TaddhitaArtha` from its SLP1 label (`tasya-apatyam`) or its Rust variant name
/// (`TasyaApatyam`).
fn parse_taddhita_artha(name: &str, value: &str) -> Result<TaddhitaArtha, String> {
    match taddhita_artha_from_label(value) {
        Some(artha) => Ok(artha),
        None => parse_artha(name, value),
    }
}

/// Written in place of a taddhita pratyaya, in a `(tadDita ...)` command only: each pratyaya.
const ANY_TADDHITA: &str = "*";

/// Returns whether `sexp` is a taddhita expression whose pratyaya is `*`.
fn has_any_taddhita(sexp: &Sexp) -> bool {
    matches!(
        sexp.as_list().ok().and_then(|items| items.get(2)),
        Some(Sexp::Atom(x)) if x == ANY_TADDHITA
    )
}

/// The error for a `*` in an expression that is a part of another one.
fn nested_any_taddhita_error() -> String {
    "`*` is allowed only in a `(tadDita ...)` command, not in a nested taddhita expression"
        .to_string()
}

/// Parses a `SamasaArtha` from its SLP1 label (`saMjYAyAm`) or its Rust variant name
/// (`Samjnayam`).
fn parse_samasa_artha(name: &str, value: &str) -> Result<SamasaArtha, String> {
    match samasa_artha_from_label(value) {
        Some(artha) => Ok(artha),
        None => parse_artha(name, value),
    }
}

/// Parses a `StriArtha` from its SLP1 label (`vayasi-praTame`) or its Rust variant name
/// (`VayasiPrathame`).
fn parse_stri_artha(name: &str, value: &str) -> Result<StriArtha, String> {
    match stri_artha_from_label(value) {
        Some(artha) => Ok(artha),
        None => parse_artha(name, value),
    }
}

/// Parses an `Artha` enum from its Rust variant name (e.g. `TasyaApatyam`), through serde.
fn parse_artha<'a, T: serde::Deserialize<'a>>(name: &str, value: &'a str) -> Result<T, String> {
    use serde::de::IntoDeserializer;
    let de: serde::de::value::StrDeserializer<'a, serde::de::value::Error> =
        value.into_deserializer();
    T::deserialize(de).map_err(|_| format!("invalid value for `{}`: `{}`", name, value))
}

/// The prefix that selects an `Unadi` in a krt slot (`uRAdi:Ru`).
const UNADI_PREFIX: &str = "uRAdi:";

/// An alias of `UNADI_PREFIX`, read as if it were `uRAdi:`.
const UNADI_PREFIX_ALIAS: &str = "unAdi:";

/// Returns `word` with the alias `unAdi:` replaced by `uRAdi:`. Other words are returned as is.
pub(crate) fn canonical_krt_word(word: &str) -> std::borrow::Cow<'_, str> {
    match word.strip_prefix(UNADI_PREFIX_ALIAS) {
        Some(rest) => std::borrow::Cow::Owned(format!("{}{}", UNADI_PREFIX, rest)),
        None => std::borrow::Cow::Borrowed(word),
    }
}

/// The engine's label for kvip, which has no `i` (its `v` is what remains of it).
const KVIP_ENGINE_LABEL: &str = "kvp";

/// What the Lisp grammar shows for kvip: the traditional name.
const KVIP_LISP_LABEL: &str = "kvip";

/// Returns the label that the Lisp grammar shows for a krt `label` of the engine.
///
/// The engine labels kvip `kvp`, but the grammar writes it `kvip`. `kvi~p` and `kvp` are also
/// accepted when a krt is read, so earlier expressions still work. The label of an `Unadi` may
/// have the `uRAdi:` prefix.
fn lisp_krt_label(label: &str) -> String {
    match label.strip_prefix(UNADI_PREFIX) {
        Some(rest) => format!("{}{}", UNADI_PREFIX, lisp_krt_label(rest)),
        None if label == KVIP_ENGINE_LABEL => KVIP_LISP_LABEL.to_string(),
        None => label.to_string(),
    }
}

/// Returns the text of a term as the Lisp grammar shows it. See `lisp_krt_label`.
fn lisp_term_text(text: &str) -> String {
    lisp_krt_label(text)
}

/// Returns the expression `(kft DHATU KRT ...)` of `krdanta`, in SLP1, or `None` if it has a part
/// that the grammar cannot write here: a dhatu with a gati or an artha, a namadhatu whose base is
/// not a plain pratipadika, a krt artha, an upapada or a required text.
///
/// Evaluating the result gives the krdanta again, so `(sup EXPRESSION LINGA)` is its subanta.
///
/// ```
/// use vidyut_prakriya::args::*;
/// use vidyut_prakriya::vyakarana_lisp_wrap::krdanta_lisp;
///
/// let bhu = Dhatu::mula_with_antargana("BU".try_into().unwrap(), Gana::Bhvadi, Antargana::Kutadi);
/// let krdanta = Krdanta::new(bhu.with_prefix("anu"), BaseKrt::ac);
/// assert_eq!(
///     krdanta_lisp(&krdanta).unwrap(),
///     "(kft (:DAtu (BU BvAdi) (antargana kuwAdi) (upasarga anu)) ac)"
/// );
/// ```
pub fn krdanta_lisp(krdanta: &Krdanta) -> Option<String> {
    krdanta_expression(krdanta, "kft")
}

/// Returns the expression `(sup (:kft DHATU KRT ...) LINGA)` of the first case, singular words of
/// `krdanta` in `linga`, in SLP1, or `None` in the cases of `krdanta_lisp`.
///
/// ```
/// use vidyut_prakriya::args::*;
/// use vidyut_prakriya::vyakarana_lisp_wrap::subanta_lisp;
///
/// let bhu = Dhatu::mula("BU".try_into().unwrap(), Gana::Bhvadi);
/// let krdanta = Krdanta::new(bhu, BaseKrt::ac);
/// assert_eq!(
///     subanta_lisp(&krdanta, Linga::Stri).unwrap(),
///     "(sup (:kft (:DAtu (BU BvAdi)) ac) strI)"
/// );
/// ```
pub fn subanta_lisp(krdanta: &Krdanta, linga: Linga) -> Option<String> {
    Some(format!(
        "(sup {} {})",
        krdanta_expression(krdanta, ":kft")?,
        linga.as_str()
    ))
}

/// Returns the expression of `krdanta` with `command` as the first word, which is `kft` or `:kft`.
fn krdanta_expression(krdanta: &Krdanta, command: &str) -> Option<String> {
    if krdanta.upapada().is_some() || krdanta.artha().is_some() || krdanta.require().is_some() {
        return None;
    }
    let dhatu = krdanta.dhatu();
    if dhatu.artha().is_some() || (0..dhatu.prefixes().len()).any(|i| dhatu.gati_kind(i).is_some())
    {
        return None;
    }

    let mut options = String::new();
    if let Some(antargana) = dhatu.antargana() {
        options += &format!(" (antargana {})", antargana.as_str());
    }
    if !dhatu.prefixes().is_empty() {
        options += &format!(" (upasarga {})", dhatu.prefixes().join(" "));
    }
    if !dhatu.sanadi().is_empty() {
        let labels: Vec<_> = dhatu.sanadi().iter().map(|x| x.as_str()).collect();
        options += &format!(" (sanAdi {})", labels.join(" "));
    }

    let head = match dhatu {
        Dhatu::Mula(m) => format!("(:DAtu ({} {})", m.aupadeshika(), m.gana().as_str()),
        Dhatu::Nama(n) => {
            let Pratipadika::Basic(basic) = n.pratipadika() else {
                return None;
            };
            let sanadi = n
                .nama_sanadi()
                .map_or(String::new(), |x| format!(" {}", x.as_str()));
            format!("(:nAmaDAtu (:prAtipadika {}){}", basic.text(), sanadi)
        }
    };

    let krt = match krdanta.krt() {
        Krt::Base(b) => lisp_krt_label(b.as_str()),
        Krt::Unadi(unadi) => format!("{}{}", UNADI_PREFIX, lisp_krt_label(unadi.as_str())),
    };
    let mut out = format!("({} {}{}) {}", command, head, options, krt);
    if let Some(lakara) = krdanta.lakara() {
        out += &format!(" (lakAra {})", lakara.as_str());
    }
    if let Some(prayoga) = krdanta.prayoga() {
        out += &format!(" (prayoga {})", prayoga.as_str());
    }
    out += ")";
    Some(out)
}

/// Parses a krt-pratyaya from its SLP1 label or variant name.
///
/// `BaseKrt` is tried first, then `Unadi`. A few labels are in both, and `BaseKrt` wins. The old
/// spelling `kvi~p` of kvip is accepted, and so is the alias `unAdi:` of `uRAdi:`.
pub fn parse_krt(s: &str) -> Result<Krt, String> {
    let s = if s == "kvi~p" { "kvip" } else { s };
    let s = canonical_krt_word(s);
    let s = &s.replace("uRAdi:kvi~p", "uRAdi:kvip");
    // `uRAdi:Ru` selects the Unadi even when a BaseKrt matches the label.
    if let Some(label) = s.strip_prefix(UNADI_PREFIX) {
        return parse_enum!(Unadi, label)
            .map(Krt::from)
            .map_err(|_| format!("invalid uRAdi value: `{}`", label));
    }
    if let Ok(k) = parse_enum!(BaseKrt, s) {
        return Ok(Krt::from(k));
    }
    if let Ok(unadi) = parse_enum!(Unadi, s) {
        return Ok(Krt::from(unadi));
    }
    Err(format!("invalid krt value: `{}`", s))
}

/// The values that an expression accepts in its enum-valued slots, for editors that suggest them.
///
/// Every value is accepted by the evaluator. Labels are in SLP1.
#[derive(Clone, Debug, Default)]
pub struct Completions {
    /// Kṛt-pratyayas (`BaseKrt`, then `Unadi`).
    pub krts: Vec<String>,
    /// Taddhita-pratyayas.
    pub taddhitas: Vec<String>,
    /// Lakāras (`la~w`).
    pub lakaras: Vec<String>,
    /// Prayogas (`kartari`).
    pub prayogas: Vec<String>,
    /// Puruṣas.
    pub purushas: Vec<String>,
    /// Vacanas.
    pub vacanas: Vec<String>,
    /// Vibhaktis.
    pub vibhaktis: Vec<String>,
    /// Lingas.
    pub lingas: Vec<String>,
    /// Ganas.
    pub ganas: Vec<String>,
    /// Antarganas.
    pub antarganas: Vec<String>,
    /// Sanādi-pratyayas (for `(sanAdi ...)`).
    pub sanadis: Vec<String>,
    /// The sanādi-pratyayas that a `:nAmaDAtu` takes directly.
    pub nama_sanadis: Vec<String>,
    /// Samāsa types.
    pub samasa_types: Vec<String>,
    /// Values of `(arTa ...)` on a kṛdanta.
    pub krt_arthas: Vec<String>,
    /// Values of `(arTa ...)` on a taddhitānta.
    pub taddhita_arthas: Vec<String>,
    /// Values of `(arTa ...)` on a dhātu.
    pub dhatu_arthas: Vec<String>,
    /// Values of `(arTa ...)` on a strī-pratyaya (`strI`).
    pub stri_arthas: Vec<String>,
    /// Values of `(arTa ...)` on a samāsa.
    pub samasa_arthas: Vec<String>,
    /// The words that `(gati WORD)` takes, each with the sūtra that makes it a gati.
    pub gati_padas: Vec<(String, String)>,
    /// The words that `(gati qAc WORD)` takes with `kf` by 5.4.58 - 5.4.67 and the vārttika
    /// 5.4.67.1, each with its rule.
    pub qac_kr_words: Vec<(String, String)>,
    /// Labels of `taddhita_arthas`, each with the rule that introduces the meaning (see
    /// `TaddhitaArtha::sutra`). A meaning that no single rule introduces is left out.
    pub taddhita_artha_sutras: Vec<(String, String)>,
}

/// Returns the values that the expression grammar accepts in its enum-valued slots.
pub fn completions() -> Completions {
    fn labels<T>(it: impl Iterator<Item = T>, f: impl Fn(&T) -> String) -> Vec<String> {
        it.map(|x| f(&x)).collect()
    }
    let mut krts = labels(BaseKrt::iter(), |x| lisp_krt_label(x.as_str()));
    krts.extend(labels(Unadi::iter(), |x| lisp_krt_label(x.as_str())));
    krts.dedup();
    let mut seen = std::collections::HashSet::new();
    krts.retain(|k| seen.insert(k.clone()));
    // An uṇādi that a base kṛt shadows (`Ru` is read as `ru`) is reached with the `uRAdi:` prefix.
    for unadi in Unadi::iter() {
        let label = unadi.as_str();
        if parse_krt(label).ok() != Some(Krt::from(unadi)) {
            krts.push(lisp_krt_label(&format!("{}{}", UNADI_PREFIX, label)));
        }
    }

    Completions {
        krts,
        taddhitas: labels(Taddhita::iter(), |x| x.as_str().to_string()),
        // The labels of a lakara carry anubandhas, so list the grammar's own spellings.
        lakaras: LAKARA_LABELS.iter().map(|(_, l)| l.to_string()).collect(),
        prayogas: labels(Prayoga::iter(), |x| x.as_str().to_string()),
        purushas: labels(Purusha::iter(), |x| x.as_str().to_string()),
        vacanas: labels(Vacana::iter(), |x| x.as_str().to_string()),
        vibhaktis: labels(Vibhakti::iter(), |x| x.as_str().to_string()),
        lingas: labels(Linga::iter(), |x| x.as_str().to_string()),
        ganas: labels(Gana::iter(), |x| x.as_str().to_string()),
        antarganas: labels(Antargana::iter(), |x| x.as_str().to_string()),
        sanadis: labels(Sanadi::iter(), |x| x.as_str().to_string()),
        nama_sanadis: labels(
            Sanadi::iter().filter(|s| s.is_namadhatu() || *s == Sanadi::Ric),
            |x| x.as_str().to_string(),
        ),
        samasa_types: SAMASA_TYPES
            .iter()
            .map(|(name, _)| name.to_string())
            .collect(),
        krt_arthas: labels(KrtArtha::iter(), |x| krt_artha_label(*x).to_string()),
        taddhita_arthas: labels(TaddhitaArtha::iter(), |x| {
            taddhita_artha_label(*x).to_string()
        }),
        dhatu_arthas: DHATU_ARTHA_LABELS
            .iter()
            .map(|(_, l)| l.to_string())
            .collect(),
        stri_arthas: STRI_ARTHA_LABELS
            .iter()
            .map(|(_, l)| l.to_string())
            .collect(),
        samasa_arthas: SAMASA_ARTHA_LABELS
            .iter()
            .map(|(_, l)| l.to_string())
            .collect(),
        gati_padas: crate::dhatu_karya::gati_padas()
            .map(|(word, sutra)| (word.to_string(), sutra.to_string()))
            .collect(),
        taddhita_artha_sutras: TaddhitaArtha::iter()
            .filter_map(|a| {
                let label = crate::vyakarana_lisp_artha::taddhita_artha_label(a);
                a.sutra()
                    .map(|sutra| (label.to_string(), sutra.to_string()))
            })
            .collect(),
        qac_kr_words: crate::taddhita::QAC_KR_WORDS
            .iter()
            .map(|(word, rule)| (word.to_string(), rule.code().to_string()))
            .collect(),
    }
}

/// Converts `text` to an `Slp1String`, with an error message that names the offending character.
fn slp1(text: &str) -> Result<Slp1String, String> {
    Slp1String::from(text).map_err(|e| match text.chars().find(|c| !c.is_ascii()) {
        Some(c) => format!(
            "invalid SLP1 text `{}`: `{}` (U+{:04X}) is not an ASCII SLP1 character. Devanagari \
             must be converted to SLP1 first (the CLI and the web app do this), and some marks, \
             such as most Vedic tone marks, have no SLP1 equivalent.",
            text, c, c as u32
        ),
        None => format!("invalid SLP1 text `{}`: {:?}", text, e),
    })
}

fn parse_basic_pratipadika(text: &str) -> Result<Pratipadika, String> {
    Ok(Pratipadika::basic(slp1(text)?))
}

/// Parses a vibhakti by name, or by number (`1` is praTamA ... `7` is saptamI).
pub fn parse_vibhakti(text: &str) -> Result<Vibhakti, String> {
    let name = match text {
        "1" => "praTamA",
        "2" => "dvitIyA",
        "3" => "tftIyA",
        "4" => "caturTI",
        "5" => "paYcamI",
        "6" => "zazWI",
        "7" => "saptamI",
        _ => text,
    };
    parse_enum!(Vibhakti, name)
}

/// Parses a purusha by name, or by number (`1` is praTama, `2` maDyama, `3` uttama).
pub fn parse_purusha(text: &str) -> Result<Purusha, String> {
    let name = match text {
        "1" => "praTama",
        "2" => "maDyama",
        "3" => "uttama",
        _ => text,
    };
    parse_enum!(Purusha, name)
}

/// Parses a vacana by name, or by number (`1` is eka, `2` is dvi, `3` is bahu).
pub fn parse_vacana(text: &str) -> Result<Vacana, String> {
    let name = match text {
        "1" => "eka",
        "2" => "dvi",
        "3" => "bahu",
        _ => text,
    };
    parse_enum!(Vacana, name)
}

/// Splits the optional `[VIBHAKTI] [VACANA]` atoms of a subanta expression.
///
/// Names are classified by value, not by position. If both are given, the vibhakti must come
/// first. A slot that is omitted is returned as `None`.
///
/// A number is ambiguous, so it is classified by position: a number in the first slot is a
/// vibhakti (`1`-`7`) and a number in the second slot is a vacana (`1`-`3`). To give only a
/// vacana, use its name.
fn eval_vibhakti_vacana(atoms: &[&str]) -> Result<(Option<Vibhakti>, Option<Vacana>), String> {
    if atoms.len() > 2 {
        return Err("expected `[VIBHAKTI] [VACANA]` after the linga".to_string());
    }
    let is_number = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    let mut vibhakti = None;
    let mut vacana = None;
    for (i, text) in atoms.iter().enumerate() {
        let (as_vibhakti, as_vacana) = if is_number(text) {
            if i == 0 {
                (parse_vibhakti(text).ok(), None)
            } else {
                (None, parse_vacana(text).ok())
            }
        } else {
            (parse_vibhakti(text).ok(), parse_vacana(text).ok())
        };
        if let Some(v) = as_vibhakti {
            if vibhakti.is_some() {
                return Err(format!("vibhakti given more than once (at `{}`)", text));
            }
            if vacana.is_some() {
                return Err(format!("vibhakti `{}` must come before the vacana", text));
            }
            vibhakti = Some(v);
        } else if let Some(v) = as_vacana {
            if vacana.is_some() {
                return Err(format!("vacana given more than once (at `{}`)", text));
            }
            vacana = Some(v);
        } else if is_number(text) {
            return Err(if i == 0 {
                format!("`{}` is not a vibhakti number (expected 1 ... 7)", text)
            } else {
                format!("`{}` is not a vacana number (expected 1, 2 or 3)", text)
            });
        } else {
            return Err(format!(
                "`{}` is neither a vibhakti (praTamA ... samboDanam, or 1 ... 7) nor a vacana \
                 (eka, dvi, bahu, or 1 ... 3)",
                text
            ));
        }
    }
    Ok((vibhakti, vacana))
}

/// The samasa types, in the order that the docs list them, with their names in expressions.
///
/// Names are SLP1, so they are matched exactly (`dvigu`, not `Dvigu`).
const SAMASA_TYPES: [(&str, SamasaType); 10] = [
    ("avyayIBAva", SamasaType::Avyayibhava),
    ("tatpuruza", SamasaType::Tatpurusha),
    ("karmaDAraya", SamasaType::Karmadharaya),
    ("dvigu", SamasaType::Dvigu),
    ("ekadeSin", SamasaType::Ekadeshin),
    ("bahuvrIhi", SamasaType::Bahuvrihi),
    ("kevala", SamasaType::Kevala),
    ("dvandva", SamasaType::Dvandva),
    ("samAhAradvandva", SamasaType::SamaharaDvandva),
    ("samAhAradvigu", SamasaType::SamaharaDvigu),
];

/// Parses a samasa type from its name in an expression.
fn parse_samasa_type(s: &str) -> Result<SamasaType, String> {
    SAMASA_TYPES
        .iter()
        .find(|(name, _)| *name == s)
        .map(|(_, t)| *t)
        .ok_or_else(|| {
            format!(
                "invalid samasa type: `{}` (expected one of {})",
                s,
                SAMASA_TYPES
                    .iter()
                    .map(|(name, _)| *name)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

/// Returns whether `sexp` is a `(:sup ...)` component, or a bare `(:avyaya ...)` component (which
/// is shorthand for `(:sup (:avyaya ...))`).
fn is_sup_component(sexp: &Sexp) -> bool {
    matches!(sexp, Sexp::List(items)
        if matches!(items.first(), Some(Sexp::Atom(head)) if head == ":sup" || head == ":avyaya"))
}

/// Expands a bare `(:avyaya TEXT)` component to `(:sup (:avyaya TEXT))`. Any other component is
/// returned as it is.
fn expand_avyaya_component(sexp: &Sexp) -> Sexp {
    match sexp {
        Sexp::List(items) if matches!(items.first(), Some(Sexp::Atom(head)) if head == ":avyaya") => {
            Sexp::List(vec![Sexp::Atom(":sup".to_string()), sexp.clone()])
        }
        _ => sexp.clone(),
    }
}

/// Evaluates `(LAKARA PRAYOGA [PURUSHA] [VACANA])`.
///
/// The optional trailing atoms are classified by value, not by position: an atom that names a
/// purusha fills the purusha slot, and one that names a vacana fills the vacana slot. If given,
/// the purusha must come before the vacana. Any slot that is omitted expands to all of its values
/// (praTama, maDyama, uttama; eka, dvi, bahu) in order. In the BAve prayoga, the only values are
/// praTama and eka: an omitted slot means those, and any other value is an error.
#[allow(clippy::type_complexity)]
fn eval_params(sexp: &Sexp) -> Result<(Lakara, Prayoga, Vec<Purusha>, Vec<Vacana>), String> {
    let params = sexp.as_list()?;
    if params.len() < 2 || params.len() > 4 {
        return Err("expected `(LAKARA PRAYOGA [PURUSHA] [VACANA])`".to_string());
    }
    let lakara = parse_lakara(params[0].as_atom()?)?;
    let prayoga = parse_prayoga(params[1].as_atom()?)?;

    let mut purusha = None;
    let mut vacana = None;
    let is_number = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    for (i, param) in params[2..].iter().enumerate() {
        let text = param.as_atom()?;
        // A number is read by position: `1`-`3` is a purusha in the first slot and a vacana in
        // the second slot.
        let (as_purusha, as_vacana) = if is_number(text) {
            if i == 0 {
                (parse_purusha(text).ok(), None)
            } else {
                (None, parse_vacana(text).ok())
            }
        } else {
            (parse_purusha(text).ok(), parse_vacana(text).ok())
        };
        if let Some(p) = as_purusha {
            if purusha.is_some() {
                return Err(format!("purusha given more than once (at `{}`)", text));
            }
            if vacana.is_some() {
                return Err(format!("purusha `{}` must come before the vacana", text));
            }
            purusha = Some(p);
        } else if let Some(v) = as_vacana {
            if vacana.is_some() {
                return Err(format!("vacana given more than once (at `{}`)", text));
            }
            vacana = Some(v);
        } else if is_number(text) {
            return Err(format!(
                "`{}` is not a {} number (expected 1, 2 or 3)",
                text,
                if i == 0 { "purusha" } else { "vacana" }
            ));
        } else {
            return Err(format!(
                "`{}` is neither a purusha (praTama, maDyama, uttama, or 1 ... 3) nor a vacana \
                 (eka, dvi, bahu, or 1 ... 3)",
                text
            ));
        }
    }

    // BAve takes only praTama puruza and ekavacana, so those are what an omitted slot means, and
    // anything else is an error.
    let bhave = prayoga == Prayoga::Bhave;
    if bhave {
        if purusha.is_some_and(|p| p != Purusha::Prathama) {
            return Err("BAve takes only praTama puruza".to_string());
        }
        if vacana.is_some_and(|v| v != Vacana::Eka) {
            return Err("BAve takes only ekavacana".to_string());
        }
    }
    let purushas = match purusha {
        Some(p) => vec![p],
        None if bhave => vec![Purusha::Prathama],
        None => Purusha::iter().collect(),
    };
    let vacanas = match vacana {
        Some(v) => vec![v],
        None if bhave => vec![Vacana::Eka],
        None => Vacana::iter().collect(),
    };
    Ok((lakara, prayoga, purushas, vacanas))
}

/// The number of results at or above which `evaluate` adds a warning.
pub const MANY_RESULTS: usize = 50;

/// A table of forms: one row per row label, one column per column label.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Table {
    /// The label of each row.
    pub row_labels: Vec<String>,
    /// The label of each column.
    pub col_labels: Vec<String>,
    /// `cells[row][col]` is the distinct forms in that cell, in derivation order.
    pub cells: Vec<Vec<Vec<String>>>,
    /// `derivations[row][col][k]` is the derivation of `cells[row][col][k]`. A table built with
    /// `from_entries` has no derivations, so every inner list is empty.
    pub derivations: Vec<Vec<Vec<Derivation>>>,
}

impl Table {
    /// Builds a table from `(row, column, forms)` entries. Rows and columns appear in the order
    /// they are first seen.
    pub fn from_entries(entries: Vec<(String, String, Vec<String>)>) -> Self {
        let mut row_labels: Vec<String> = Vec::new();
        let mut col_labels: Vec<String> = Vec::new();
        for (r, c, _) in &entries {
            if !row_labels.contains(r) {
                row_labels.push(r.clone());
            }
            if !col_labels.contains(c) {
                col_labels.push(c.clone());
            }
        }
        let mut cells = vec![vec![Vec::new(); col_labels.len()]; row_labels.len()];
        for (r, c, forms) in entries {
            let i = row_labels.iter().position(|x| *x == r).expect("row exists");
            let j = col_labels.iter().position(|x| *x == c).expect("col exists");
            cells[i][j] = forms;
        }
        let derivations = vec![vec![Vec::new(); col_labels.len()]; row_labels.len()];
        Self {
            row_labels,
            col_labels,
            cells,
            derivations,
        }
    }

    /// Builds a table from `(row, column, derivations)` entries. A cell lists the distinct texts
    /// of its derivations, and keeps the first derivation of each text.
    pub fn from_derivations(entries: Vec<(String, String, Vec<Derivation>)>) -> Self {
        let mut forms = Vec::new();
        let mut kept = Vec::new();
        for (r, c, ds) in entries {
            let mut texts: Vec<String> = Vec::new();
            let mut firsts: Vec<Derivation> = Vec::new();
            for d in ds {
                if !texts.contains(&d.text) {
                    texts.push(d.text.clone());
                    firsts.push(d);
                }
            }
            forms.push((r.clone(), c.clone(), texts));
            kept.push((r, c, firsts));
        }
        let mut table = Self::from_entries(forms);
        for (r, c, firsts) in kept {
            let i = table
                .row_labels
                .iter()
                .position(|x| *x == r)
                .expect("row exists");
            let j = table
                .col_labels
                .iter()
                .position(|x| *x == c)
                .expect("col exists");
            table.derivations[i][j] = firsts;
        }
        table
    }

    /// Returns whether no cell has any form.
    pub fn is_empty(&self) -> bool {
        self.cells.iter().flatten().all(|c| c.is_empty())
    }
}

/// Returns the name of the text that `rule` comes from.
fn rule_source(rule: &Rule) -> &'static str {
    match rule {
        Rule::Ashtadhyayi(_) => "ashtadhyayi",
        Rule::Varttika(_) => "varttika",
        Rule::Dhatupatha(_) => "dhatupatha",
        Rule::Kashika(_) => "kashika",
        Rule::Linganushasana(_) => "linganushasanam",
        Rule::Kaumudi(_) => "kaumudi",
        Rule::Unadipatha(_) => "unadi",
        Rule::Phit(_) => "phit",
        Rule::Anyatra(_) => "anyatra",
    }
}

/// An elided (empty) term of a step.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ElidedTerm {
    /// The number of terms in the step's `terms` that come before this one.
    pub position: usize,
    /// Its samjnas and the changes to them.
    pub samjnas: TermSamjnas,
}

/// One step of a derivation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step {
    /// The rule code, such as `6.1.77`. Blank for a debug annotation.
    pub code: String,
    /// The text this rule comes from: `ashtadhyayi`, `varttika`, `kaumudi`, `dhatupatha`,
    /// `kashika`, `linganushasanam`, `unadi`, `phit` or `anyatra`.
    pub source: String,
    /// The non-empty terms of the result.
    pub terms: Vec<String>,
    /// For each term in `terms`, whether it was changed from the previous step.
    pub changed: Vec<bool>,
    /// For each term in `terms`, how a display can join it to a neighbour: `previous`, `next` or
    /// empty (see `StepTerm::joins`).
    pub joins: Vec<String>,
    /// For each term in `terms`, whether it is an Agama.
    pub agama: Vec<bool>,
    /// For each term in `terms`, its samjnas and the changes to them.
    pub samjnas: Vec<TermSamjnas>,
    /// The elided terms that this step elided or gave a samjna. `terms` leaves them out.
    pub elided: Vec<ElidedTerm>,
    /// Whether any term of the step was changed from the previous step, including a term that the
    /// step elided (such as by lopa). `terms` leaves out an elided term, and so does `changed`.
    pub any_changed: bool,
    /// Whether this step applied an optional rule that the derivation accepted. Such a step is
    /// worth showing even if it changed nothing (such as the prakritibhava of 6.1.122).
    pub is_choice: bool,
    /// Whether this step is a debug annotation rather than a rule application.
    pub is_debug: bool,
    /// Whether this step is the first after a fragment that was derived on its own (a krdanta,
    /// a taddhitanta or a samasa) has been appended to the history. A display can break here.
    pub fragment_start: bool,
    /// If this step is the first after a samasa that was derived on its own (a member of the
    /// word), the text of that samasa, such as `kAraRI + BU + ta`.
    pub finished_base: Option<String>,
    /// If this step added a taddhita by a sutra or varttika that applies in a particular sense, the label of
    /// that sense, such as `tasya-apatyam`.
    pub taddhita_artha: Option<String>,
}

/// A dhatu that a derivation uses, with its meaning in the dhatupatha.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DhatuInfo {
    /// The dhatu's aupadeshika form, such as `Ci\di~^r`.
    pub upadesha: String,
    /// The meanings of the dhatu in the dhatupatha. A dhatu that appears under several meanings
    /// has them joined with ` / `. The text is empty if the dhatupatha does not list the dhatu.
    pub artha: String,
}

/// A derived form and its history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Derivation {
    /// The final text.
    pub text: String,
    /// The history of this derivation.
    pub steps: Vec<Step>,
    /// The derivations of the stems that this derivation is built on, in the order that they enter
    /// the word. A stem is one that was derived from an expression (see
    /// `(:prAtipadika EXPRESSION)`). A samasa can have one per member.
    pub bases: Vec<Derivation>,
    /// The dhatus that this derivation starts from, in order, with their arthas. A dhatu that one
    /// of `bases` already lists is not listed again.
    pub dhatus: Vec<DhatuInfo>,
}

/// The body of one section of a `Block`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SectionBody {
    /// Full derivations (the expression fully specified a form).
    Derivations(Vec<Derivation>),
    /// A table of forms.
    Table(Table),
}

/// A section of a `Block`, such as the parasmaipada table of a tinanta.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Section {
    /// A heading, set if the block has more than one section, and always for `*` in `tadDita`,
    /// where it is the pratyaya of the section.
    pub heading: Option<String>,
    /// The content.
    pub body: SectionBody,
}

/// The output for one base (a pratipadika or dhatu).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Block {
    /// A title, set only if there is more than one block.
    pub title: Option<String>,
    /// The sections, in order.
    pub sections: Vec<Section>,
}

/// The result of evaluating an expression.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Evaluation {
    /// Warnings for the user (no forms, too many results).
    pub warnings: Vec<String>,
    /// The output, in order.
    pub blocks: Vec<Block>,
    /// The vigraha-vakya of a samasa, from `LispEvaluator::derive_vigraha_steps`. It is empty for
    /// any other expression.
    pub vigraha: Vec<VigrahaStep>,
}

/// Evaluates Lisp-style expressions against a `Vyakarana`.
pub struct LispEvaluator<'a> {
    v: &'a Vyakarana,
    /// The `(upadesha, gana)` pairs in the dhatupatha, used to resolve dhatus.
    dhatus: Vec<(String, Gana)>,
    /// The `(upadesha, gana, artha)` triples in the dhatupatha, used to show a dhatu's artha.
    arthas: Vec<(String, Gana, String)>,
    /// Prakriyas whose text was used as a plain stem, as `(text, prakriya)`.
    bases: RefCell<Vec<(String, Prakriya)>>,
}

impl<'a> LispEvaluator<'a> {
    /// Creates a new evaluator.
    ///
    /// `dhatupatha` is used to resolve a dhatu whose svara and anunasika markers were left out.
    /// Pass an empty dhatupatha to turn that off.
    pub fn new(v: &'a Vyakarana, dhatupatha: &Dhatupatha) -> Self {
        let mut dhatus: Vec<(String, Gana)> = Vec::new();
        let mut arthas: Vec<(String, Gana, String)> = Vec::new();
        for entry in dhatupatha.iter() {
            if let (Some(upadesha), Some(gana)) =
                (entry.dhatu().aupadeshika(), entry.dhatu().gana())
            {
                let triple = (upadesha.to_string(), gana, entry.artha().to_string());
                if !entry.artha().is_empty() && !arthas.contains(&triple) {
                    arthas.push(triple);
                }
                let pair = (upadesha.to_string(), gana);
                if !dhatus.contains(&pair) {
                    dhatus.push(pair);
                }
            }
        }
        Self {
            v,
            dhatus,
            arthas,
            bases: RefCell::new(Vec::new()),
        }
    }

    /// Returns the `Vyakarana` used for derivations.
    pub fn vyakarana(&self) -> &Vyakarana {
        self.v
    }

    /// Returns the `(upadesha, gana)` pairs this evaluator knows.
    pub fn known_dhatus(&self) -> &[(String, Gana)] {
        &self.dhatus
    }

    /// Resolves a dhatu's upadesha against the dhatupatha, so that the markers can be left out.
    ///
    /// An exact match in `gana` is used as-is. Otherwise, the upadesha is compared to the dhatus in
    /// `gana` with svara and anunasika markers (`\`, `^`, `~`) removed from both sides. A single
    /// match is used. Several matches are an error, and no match leaves the text unchanged.
    fn resolve_upadesha(&self, text: &str, gana: Gana) -> Result<String, String> {
        let dhatus = &self.dhatus;
        if dhatus.iter().any(|(u, g)| u == text && *g == gana) {
            return Ok(text.to_string());
        }
        let key = |s: &str| s.replace(['\\', '^', '~'], "");
        let want = key(text);
        let matches: Vec<&str> = dhatus
            .iter()
            .filter(|(u, g)| *g == gana && key(u) == want)
            .map(|(u, _)| u.as_str())
            .collect();
        match matches.as_slice() {
            [] => Ok(text.to_string()),
            [one] => Ok(one.to_string()),
            many => Err(format!(
                "`{}` matches several dhatus in this gana: {}. Write the full upadesha.",
                text,
                many.join(", ")
            )),
        }
    }

    /// Parses the trailing options of a dhatu expression.
    fn parse_options(&self, items: &[Sexp]) -> Result<DhatuOptions, String> {
        let options = collect_options(items)?;

        let mut sanadi = Vec::new();
        let mut prefixes = Vec::new();
        let mut antargana = None;
        let mut artha = None;
        let mut as_written = false;
        for (name, values) in options {
            match name {
                "vyatyAsa" => match values.as_slice() {
                    [] | ["true"] => as_written = true,
                    ["false"] => as_written = false,
                    _ => return Err("`vyatyAsa` takes no value, or `true` or `false`".to_string()),
                },
                "sanAdi" | "sanadi" => {
                    for v in values {
                        sanadi.push(parse_enum!(Sanadi, v)?);
                    }
                }
                "upasarga" => prefixes.extend(values.iter().map(|x| (x.to_string(), None))),
                "gati" => prefixes.push(parse_gati(&values)?),
                "antargana" => match values.as_slice() {
                    [v] => antargana = Some(parse_enum!(Antargana, v)?),
                    _ => return Err("`antargana` takes exactly one value".to_string()),
                },
                "arTa" | "artha" => match values.as_slice() {
                    [v] => artha = Some(parse_dhatu_artha(name, v)?),
                    _ => return Err("`arTa` takes exactly one value".to_string()),
                },
                other => {
                    return Err(format!(
                        "unknown dhatu option: `{}` (expected sanAdi, upasarga, gati, antargana, \
                         arTa or vyatyAsa)",
                        other
                    ))
                }
            }
        }

        Ok(DhatuOptions {
            sanadi,
            prefixes,
            antargana,
            artha,
            as_written,
        })
    }

    /// Evaluates `(:DAtu (UPADESHA GANA) OPTION*)`.
    pub fn eval_dhatu(&self, sexp: &Sexp) -> Result<Dhatu, String> {
        let items = sexp.as_list()?;
        expect_head(items, ":DAtu")?;

        let base = items
            .get(1)
            .ok_or_else(|| "`:DAtu` is missing `(UPADESHA GANA)`".to_string())?
            .as_list()?;
        if base.len() != 2 {
            return Err("expected `(UPADESHA GANA)` after `:DAtu`".to_string());
        }
        let gana = parse_enum!(Gana, base[1].as_atom()?)?;
        let options = self.parse_options(&items[2..])?;
        // With `(vyatyAsa)`, the upadesha is not corrected from the dhatupatha: a what-if.
        let upadesha = if options.as_written {
            base[0].as_atom()?.to_string()
        } else {
            self.resolve_upadesha(base[0].as_atom()?, gana)?
        };
        let upadesha = slp1(&upadesha)?;

        let dhatu = match options.antargana {
            Some(a) => Dhatu::mula_with_antargana(upadesha, gana, a),
            None => Dhatu::mula(upadesha, gana),
        };
        let dhatu = with_lisp_prefixes(dhatu.with_sanadi(&options.sanadi), &options.prefixes);
        Ok(match options.artha {
            Some(a) => dhatu.with_artha(a),
            None => dhatu,
        })
    }

    /// Evaluates `(:nAmaDAtu PRATIPADIKA [NAMA_SANADI] OPTION*)`.
    ///
    /// Returns one `Dhatu` per variant of the base (a `:tadDita` base can have several forms).
    pub fn eval_namadhatu(&self, sexp: &Sexp) -> Result<Vec<Dhatu>, String> {
        let items = sexp.as_list()?;
        expect_head(items, ":nAmaDAtu")?;

        let text = items
            .get(1)
            .ok_or_else(|| "`:nAmaDAtu` is missing its PRATIPADIKA".to_string())?;
        // An optional NAMA_SANADI follows. It is an atom, so it cannot be confused with an option.
        let (nama_sanadi, options_start) = match items.get(2) {
            Some(Sexp::Atom(sanadi)) => {
                let sanadi = parse_enum!(Sanadi, sanadi)?;
                // `Ric` is allowed too: a pratipadika can take it directly (e.g. `bahu` + `Ric`).
                if !(sanadi.is_namadhatu() || sanadi == Sanadi::Ric) {
                    return Err(format!(
                        "`{}` cannot be a nama-sanadi (expected kAmyac, kyaN, kyac or Ric). \
                         To add it after the nama-dhatu, use `(sanAdi {})` instead.",
                        sanadi, sanadi
                    ));
                }
                (Some(sanadi), 3)
            }
            _ => (None, 2),
        };
        // A bare atom is a basic pratipadika. A list is a pratipadika expression (for chaining).
        let pratipadikas = match text {
            Sexp::Atom(text) => vec![parse_basic_pratipadika(text)?],
            list => {
                let head = list.as_list()?.first().and_then(|x| x.as_atom().ok());
                if head.is_some_and(|h| !h.starts_with(':')) {
                    return Err(
                        "expected `(:nAmaDAtu PRATIPADIKA [NAMA_SANADI] OPTION*)`. The pratipadika \
                         and its nama-sanadi are not wrapped in a list of their own: write \
                         `(:nAmaDAtu putra kyac)`, not `(:nAmaDAtu (putra kyac))`."
                            .to_string(),
                    );
                }
                self.eval_pratipadika(list)?
            }
        };
        // The library supports only these two kinds of nama-dhatu bases (and panics otherwise).
        if pratipadikas
            .iter()
            .any(|p| !matches!(p, Pratipadika::Basic(_) | Pratipadika::Krdanta(_)))
        {
            return Err(
                "a `:nAmaDAtu` base must be a plain pratipadika or a `:kft`; \
                 a `:tadDita` base is not supported"
                    .to_string(),
            );
        }

        let options = self.parse_options(&items[options_start..])?;
        if options.antargana.is_some() {
            return Err("`antargana` is not supported on `:nAmaDAtu`".to_string());
        }
        if options.artha.is_some() {
            return Err("`arTa` is not supported on `:nAmaDAtu`".to_string());
        }
        if options.prefixes.iter().any(|(_, gati)| gati.is_some()) {
            return Err("`gati` is not supported on `:nAmaDAtu`".to_string());
        }
        Ok(pratipadikas
            .into_iter()
            .map(|pratipadika| {
                let dhatu = Dhatu::nama(pratipadika, nama_sanadi).with_sanadi(&options.sanadi);
                with_lisp_prefixes(dhatu, &options.prefixes)
            })
            .collect())
    }

    /// Evaluates either kind of dhatu expression.
    pub fn eval_any_dhatu(&self, sexp: &Sexp) -> Result<Vec<Dhatu>, String> {
        let head = sexp
            .as_list()?
            .first()
            .ok_or_else(|| "empty dhatu expression".to_string())?
            .as_atom()?;
        match canonical_head(head) {
            ":DAtu" => Ok(vec![self.eval_dhatu(sexp)?]),
            ":nAmaDAtu" => self.eval_namadhatu(sexp),
            other => Err(format!(
                "unknown dhatu type: `{}` (expected `:DAtu` or `:nAmaDAtu`)",
                other
            )),
        }
    }

    /// Returns one copy of `taddhitanta` per distinct form it derives, each pinned to that form.
    ///
    /// A nested taddhitanta must be pinned (with `require`) so that the library uses its finished
    /// form as the base of the outer derivation. We do this for the user, once per derived form, so
    /// that the outer derivation sees every possible base and nothing is filtered out.
    fn pin_each_form(&self, taddhitanta: Taddhitanta) -> Vec<Taddhitanta> {
        let v = self.v;
        let mut forms: Vec<String> = Vec::new();
        for p in v.derive_taddhitantas(&taddhitanta) {
            let text = p.text();
            if !forms.contains(&text) {
                forms.push(text);
            }
        }
        forms
            .into_iter()
            .map(|form| taddhitanta.clone().with_require(form))
            .collect()
    }

    /// Derives `sexp` (a `tiN`, `kft`, `tadDita`, `sup`, `samAsa` or `strI` expression) and returns
    /// the distinct resulting texts, in derivation order.
    fn derived_texts(&self, sexp: &Sexp) -> Result<Vec<String>, String> {
        let head = sexp
            .as_list()?
            .first()
            .ok_or_else(|| "empty expression".to_string())?
            .as_atom()?;
        let v = self.v;
        let prakriyas: Vec<Prakriya> = match canonical_head(head) {
            "tiN" | "tin" => self
                .eval_tinanta(sexp, None)?
                .iter()
                .flat_map(|a| v.derive_tinantas(a))
                .collect(),
            "kft" => self
                .eval_krdanta(sexp)?
                .iter()
                .flat_map(|a| v.derive_krdantas(a))
                .collect(),
            "tadDita" if has_any_taddhita(sexp) => return Err(nested_any_taddhita_error()),
            "tadDita" => self
                .eval_taddhitanta(sexp)?
                .iter()
                .flat_map(|a| v.derive_taddhitantas(a))
                .collect(),
            "sup" => self
                .eval_sup(sexp, false)?
                .iter()
                .flat_map(|a| v.derive_subantas(a))
                .collect(),
            "samAsa" => self
                .eval_samasa(sexp)?
                .iter()
                .flat_map(|a| v.derive_samasas(a))
                .collect(),
            "strI" => self
                .eval_stri(sexp)?
                .iter()
                .flat_map(|a| v.derive_stryantas(a))
                .collect(),
            other => {
                return Err(format!(
                    "`(:prAtipadika EXPRESSION)` needs a `tiN`, `kft`, `tadDita`, `sup`, `samAsa` \
                     or `strI` expression, not `{}`",
                    other
                ))
            }
        };

        let mut texts: Vec<String> = Vec::new();
        for p in &prakriyas {
            let text = p.text();
            if !texts.contains(&text) {
                texts.push(text.clone());
                self.bases.borrow_mut().push((text, p.clone()));
            }
        }
        if texts.is_empty() {
            return Err("the expression derived no forms to use as a pratipadika".to_string());
        }
        Ok(texts)
    }

    /// Evaluates a pratipadika expression.
    ///
    /// ```text
    /// PRATIPADIKA := (:prAtipadika TEXT)
    ///              | (:prAtipadika EXPRESSION)    ; the derived text(s) of the expression
    ///              | (:avyaya TEXT)
    ///              | (:kft DHATU KRT OPTION*)
    ///              | (:tadDita PRATIPADIKA TADDHITA OPTION*)
    ///              | (:strI PRATIPADIKA)
    /// ```
    ///
    /// Returns one pratipadika per possible form of the base. A `:tadDita` can derive several
    /// forms (e.g. `kanizWa` and `yavizWa`), and the outer derivation is applied to each of them.
    ///
    /// A nested `:tadDita` is left open here, so the outer derivation derives it itself. Only the
    /// base of another taddhita is pinned (see `eval_pratipadika_of_taddhita`).
    pub fn eval_pratipadika(&self, sexp: &Sexp) -> Result<Vec<Pratipadika>, String> {
        self.eval_pratipadika_pinning(sexp, false)
    }

    /// Evaluates the base of a taddhita. A nested taddhitanta is pinned to each form that it derives
    /// (see `pin_each_form`), which a taddhita needs for its base (`upagu` + `aR` + `tva`).
    ///
    /// Any other outer derivation (a sup, a samasa, a strI-pratyaya) derives a nested taddhitanta
    /// itself. Pinning there would make one derivation per form that differs only by an optional
    /// rule of the tripadi, and `use_pinned_base` cannot find such a form (`idaMtva`, `idantva`).
    fn eval_pratipadika_of_taddhita(&self, sexp: &Sexp) -> Result<Vec<Pratipadika>, String> {
        self.eval_pratipadika_pinning(sexp, true)
    }

    fn eval_pratipadika_pinning(
        &self,
        sexp: &Sexp,
        pin_taddhitanta: bool,
    ) -> Result<Vec<Pratipadika>, String> {
        let items = sexp.as_list()?;
        let head = items
            .first()
            .ok_or_else(|| "empty pratipadika expression".to_string())?
            .as_atom()?;
        match canonical_head(head) {
            ":prAtipadika" => match items {
                [_, Sexp::Atom(text)] => Ok(vec![parse_basic_pratipadika(text)?]),
                // A samasa is kept as a samasa base. Re-parsing its text as a literal stem would
                // run vowel sandhi again inside the finished word (`rajaupahita` -> `rajopahita`).
                [_, expr @ Sexp::List(inner)]
                    if inner
                        .first()
                        .and_then(|h| h.as_atom().ok())
                        .is_some_and(|h| canonical_head(h) == "samAsa") =>
                {
                    Ok(self
                        .eval_samasa(expr)?
                        .into_iter()
                        .map(|s| Pratipadika::Samasa(Box::new(s)))
                        .collect())
                }
                // An expression: derive it and use each distinct result as the text.
                [_, expr @ Sexp::List(_)] => self
                    .derived_texts(expr)?
                    .iter()
                    .map(|text| parse_basic_pratipadika(text))
                    .collect(),
                _ => {
                    Err("expected `(:prAtipadika TEXT)` or `(:prAtipadika EXPRESSION)`".to_string())
                }
            },
            ":avyaya" => match items {
                [_, text] => Ok(vec![Pratipadika::avyaya(slp1(text.as_atom()?)?)]),
                _ => Err("expected `(:avyaya TEXT)`".to_string()),
            },
            ":nyAp" => match items {
                // A stem that already ends in a nyAp-pratyaya (such as `ramA` or `nadI`).
                [_, text] => Ok(vec![Pratipadika::nyap(slp1(text.as_atom()?)?)]),
                _ => Err("expected `(:nyAp TEXT)`".to_string()),
            },
            ":kft" => Ok(self
                .eval_krdanta(sexp)?
                .into_iter()
                .map(|k| Pratipadika::Krdanta(Box::new(k)))
                .collect()),
            ":tadDita" => Ok(self
                .eval_taddhitanta(sexp)?
                .into_iter()
                .flat_map(|t| {
                    if pin_taddhitanta {
                        self.pin_each_form(t)
                    } else {
                        vec![t]
                    }
                })
                .map(|t| Pratipadika::Taddhitanta(Box::new(t)))
                .collect()),
            ":samAsa" => Ok(self
                .eval_samasa(sexp)?
                .into_iter()
                .map(|s| Pratipadika::Samasa(Box::new(s)))
                .collect()),
            ":strI" => match items {
                [_, base, options @ ..] => Ok(self
                    .stryantas(base, options)?
                    .into_iter()
                    .map(Pratipadika::from)
                    .collect()),
                _ => Err("expected `(:strI PRATIPADIKA STRI_OPTION*)`".to_string()),
            },
            other => Err(format!(
                "unknown pratipadika type: `{}` (expected `:prAtipadika`, `:avyaya`, `:nyAp`, \
                 `:kft`, `:tadDita`, `:samAsa` or `:strI`)",
                other
            )),
        }
    }

    /// Evaluates `(kft DHATU KRT OPTION*)` or `(:kft DHATU KRT OPTION*)`.
    ///
    /// Returns one `Krdanta` per variant of the dhatu.
    pub fn eval_krdanta(&self, sexp: &Sexp) -> Result<Vec<Krdanta>, String> {
        let items = sexp.as_list()?;
        match items.first().map(|x| x.as_atom().map(canonical_head)) {
            Some(Ok("kft")) | Some(Ok(":kft")) => {}
            _ => return Err("expected `(kft DHATU KRT OPTION*)`".to_string()),
        }
        if items.len() < 3 {
            return Err("expected `(kft DHATU KRT OPTION*)`".to_string());
        }

        let dhatus = self.eval_any_dhatu(&items[1])?;
        let krt = parse_krt(items[2].as_atom()?)?;

        let mut artha = None;
        let mut lakara = None;
        let mut prayoga = None;
        let mut upapada = None;
        for (name, values) in collect_raw_options(&items[3..])? {
            let v = single_expr(name, &values)?;
            match name {
                "arTa" | "artha" => artha = Some(parse_krt_artha(name, v.as_atom()?)?),
                "lakAra" | "lakara" => lakara = Some(parse_lakara(v.as_atom()?)?),
                "prayoga" => prayoga = Some(parse_prayoga(v.as_atom()?)?),
                "upapada" => upapada = Some(self.eval_upapada(v)?),
                other => return Err(format!("unknown krt option: `{}`", other)),
            }
        }

        let mut ret = Vec::new();
        for dhatu in dhatus {
            let mut builder = Krdanta::builder().dhatu(dhatu).krt(krt);
            if let Some(artha) = artha {
                builder = builder.artha(artha);
            }
            if let Some(lakara) = lakara {
                builder = builder.lakara(lakara);
            }
            if let Some(prayoga) = prayoga {
                builder = builder.prayoga(prayoga);
            }
            if let Some(upapada) = &upapada {
                builder = builder.upapada(upapada.clone());
            }
            ret.push(builder.build().map_err(|e| format!("{:?}", e))?);
        }
        Ok(ret)
    }

    /// Evaluates `(tadDita PRATIPADIKA TADDHITA OPTION*)` or `(:tadDita ...)`.
    ///
    /// Returns one `Taddhitanta` per variant of the base.
    pub fn eval_taddhitanta(&self, sexp: &Sexp) -> Result<Vec<Taddhitanta>, String> {
        let items = sexp.as_list()?;
        match items.first().map(|x| x.as_atom().map(canonical_head)) {
            Some(Ok("tadDita")) | Some(Ok(":tadDita")) => {}
            _ => return Err("expected `(tadDita PRATIPADIKA TADDHITA OPTION*)`".to_string()),
        }
        if items.len() < 3 {
            return Err("expected `(tadDita PRATIPADIKA TADDHITA OPTION*)`".to_string());
        }

        let any = has_any_taddhita(sexp);
        if any && canonical_head(items[0].as_atom()?) != "tadDita" {
            return Err(nested_any_taddhita_error());
        }
        let pratipadikas = self.eval_pratipadika_of_taddhita(&items[1])?;
        let taddhitas: Vec<Taddhita> = if any {
            Taddhita::iter().collect()
        } else {
            vec![parse_enum!(Taddhita, items[2].as_atom()?)?]
        };

        let mut artha = None;
        for (name, values) in collect_options(&items[3..])? {
            let v = single_value(name, &values)?;
            match name {
                "arTa" | "artha" => artha = Some(parse_taddhita_artha(name, v)?),
                other => return Err(format!("unknown taddhita option: `{}`", other)),
            }
        }

        if any && artha.is_none() {
            return Err("`*` needs an `(arTa ...)`".to_string());
        }

        let mut ret = Vec::new();
        for pratipadika in pratipadikas {
            for &taddhita in &taddhitas {
                let mut builder = Taddhitanta::builder();
                builder.pratipadika(pratipadika.clone()).taddhita(taddhita);
                if let Some(artha) = artha {
                    builder.artha(artha);
                }
                ret.push(builder.build().map_err(|e| format!("{:?}", e))?);
            }
        }
        Ok(ret)
    }

    /// Evaluates `(sup PRATIPADIKA LINGA [VIBHAKTI] [VACANA] [BAzitapuMska])` or, if `nested`, the
    /// component `(:sup PRATIPADIKA LINGA VIBHAKTI VACANA [BAzitapuMska])`.
    ///
    /// If the pratipadika is an avyaya, no other atoms are allowed and the result is an avyaya
    /// subanta. Otherwise an omitted vibhakti or vacana expands to all of its values, and the result
    /// is in paradigm order (vibhakti-major).
    pub fn eval_sup(&self, sexp: &Sexp, nested: bool) -> Result<Vec<Subanta>, String> {
        let items = sexp.as_list()?;
        let head = if nested { ":sup" } else { "sup" };
        if items.len() < 2 || items[0].as_atom()? != head {
            return Err(format!(
                "expected `({} PRATIPADIKA LINGA [VIBHAKTI] [VACANA])`",
                head
            ));
        }

        let pratipadikas = self.eval_pratipadika(&items[1])?;
        let atoms: Result<Vec<&str>, String> = items[2..].iter().map(|x| x.as_atom()).collect();
        // The flag `BAzitapuMska` (7.1.74) may come after the linga.
        let (flags, atoms): (Vec<&str>, Vec<&str>) =
            atoms?.into_iter().partition(|x| *x == BHASHITA_PUMSKA);
        if flags.len() > 1 {
            return Err(format!("`{}` is given more than once", BHASHITA_PUMSKA));
        }
        let bhashita_pumska = !flags.is_empty();

        let mut ret = Vec::new();
        for pratipadika in pratipadikas {
            if pratipadika.is_avyaya() {
                if bhashita_pumska {
                    return Err("an avyaya cannot be BAzitapuMska".to_string());
                }
                if !atoms.is_empty() {
                    return Err("an avyaya takes no linga, vibhakti or vacana".to_string());
                }
                ret.push(Subanta::avyaya(pratipadika));
                continue;
            }

            let (linga, rest) = atoms
                .split_first()
                .ok_or_else(|| "a subanta needs a linga (puM, strI or napuMsaka)".to_string())?;
            let linga = parse_enum!(Linga, linga)?;
            let (vibhakti, vacana) = eval_vibhakti_vacana(rest)?;
            if nested && (vibhakti.is_none() || vacana.is_none()) {
                return Err("a `:sup` component needs a linga, vibhakti and vacana".to_string());
            }

            let vibhaktis: Vec<_> =
                vibhakti.map_or_else(|| Vibhakti::iter().collect(), |v| vec![v]);
            let vacanas: Vec<_> = vacana.map_or_else(|| Vacana::iter().collect(), |v| vec![v]);
            for &vibhakti in &vibhaktis {
                for &vacana in &vacanas {
                    ret.push(
                        Subanta::new(pratipadika.clone(), linga, vibhakti, vacana)
                            .with_bhashita_pumska(bhashita_pumska),
                    );
                }
            }
        }
        Ok(ret)
    }

    /// Evaluates the value of `(upapada ...)`: either plain text, a `(:sup ...)` component, or a bare
    /// `(:avyaya TEXT)` (shorthand for `(:sup (:avyaya TEXT))`).
    ///
    /// Plain text is a basic pratipadika used as a masculine, prathama, singular subanta.
    pub fn eval_upapada(&self, sexp: &Sexp) -> Result<Subanta, String> {
        match sexp {
            Sexp::Atom(text) => Ok(Subanta::new(
                parse_basic_pratipadika(text)?,
                Linga::Pum,
                Vibhakti::Prathama,
                Vacana::Eka,
            )),
            Sexp::List(_) => {
                let mut subantas = self.eval_sup(&expand_avyaya_component(sexp), true)?;
                if subantas.len() != 1 {
                    return Err(format!(
                        "`upapada` needs exactly one subanta, but its base has {} forms",
                        subantas.len()
                    ));
                }
                Ok(subantas.remove(0))
            }
        }
    }

    /// Evaluates `(samAsa TYPE (:sup ...) (:sup ...)+ [(strI true)])`.
    ///
    /// Returns one `Samasa` per combination of the forms of its padas.
    pub fn eval_samasa(&self, sexp: &Sexp) -> Result<Vec<Samasa>, String> {
        let items = sexp.as_list()?;
        if items.len() < 4 || !matches!(items[0].as_atom()?, "samAsa" | ":samAsa") {
            return Err("expected `(samAsa TYPE (:sup ...) (:sup ...) ...)`".to_string());
        }
        let samasa_type = parse_samasa_type(items[1].as_atom()?)?;

        // The padas are the `(:sup ...)` and `(:avyaya ...)` items, in the order they are written.
        // Every other item is an option, which may come before, between or after the padas.
        let (padas, option_items): (Vec<&Sexp>, Vec<&Sexp>) =
            items[2..].iter().partition(|x| is_sup_component(x));
        let option_items: Vec<Sexp> = option_items.into_iter().cloned().collect();
        if padas.len() < 2 {
            return Err(
                "a samasa needs at least two `(:sup ...)` or `(:avyaya ...)` padas".to_string(),
            );
        }

        // The cross product of the forms of each pada, in order.
        let mut combinations: Vec<Vec<Subanta>> = vec![Vec::new()];
        for pada in &padas {
            let forms = self.eval_sup(&expand_avyaya_component(pada), true)?;
            combinations = combinations
                .into_iter()
                .flat_map(|prefix| {
                    forms.iter().map(move |form| {
                        let mut next = prefix.clone();
                        next.push(form.clone());
                        next
                    })
                })
                .collect();
        }

        let mut stri = false;
        let mut anushatikadi = false;
        let mut artha = None;
        let mut vigraha_pada = None;
        for (name, values) in collect_options(&option_items)? {
            match (name, values.as_slice()) {
                ("arTa" | "artha", [v]) => artha = Some(parse_samasa_artha(name, v)?),
                ("arTa" | "artha", _) => return Err("`arTa` takes exactly one value".to_string()),
                ("vigraha-pada" | "vigraha_pada", [v]) => vigraha_pada = Some(*v),
                ("vigraha-pada" | "vigraha_pada", _) => {
                    return Err("`vigraha-pada` takes exactly one value".to_string())
                }
                ("strI", ["true"]) => stri = true,
                ("strI", ["false"]) => stri = false,
                ("strI", _) => {
                    return Err("`strI` must be `(strI true)` or `(strI false)`".to_string())
                }
                ("anuSatikAdi", ["true"]) => anushatikadi = true,
                ("anuSatikAdi", ["false"]) => anushatikadi = false,
                ("anuSatikAdi", _) => {
                    return Err(
                        "`anuSatikAdi` must be `(anuSatikAdi true)` or `(anuSatikAdi false)`"
                            .to_string(),
                    )
                }
                (other, _) => return Err(format!("unknown samasa option: `{}`", other)),
            }
        }

        // The `yad` pada of the vigraha. It depends on `stri`, so it is resolved last.
        let vigraha_pada = match vigraha_pada {
            Some(text) => Some(self.resolve_vigraha_pada(text, stri)?),
            None => None,
        };

        combinations
            .into_iter()
            .map(|padas| {
                Samasa::builder()
                    .padas(padas)
                    .samasa_type(samasa_type)
                    .build()
                    .map(|s| s.with_stri(stri))
                    .map(|s| s.with_anushatikadi(anushatikadi))
                    .map(|s| match artha {
                        Some(a) => s.with_artha(a),
                        None => s,
                    })
                    .map(|s| match &vigraha_pada {
                        Some(p) => s.with_vigraha_pada(p.clone()),
                        None => s,
                    })
                    .map_err(|e| format!("{:?}", e))
            })
            .collect()
    }

    /// Resolves the value of `(vigraha-pada ...)` to a `Subanta` of `yad`.
    ///
    /// `text` is a vibhakti (`saptamI`, or `7`), which gives the singular of that vibhakti, or a
    /// form of `yad` in SLP1 (`yasmin`, `yAn`, `yat`). A form that has several readings is read as
    /// the first of these: a linga (strI, puM, napuMsaka if `stri` is set, otherwise puM,
    /// napuMsaka, strI), then a vibhakti other than praTamA (a bahuvrihi is described by the
    /// other cases; `yau` is read as dvitIyA), then the earliest vibhakti and vacana.
    fn resolve_vigraha_pada(&self, text: &str, stri: bool) -> Result<Subanta, String> {
        let yad = Pratipadika::basic(slp1("yad")?);
        let lingas: &[Linga] = if stri {
            &[Linga::Stri, Linga::Pum, Linga::Napumsaka]
        } else {
            &[Linga::Pum, Linga::Napumsaka, Linga::Stri]
        };

        if let Ok(vibhakti) = parse_vibhakti(text) {
            return Ok(Subanta::new(yad, lingas[0], vibhakti, Vacana::Eka));
        }

        for linga in lingas {
            let mut matches = Vec::new();
            for vibhakti in Vibhakti::iter() {
                for vacana in Vacana::iter() {
                    let pada = Subanta::new(yad.clone(), *linga, vibhakti, vacana);
                    if self
                        .v
                        .derive_subantas(&pada)
                        .iter()
                        .any(|p| p.text() == text)
                    {
                        matches.push(pada);
                    }
                }
            }
            let preferred = matches
                .iter()
                .find(|p| p.vibhakti() != Vibhakti::Prathama)
                .or_else(|| matches.first());
            if let Some(pada) = preferred {
                return Ok(pada.clone());
            }
        }
        Err(format!(
            "`vigraha-pada` must be a vibhakti (such as `saptamI`) or a form of `yad` (such as \
             `yasmin`), not `{}`",
            text
        ))
    }

    /// Returns the vigraha-vakya of the samasa in `sexp`, one step for the samasa and one for each
    /// samasa that is one of its padas.
    ///
    /// `sexp` is a `samAsa` expression, a `sup` expression whose pratipadika is a samasa (or a
    /// taddhitanta or strI that has one), or a `tadDita` or `strI` expression whose base is a
    /// samasa. The steps are for the samasa, not for the taddhita or the strI-pratyaya. Any other
    /// expression, or a samasa whose type has no vigraha yet, has no steps. Equal steps (from
    /// the different forms of the padas) are given once.
    pub fn derive_vigraha_steps(&self, sexp: &Sexp) -> Result<Vec<VigrahaStep>, String> {
        let head = sexp
            .as_list()?
            .first()
            .ok_or_else(|| "empty expression".to_string())?
            .as_atom()?;
        // The krdantas that compound with their upapada, whose own vigraha comes first.
        let mut krdantas: Vec<Krdanta> = Vec::new();
        // Each samasa, with the linga and vacana that it was given with (a bare `(samAsa ...)` has
        // none).
        let samasas: Vec<(Samasa, Option<(Linga, Vacana)>)> = match canonical_head(head) {
            "samAsa" => self
                .eval_samasa(sexp)?
                .into_iter()
                .map(|s| (s, None))
                .collect(),
            // A `(:sup ...)` pada of a vakya is the nested form.
            "sup" | ":sup" => self
                .eval_sup(sexp, canonical_head(head) == ":sup")?
                .iter()
                .inspect(|s| {
                    if let Pratipadika::Krdanta(k) = s.pratipadika() {
                        krdantas.push((**k).clone());
                    }
                })
                .filter_map(|s| match s.pratipadika() {
                    Pratipadika::Samasa(samasa) => {
                        Some(((**samasa).clone(), Some((s.linga(), s.vacana()))))
                    }
                    // A samasa under a taddhita or strI-pratyaya is not in the linga of the sup.
                    other => samasa_under_with_agreement(other),
                })
                .collect(),
            "tadDita" => {
                let mut found: Vec<(Samasa, Option<(Linga, Vacana)>)> = self
                    .eval_taddhitanta(sexp)?
                    .iter()
                    .filter_map(|t| samasa_under(t.pratipadika()).map(|s| (s, None)))
                    .collect();
                // `*` has the same base for each pratyaya.
                found.dedup();
                found
            }
            "strI" => self
                .eval_stri(sexp)?
                .iter()
                .filter_map(|s| samasa_under(s.pratipadika()).map(|s| (s, None)))
                .collect(),
            // The samasa in the upapada, which is a subanta and so has its own linga.
            "kft" | ":kft" => {
                let found = self.eval_krdanta(sexp)?;
                krdantas.extend(found.iter().cloned());
                found
                    .iter()
                    .filter_map(|k| k.upapada())
                    .filter_map(|u| match u.pratipadika() {
                        Pratipadika::Samasa(samasa) => {
                            Some(((**samasa).clone(), Some((u.linga(), u.vacana()))))
                        }
                        other => samasa_under_with_agreement(other),
                    })
                    .collect()
            }
            "vAkya" => {
                // The steps of each pada that is a samasa (or has one).
                let mut steps: Vec<VigrahaStep> = Vec::new();
                for pada in &sexp.as_list()?[1..] {
                    let is_sup = pada
                        .as_list()
                        .ok()
                        .and_then(|l| l.first())
                        .and_then(|h| h.as_atom().ok())
                        .is_some_and(|h| canonical_head(h) == ":sup");
                    if !is_sup {
                        continue;
                    }
                    for step in self.derive_vigraha_steps(pada)? {
                        if !steps.contains(&step) {
                            steps.push(step);
                        }
                    }
                }
                return Ok(steps);
            }
            _ => Vec::new(),
        };

        let mut steps: Vec<VigrahaStep> = Vec::new();
        for krdanta in &krdantas {
            if let Some(step) = self.v.derive_krdanta_vigraha_step(krdanta) {
                if !steps.contains(&step) {
                    steps.push(step);
                }
            }
        }
        for (samasa, agreement) in &samasas {
            let found = match agreement {
                Some((linga, vacana)) => self
                    .v
                    .derive_vigraha_steps_with_agreement(samasa, *linga, *vacana),
                None => self.v.derive_vigraha_steps(samasa),
            };
            for step in found.unwrap_or_default() {
                if !steps.contains(&step) {
                    steps.push(step);
                }
            }
        }
        Ok(steps)
    }

    /// Evaluates `(vAkya PADA PADA+)`, where each PADA is a `(:sup ...)` or a `(:tiN ...)`.
    ///
    /// Returns the cross product of the forms of each pada, in order. A `:sup` needs a linga,
    /// vibhakti and vacana (an avyaya needs none), and a `:tiN` has the same form as `tiN`.
    pub fn eval_vakya(&self, sexp: &Sexp) -> Result<Vec<Vec<Pada>>, String> {
        const USAGE: &str = "expected `(vAkya PADA PADA+)`, where PADA is `(:sup ...)` or \
                             `(:tiN ...)`";
        let items = sexp.as_list()?;
        if items.len() < 3 || items[0].as_atom()? != "vAkya" {
            return Err(USAGE.to_string());
        }

        // The cross product of the forms of each pada, in order.
        let mut combinations: Vec<Vec<Pada>> = vec![Vec::new()];
        for item in &items[1..] {
            let head = item
                .as_list()
                .ok()
                .and_then(|x| x.first())
                .and_then(|x| x.as_atom().ok())
                .ok_or_else(|| USAGE.to_string())?;
            let forms: Vec<Pada> = match head {
                ":sup" | ":avyaya" => self
                    .eval_sup(&expand_avyaya_component(item), true)?
                    .into_iter()
                    .map(Pada::from)
                    .collect(),
                ":tiN" => {
                    let tinantas = self.eval_tinanta(item, None).map_err(|e| {
                        if e.starts_with("expected `(tiN") {
                            "expected `(:tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]))`"
                                .to_string()
                        } else {
                            e
                        }
                    })?;
                    tinantas.into_iter().map(Pada::from).collect()
                }
                _ => return Err(USAGE.to_string()),
            };
            combinations = combinations
                .into_iter()
                .flat_map(|prefix| {
                    forms.iter().map(move |form| {
                        let mut next = prefix.clone();
                        next.push(form.clone());
                        next
                    })
                })
                .collect();
        }
        Ok(combinations)
    }

    /// Evaluates `(strI PRATIPADIKA STRI_OPTION*)`.
    pub fn eval_stri(&self, sexp: &Sexp) -> Result<Vec<Stryanta>, String> {
        let items = sexp.as_list()?;
        match items {
            [head, pratipadika, options @ ..] if head.as_atom()? == "strI" => {
                self.stryantas(pratipadika, options)
            }
            _ => Err("expected `(strI PRATIPADIKA STRI_OPTION*)`".to_string()),
        }
    }

    /// Builds one `Stryanta` per variant of `base`, with the given options (`(arTa STRI_ARTHA)`).
    fn stryantas(&self, base: &Sexp, options: &[Sexp]) -> Result<Vec<Stryanta>, String> {
        let mut artha = None;
        for (name, values) in collect_options(options)? {
            let v = single_value(name, &values)?;
            match name {
                "arTa" | "artha" => artha = Some(parse_stri_artha(name, v)?),
                other => return Err(format!("unknown strI option: `{}`", other)),
            }
        }
        Ok(self
            .eval_pratipadika(base)?
            .into_iter()
            .map(|p| {
                let s = Stryanta::new(p);
                match artha {
                    Some(a) => s.with_artha(a),
                    None => s,
                }
            })
            .collect())
    }

    /// Evaluates `(tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]))`.
    ///
    /// Returns one `Tinanta` per (purusha, vacana) combination, purusha-major.
    pub fn eval_tinanta(
        &self,
        sexp: &Sexp,
        pada: Option<DhatuPada>,
    ) -> Result<Vec<Tinanta>, String> {
        let items = sexp.as_list()?;
        if items.len() < 3 {
            return Err(
                "expected `(tiN DHATU (LAKARA PRAYOGA [PURUSHA] [VACANA]) OPTION*)`".to_string(),
            );
        }

        let dhatus = self.eval_any_dhatu(&items[1])?;
        let (lakara, prayoga, purushas, vacanas) = eval_params(&items[2])?;

        // 6.4.74 na mANyoge: the `aT` and `AT` agamas are skipped (mA BUt).
        let mut skip_at_agama = None;
        for (name, values) in collect_options(&items[3..])? {
            match (name, values.as_slice()) {
                ("mANyoge", ["true"]) if skip_at_agama.is_none() => skip_at_agama = Some(true),
                ("mANyoge", ["false"]) if skip_at_agama.is_none() => skip_at_agama = Some(false),
                ("mANyoge", [_]) | ("mANyoge", []) if skip_at_agama.is_none() => {
                    return Err(
                        "`mANyoge` must be `(mANyoge true)` or `(mANyoge false)`".to_string()
                    )
                }
                ("mANyoge", _) => return Err("`mANyoge` was given more than once".to_string()),
                (other, _) => return Err(format!("unknown tiN option: `{}`", other)),
            }
        }

        let mut all_args = Vec::new();
        for dhatu in &dhatus {
            for &purusha in &purushas {
                for &vacana in &vacanas {
                    let mut builder = Tinanta::builder()
                        .dhatu(dhatu.clone())
                        .lakara(lakara)
                        .prayoga(prayoga)
                        .purusha(purusha)
                        .vacana(vacana);
                    if let Some(pada) = pada {
                        builder = builder.pada(pada);
                    }
                    if let Some(skip) = skip_at_agama {
                        builder = builder.skip_at_agama(skip);
                    }
                    let args = builder.build().map_err(|e| format!("{:?}", e))?;
                    all_args.push(args);
                }
            }
        }
        Ok(all_args)
    }

    /// Returns the distinct texts of the terms in `p`'s history (not counting debug lines), in the
    /// order that they first appear. A stem that was derived separately enters the history as a
    /// term with its finished text, so the stems are among these.
    fn term_texts(p: &Prakriya) -> Vec<String> {
        let mut ret: Vec<String> = Vec::new();
        for text in p
            .history()
            .iter()
            .filter(|s| !s.rule().code().trim().is_empty())
            .flat_map(|s| s.result().iter())
            .map(|t| t.text())
            .filter(|t| !t.is_empty())
        {
            if !ret.iter().any(|x| x == text) {
                ret.push(text.to_string());
            }
        }
        ret
    }

    /// Returns the text of `p` with a space between the padas of a vakya.
    ///
    /// - If a vowel sandhi changed the sounds on both sides of the boundary between two padas
    ///   (as in `latA` + `AgamyamAnam` -> `latAgamyamAnam`), they are written without a
    ///   separator. If the result still has a vowel on both sides (a hiatus, as when 8.3.19 drops
    ///   the `y` of `ay`), they are kept apart by a space.
    /// - If the initial `a` of a pada was dropped after `o` (6.1.113), an avagraha is written in
    ///   place of the space: `rAmo'nugacCati`.
    fn spaced_text(p: &Prakriya) -> String {
        use crate::sounds::AC;

        let mut ret = String::new();
        let mut pending_space = false;
        let mut pending_avagraha = false;
        let mut pending_join = false;
        for (i, t) in p.terms().iter().enumerate() {
            if pending_space && p.avagraha_at().contains(&i) {
                pending_avagraha = true;
            }
            if pending_space && p.joined_at().contains(&i) {
                pending_join = true;
            }
            if !t.is_empty() {
                if pending_space && !ret.is_empty() {
                    let is_hiatus = || {
                        let last = ret.chars().last();
                        let first = t.text.chars().next();
                        matches!((last, first), (Some(x), Some(y)) if AC.contains(x) && AC.contains(y))
                    };
                    if pending_avagraha {
                        ret.push('\'');
                    } else if !pending_join || is_hiatus() {
                        ret.push(' ');
                    }
                }
                pending_space = false;
                pending_avagraha = false;
                pending_join = false;
                ret.push_str(&t.text);
            }
            if p.pada_ends().contains(&i) {
                pending_space = true;
            }
        }
        ret
    }

    /// Converts `p` to a `Derivation`.
    ///
    /// If `p` is built on stems that were derived from expressions, those derivations are attached
    /// as `bases`. `seen` holds the indexes of the bases already used, so that a base is never its own
    /// base even when its text equals the text of the derivation built on it (as for `:strI`).
    /// Returns the dhatus of `p`, in order, with their arthas.
    fn dhatu_infos(&self, p: &Prakriya) -> Vec<DhatuInfo> {
        let mut ret: Vec<DhatuInfo> = Vec::new();
        for (upadesha, gana) in p.terms().iter().filter_map(|t| t.dhatu_upadesha_and_gana()) {
            if ret.iter().any(|x| x.upadesha == upadesha) {
                continue;
            }
            let mut arthas: Vec<&str> = Vec::new();
            for (u, g, artha) in &self.arthas {
                if *u == upadesha && *g == gana && !arthas.contains(&artha.as_str()) {
                    arthas.push(artha);
                }
            }
            ret.push(DhatuInfo {
                upadesha,
                artha: arthas.join(" / "),
            });
        }
        ret
    }

    fn derivation(&self, p: &Prakriya, seen: &mut Vec<usize>) -> Derivation {
        let text = p.text();

        let bases: Vec<Derivation> = Self::term_texts(p)
            .iter()
            .filter_map(|text| {
                let found = self
                    .bases
                    .borrow()
                    .iter()
                    .enumerate()
                    .find(|(i, (t, _))| t == text && !seen.contains(i))
                    .map(|(i, (_, base))| (i, base.clone()));
                found.map(|(i, b)| {
                    seen.push(i);
                    self.derivation(&b, seen)
                })
            })
            .collect();

        let all_steps: Vec<Step> = p
            .history()
            .iter()
            .zip(history_samjnas(p.history()))
            .enumerate()
            .map(|(i, (step, samjnas))| {
                let code = step.rule().code().to_string();
                let any_changed = step.any_changed();
                let mut terms = Vec::new();
                let mut kept = Vec::new();
                let mut elided = Vec::new();
                for (t, s) in step.result().iter().zip(samjnas) {
                    if !t.text().is_empty() {
                        terms.push(t);
                        kept.push(s);
                    } else if !s.added.is_empty() || s.elided_text.is_some() {
                        elided.push(ElidedTerm {
                            position: terms.len(),
                            samjnas: s,
                        });
                    }
                }
                Step {
                    samjnas: kept,
                    elided,
                    is_debug: code.trim().is_empty(),
                    source: rule_source(&step.rule()).to_string(),
                    terms: terms.iter().map(|t| lisp_term_text(t.text())).collect(),
                    changed: terms.iter().map(|t| t.was_changed()).collect(),
                    joins: terms.iter().map(|t| t.joins().to_string()).collect(),
                    agama: terms.iter().map(|t| t.is_agama()).collect(),
                    any_changed,
                    is_choice: p
                        .rule_choices()
                        .iter()
                        .any(|c| c.decision == Decision::Accept && c.rule == step.rule()),
                    code,
                    fragment_start: i > 0 && p.fragment_ends().contains(&i),
                    finished_base: None,
                    taddhita_artha: step
                        .taddhita_artha()
                        .map(|a| taddhita_artha_label(a).to_string()),
                }
            })
            .collect();
        let mut all_steps = all_steps;
        for &end in p.base_ends() {
            let text = all_steps[..end.min(all_steps.len())]
                .iter()
                .rev()
                .find(|s| !s.is_debug && !s.terms.is_empty())
                .map(|s| s.terms.join(" + "));
            if let (Some(text), Some(step)) = (text, all_steps.get_mut(end)) {
                step.finished_base = Some(text);
            }
        }

        // A base that the library derived in isolation (a samasa) is part of this history. Show it
        // apart, as a base.
        let split = match (bases.is_empty(), p.base_ends().last()) {
            (true, Some(&n)) if n > 0 && n < all_steps.len() => Some(n),
            _ => None,
        };
        if let Some(n) = split {
            let mut base_steps = all_steps;
            let steps = base_steps.split_off(n);
            let base_text = base_steps
                .iter()
                .rev()
                .find(|s| !s.is_debug && !s.terms.is_empty())
                .map(|s| s.terms.join(" + "))
                .unwrap_or_default();
            // The base was derived from the dhatus of this prakriya, so it lists them.
            let base = Derivation {
                text: base_text,
                steps: base_steps,
                bases: Vec::new(),
                dhatus: self.dhatu_infos(p),
            };
            return Derivation {
                text,
                steps,
                bases: vec![base],
                dhatus: Vec::new(),
            };
        }
        // A dhatu that a base lists already is not listed again.
        fn listed(d: &Derivation, upadesha: &str) -> bool {
            d.dhatus.iter().any(|x| x.upadesha == upadesha)
                || d.bases.iter().any(|b| listed(b, upadesha))
        }
        let mut dhatus = self.dhatu_infos(p);
        dhatus.retain(|x| !bases.iter().any(|b| listed(b, &x.upadesha)));
        Derivation {
            text,
            steps: all_steps,
            bases,
            dhatus,
        }
    }

    fn derivations(&self, prakriyas: &[Prakriya]) -> Vec<Derivation> {
        prakriyas
            .iter()
            .map(|p| self.derivation(p, &mut Vec::new()))
            .collect()
    }

    /// Builds the output for a `sup` or `tiN` expansion.
    ///
    /// Args are grouped by base, then by section. A section with exactly one set of args
    /// (everything was specified) has full derivations. Otherwise it is a table of forms.
    ///
    /// - `base`: the base the args belong to (a pratipadika or a dhatu).
    /// - `base_label`: a title for the base, used if there is more than one base.
    /// - `section`: a heading that splits a base into separate tables (for example, parasmaipada
    ///   and Atmanepada). Sections that derive nothing are left out, and headings are kept only if
    ///   more than one section has forms.
    /// - `row` and `col`: the row and column labels of the args.
    /// - `drop_last_row_if_sarvanama`: if set, a table whose base is a sarvanama omits its last
    ///   row, since a sarvanama has no samboDanam.
    #[allow(clippy::too_many_arguments)]
    fn paradigms<A, B: PartialEq>(
        &self,
        all_args: &[A],
        base: impl Fn(&A) -> B,
        base_label: impl Fn(&B, usize) -> String,
        section: impl Fn(&A) -> Option<String>,
        row: impl Fn(&A) -> String,
        col: impl Fn(&A) -> String,
        derive: impl Fn(&A) -> Vec<Prakriya>,
        drop_last_row_if_sarvanama: bool,
    ) -> Evaluation {
        let mut result = Evaluation::default();

        let mut bases: Vec<B> = Vec::new();
        let mut groups: Vec<Vec<&A>> = Vec::new();
        for args in all_args {
            let b = base(args);
            match bases.iter().position(|x| *x == b) {
                Some(i) => groups[i].push(args),
                None => {
                    bases.push(b);
                    groups.push(vec![args]);
                }
            }
        }

        let show_titles = bases.len() > 1;
        for (n, (b, group)) in bases.iter().zip(&groups).enumerate() {
            // Split the base into sections, in the order they first appear.
            let mut headings: Vec<Option<String>> = Vec::new();
            let mut sections: Vec<Vec<&A>> = Vec::new();
            for args in group {
                let h = section(args);
                match headings.iter().position(|x| *x == h) {
                    Some(i) => sections[i].push(args),
                    None => {
                        headings.push(h);
                        sections.push(vec![args]);
                    }
                }
            }

            let mut outputs: Vec<Section> = Vec::new();
            for (heading, members) in headings.into_iter().zip(sections) {
                if members.len() == 1 {
                    let prakriyas = derive(members[0]);
                    if !prakriyas.is_empty() {
                        outputs.push(Section {
                            heading,
                            body: SectionBody::Derivations(self.derivations(&prakriyas)),
                        });
                    }
                    continue;
                }

                let mut is_sarvanama = false;
                let mut entries = Vec::new();
                for args in &members {
                    let prakriyas = derive(args);
                    is_sarvanama |= prakriyas
                        .iter()
                        .any(|p| p.history().iter().any(|s| s.rule().code() == "1.1.27"));
                    entries.push((row(args), col(args), self.derivations(&prakriyas)));
                }
                if drop_last_row_if_sarvanama && is_sarvanama {
                    // Drop the samboDanam row, which is the last row.
                    if let Some(last) = entries.last().map(|(r, _, _)| r.clone()) {
                        entries.retain(|(r, _, _)| *r != last);
                    }
                }
                let table = Table::from_derivations(entries);
                if !table.is_empty() {
                    outputs.push(Section {
                        heading,
                        body: SectionBody::Table(table),
                    });
                }
            }

            if outputs.is_empty() {
                result.warnings.push("no forms were derived.".to_string());
                continue;
            }
            if outputs.len() == 1 {
                outputs[0].heading = None;
            }
            result.blocks.push(Block {
                title: show_titles.then(|| base_label(b, n + 1)),
                sections: outputs,
            });
        }
        if result.blocks.is_empty() && result.warnings.is_empty() {
            result.warnings.push("no forms were derived.".to_string());
        }
        result
    }

    /// Wraps a flat list of prakriyas in an `Evaluation`, with the usual warnings.
    fn flat(&self, prakriyas: Vec<Prakriya>) -> Evaluation {
        let mut result = Evaluation::default();
        if prakriyas.is_empty() {
            result.warnings.push("no forms were derived.".to_string());
            return result;
        }
        if prakriyas.len() >= MANY_RESULTS {
            result.warnings.push(format!(
                "{} results were derived (at least {}). Consider narrowing the expression.",
                prakriyas.len(),
                MANY_RESULTS
            ));
        }
        result.blocks.push(Block {
            title: None,
            sections: vec![Section {
                heading: None,
                body: SectionBody::Derivations(self.derivations(&prakriyas)),
            }],
        });
        result
    }

    /// Builds the output of `*` in `tadDita`: a section for each pratyaya that derives a form,
    /// headed by the pratyaya.
    fn by_taddhita(&self, all_args: &[Taddhitanta]) -> Evaluation {
        let mut found: Vec<(Taddhita, Vec<Prakriya>)> = Vec::new();
        for args in all_args {
            let prakriyas = self.v.derive_taddhitantas(args);
            if prakriyas.is_empty() {
                continue;
            }
            match found.iter_mut().find(|(t, _)| *t == args.taddhita()) {
                Some((_, all)) => all.extend(prakriyas),
                None => found.push((args.taddhita(), prakriyas)),
            }
        }

        let mut result = Evaluation::default();
        let total: usize = found.iter().map(|(_, prakriyas)| prakriyas.len()).sum();
        if total == 0 {
            result.warnings.push("no forms were derived.".to_string());
            return result;
        }
        if total >= MANY_RESULTS {
            result.warnings.push(format!(
                "{} results were derived (at least {}). Consider narrowing the expression.",
                total, MANY_RESULTS
            ));
        }
        result.blocks.push(Block {
            title: None,
            sections: found
                .iter()
                .map(|(taddhita, prakriyas)| Section {
                    heading: Some(taddhita.as_str().to_string()),
                    body: SectionBody::Derivations(self.derivations(prakriyas)),
                })
                .collect(),
        });
        result
    }

    /// Parses `input` and evaluates it.
    pub fn evaluate_str(&self, input: &str) -> Result<Evaluation, String> {
        self.evaluate(&parse(input)?)
    }

    /// Adds a warning for each `(:DAtu ... (vyatyAsa))` whose upadesha and gana are not in the
    /// dhatupatha: such a dhatu is derived as written.
    fn warn_about_unlisted_dhatus(&self, sexp: &Sexp, result: &mut Evaluation) {
        let Sexp::List(items) = sexp else { return };
        if items.first().and_then(|x| x.as_atom().ok()) == Some(":DAtu") {
            if let (Some(Sexp::List(base)), Ok(options)) = (
                items.get(1),
                self.parse_options(items.get(2..).unwrap_or(&[])),
            ) {
                if let ([Sexp::Atom(upadesha), Sexp::Atom(gana)], true) =
                    (base.as_slice(), options.as_written)
                {
                    let listed = parse_enum!(Gana, gana)
                        .map(|g| self.dhatus.iter().any(|(u, dg)| u == upadesha && *dg == g))
                        .unwrap_or(true);
                    if !listed {
                        result.warnings.push(format!(
                            "`{} {}` is not in the dhatupatha. It is derived as written.",
                            upadesha, gana
                        ));
                    }
                }
            }
        }
        for item in items {
            self.warn_about_unlisted_dhatus(item, result);
        }
    }

    /// Evaluates the full expression and returns the derived forms.
    ///
    /// - `tiN` and `sup` return tables unless every slot is given (see `Table`). A `tiN` is
    ///   derived per pada, so parasmaipada and Atmanepada forms are in separate sections.
    /// - `kft`, `tadDita`, `samAsa`, `strI` and `vAkya` return full derivations.
    pub fn evaluate(&self, sexp: &Sexp) -> Result<Evaluation, String> {
        self.bases.borrow_mut().clear();
        let v = self.v;
        let head = sexp
            .as_list()?
            .first()
            .ok_or_else(|| "empty expression".to_string())?
            .as_atom()?;

        let result = match canonical_head(head) {
            "tiN" | "tin" => {
                // Derive each pada separately, so that parasmaipada and Atmanepada forms are not
                // mixed in one cell. A pada that the dhatu cannot take derives nothing.
                let mut all_args: Vec<(DhatuPada, Tinanta)> = Vec::new();
                for pada in [DhatuPada::Parasmaipada, DhatuPada::Atmanepada] {
                    for args in self.eval_tinanta(sexp, Some(pada))? {
                        all_args.push((pada, args));
                    }
                }
                self.paradigms(
                    &all_args,
                    |(_, a)| a.dhatu().clone(),
                    |d, n| match d.aupadeshika() {
                        Some(text) => text.to_string(),
                        None => format!("dhatu {}", n),
                    },
                    |(pada, _)| Some(pada.as_str().to_string()),
                    |(_, a)| a.purusha().as_str().to_string(),
                    |(_, a)| a.vacana().as_str().to_string(),
                    |(_, a)| v.derive_tinantas(a),
                    false,
                )
            }
            "kft" => self.flat(
                self.eval_krdanta(sexp)?
                    .iter()
                    .flat_map(|args| v.derive_krdantas(args))
                    .collect(),
            ),
            "tadDita" if has_any_taddhita(sexp) => self.by_taddhita(&self.eval_taddhitanta(sexp)?),
            "tadDita" => self.flat(
                self.eval_taddhitanta(sexp)?
                    .iter()
                    .flat_map(|args| v.derive_taddhitantas(args))
                    .collect(),
            ),
            "sup" => {
                let all_args = self.eval_sup(sexp, false)?;
                self.paradigms(
                    &all_args,
                    |a| a.pratipadika().clone(),
                    |p, n| match p {
                        Pratipadika::Basic(b) => b.text().to_string(),
                        Pratipadika::Taddhitanta(t) if t.require().is_some() => {
                            t.require().clone().unwrap_or_default()
                        }
                        _ => format!("base {}", n),
                    },
                    |_| None,
                    |a| {
                        let n = Vibhakti::iter()
                            .position(|x| x == a.vibhakti())
                            .unwrap_or(0);
                        format!("{} {}", n + 1, a.vibhakti().as_str())
                    },
                    |a| a.vacana().as_str().to_string(),
                    |a| v.derive_subantas(a),
                    true,
                )
            }
            "samAsa" => self.flat(
                self.eval_samasa(sexp)?
                    .iter()
                    .flat_map(|args| v.derive_samasas(args))
                    .collect(),
            ),
            "strI" => self.flat(
                self.eval_stri(sexp)?
                    .iter()
                    .flat_map(|pratipadika| v.derive_stryantas(pratipadika))
                    .collect(),
            ),
            "vAkya" => {
                // The text of a prakriya joins the padas with no space. A sentence is written
                // with a space between the padas, so show it that way. Keep the first
                // derivation of each text: the sandhi pass runs the rules of the whole vakya
                // again, so an optional rule inside a pada (such as 6.4.134 for `yakft`) can
                // branch a second time and give the same text again.
                let mut texts: Vec<String> = Vec::new();
                let mut prakriyas: Vec<Prakriya> = Vec::new();
                for p in self
                    .eval_vakya(sexp)?
                    .iter()
                    .flat_map(|padas| v.derive_vakyas(padas))
                {
                    let text = Self::spaced_text(&p);
                    if !texts.contains(&text) {
                        texts.push(text);
                        prakriyas.push(p);
                    }
                }
                // Each pada was derived on its own first. Show those derivations before the
                // steps that join the padas.
                let pada_derivations: Vec<Vec<Derivation>> = prakriyas
                    .iter()
                    .map(|p| {
                        p.pada_prakriyas()
                            .iter()
                            .map(|pada| self.derivation(pada, &mut Vec::new()))
                            .collect()
                    })
                    .collect();
                let mut result = self.flat(prakriyas);
                let derivations = result
                    .blocks
                    .iter_mut()
                    .flat_map(|b| b.sections.iter_mut())
                    .filter_map(|s| match &mut s.body {
                        SectionBody::Derivations(ds) => Some(ds),
                        _ => None,
                    })
                    .flatten();
                for ((derivation, text), bases) in derivations.zip(texts).zip(pada_derivations) {
                    derivation.text = text;
                    // Keep any bases that `derivation` found itself, after those of the padas.
                    let mut all = bases;
                    all.append(&mut derivation.bases);
                    derivation.bases = all;
                }
                result
            }
            other => {
                return Err(format!(
                    "unsupported expression type: `{}` (try `tiN`, `kft`, `tadDita`, `sup`, \
                     `samAsa`, `strI` or `vAkya`)",
                    other
                ))
            }
        };
        let mut result = result;
        self.warn_about_unlisted_dhatus(sexp, &mut result);
        // A samasa type with no vigraha yet has none. That is not an error.
        result.vigraha = self.derive_vigraha_steps(sexp).unwrap_or_default();
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        static LISP: &'static LispEvaluator<'static> = {
            let v: &'static Vyakarana = Box::leak(Box::new(Vyakarana::new()));
            let patha = Dhatupatha::from_text(include_str!("../data/dhatupatha.tsv"))
                .expect("bundled dhatupatha is valid");
            Box::leak(Box::new(LispEvaluator::new(v, &patha)))
        };
    }

    /// Returns an evaluator with the bundled dhatupatha.
    fn lisp() -> &'static LispEvaluator<'static> {
        LISP.with(|l| *l)
    }

    /// Returns the only element of `items`, or an error.
    fn only<T>(mut items: Vec<T>) -> Result<T, String> {
        if items.len() == 1 {
            Ok(items.remove(0))
        } else {
            Err(format!("expected exactly one value, got {}", items.len()))
        }
    }

    fn dhatu(input: &str) -> Result<Dhatu, String> {
        only(lisp().eval_any_dhatu(&parse(input)?)?)
    }

    #[test]
    fn tokenizes_parens_without_spaces() {
        assert_eq!(
            tokenize("(a sanadi(san))"),
            vec!["(", "a", "sanadi", "(", "san", ")", ")"]
        );
    }

    #[test]
    fn parse_rejects_unbalanced_input() {
        assert!(parse("(a (b)").is_err());
        assert!(parse("a)").is_err());
        assert!(parse("(a) (b)").is_err());
    }

    #[test]
    fn parses_mula_dhatu_with_options() {
        let d = dhatu("(:DAtu (jYA\\ kryAdi) (sanAdi san))").expect("ok");
        assert_eq!(d.aupadeshika(), Some("jYA\\"));
        assert_eq!(d.gana(), Some(Gana::Kryadi));
        assert_eq!(d.sanadi(), &[Sanadi::san]);
    }

    #[test]
    fn parses_namadhatu_with_explicit_sanadi() {
        match dhatu("(:nAmaDAtu putra kyac)").expect("ok") {
            Dhatu::Nama(n) => assert_eq!(n.nama_sanadi(), &Some(Sanadi::kyac)),
            other => panic!("expected nama dhatu, got {:?}", other),
        }
    }

    #[test]
    fn parses_namadhatu_with_implicit_sanadi() {
        match dhatu("(:nAmaDAtu lohita)").expect("ok") {
            Dhatu::Nama(n) => assert_eq!(n.nama_sanadi(), &None),
            other => panic!("expected nama dhatu, got {:?}", other),
        }
    }

    #[test]
    fn parses_namadhatu_with_extra_options() {
        let d = dhatu("(:nAmaDAtu putra kyac (sanAdi san) (upasarga pra))").expect("ok");
        assert_eq!(d.sanadi(), &[Sanadi::san]);
        assert_eq!(d.prefixes(), &["pra".to_string()]);
    }

    #[test]
    fn rejects_non_nama_sanadi_in_nama_slot() {
        assert!(dhatu("(:nAmaDAtu putra san)").is_err());
        assert!(dhatu("(:nAmaDAtu putra yaN)").is_err());
        assert!(dhatu("(:nAmaDAtu putra yaNluk)").is_err());
    }

    #[test]
    fn accepts_ric_as_nama_sanadi() {
        match dhatu("(:nAmaDAtu bahu Ric)").expect("ok") {
            Dhatu::Nama(n) => assert_eq!(n.nama_sanadi(), &Some(Sanadi::Ric)),
            other => panic!("expected nama dhatu, got {:?}", other),
        }
    }

    #[test]
    fn rejects_taddhitanta_base_for_namadhatu() {
        assert!(dhatu("(:nAmaDAtu (:tadDitAnta (:prAtipadika upagu) aR) kyac)").is_err());
    }

    #[test]
    fn rejects_antargana_on_namadhatu() {
        assert!(dhatu("(:nAmaDAtu putra kyac (antargana Kutadi))").is_err());
    }

    #[test]
    fn lakara_is_written_as_its_label() {
        use Lakara::*;
        let all = [
            ("la~w", Lat),
            ("li~w", Lit),
            ("lu~w", Lut),
            ("lf~w", Lrt),
            ("le~w", Let),
            ("lo~w", Lot),
            ("laN", Lan),
            ("viDili~N", VidhiLin),
            ("ASIrli~N", AshirLin),
            ("lu~N", Lun),
            ("lf~N", Lrn),
        ];
        for (label, lakara) in all {
            assert_eq!(parse_lakara(label), Ok(lakara), "{label}");
        }
        // Rust variant names are aliases.
        assert_eq!(parse_lakara("Lat"), Ok(Lakara::Lat));
        assert_eq!(parse_lakara("vidhilin"), Ok(Lakara::VidhiLin));
        assert!(parse_lakara("li~N").is_err());
        assert!(parse_lakara("xyz").is_err());

        let (lakara, ..) = eval_params(&parse("(lu~N kartari)").unwrap()).unwrap();
        assert_eq!(lakara, Lun);
        let (lakara, ..) = eval_params(&parse("(ASIrli~N kartari)").unwrap()).unwrap();
        assert_eq!(lakara, AshirLin);
    }

    #[test]
    fn prayoga_is_written_in_slp1() {
        for ok in ["kartari", "karmaRi", "BAve", "Bhave"] {
            assert!(parse_prayoga(ok).is_ok(), "{ok}");
        }
        for bad in ["Kartari", "Karmani", "karmani", "KARTARI", "karman"] {
            assert!(parse_prayoga(bad).is_err(), "{bad}");
        }
        assert_eq!(parse_prayoga("karmaRi"), Ok(Prayoga::Karmani));
        assert!(params("(la~w Kartari)").is_err());
        assert!(params("(la~w kartari)").is_ok());
    }

    /// Returns just the (purushas, vacanas) from `eval_params`.
    fn params(input: &str) -> Result<(Vec<Purusha>, Vec<Vacana>), String> {
        let (_, _, purushas, vacanas) = eval_params(&parse(input)?)?;
        Ok((purushas, vacanas))
    }

    const ALL_PURUSHAS: [Purusha; 3] = [Purusha::Prathama, Purusha::Madhyama, Purusha::Uttama];
    const ALL_VACANAS: [Vacana; 3] = [Vacana::Eka, Vacana::Dvi, Vacana::Bahu];

    #[test]
    fn omitted_purusha_and_vacana_mean_all() {
        let (p, v) = params("(la~w kartari)").expect("ok");
        assert_eq!(p, ALL_PURUSHAS);
        assert_eq!(v, ALL_VACANAS);
    }

    #[test]
    fn bhave_means_prathama_eka_only() {
        let (p, v) = params("(la~w BAve)").expect("ok");
        assert_eq!(p, vec![Purusha::Prathama]);
        assert_eq!(v, vec![Vacana::Eka]);
        assert!(params("(la~w BAve Prathama eka)").is_ok());
        assert!(params("(la~w BAve maDyama)")
            .unwrap_err()
            .contains("praTama"));
        assert!(params("(la~w BAve Prathama dvi)")
            .unwrap_err()
            .contains("ekavacana"));
        assert!(params("(la~w BAve bahu)").is_err());
    }

    #[test]
    fn omitted_vacana_means_all_vacanas() {
        let (p, v) = params("(la~w kartari Prathama)").expect("ok");
        assert_eq!(p, vec![Purusha::Prathama]);
        assert_eq!(v, ALL_VACANAS);
    }

    #[test]
    fn lone_vacana_is_classified_by_value() {
        let (p, v) = params("(la~w kartari dvi)").expect("ok");
        assert_eq!(p, ALL_PURUSHAS);
        assert_eq!(v, vec![Vacana::Dvi]);
    }

    #[test]
    fn explicit_purusha_and_vacana_mean_one_form() {
        let (p, v) = params("(la~w kartari Prathama dvi)").expect("ok");
        assert_eq!(p, vec![Purusha::Prathama]);
        assert_eq!(v, vec![Vacana::Dvi]);
    }

    #[test]
    fn accepts_slp1_labels_for_purusha_and_vacana() {
        let (p, v) = params("(la~w kartari maDyama bahu)").expect("ok");
        assert_eq!(p, vec![Purusha::Madhyama]);
        assert_eq!(v, vec![Vacana::Bahu]);
    }

    #[test]
    fn rejects_bad_params() {
        // Too few and too many atoms.
        assert!(params("(la~w)").is_err());
        assert!(params("(la~w kartari Prathama eka dvi)").is_err());
        // Duplicates.
        assert!(params("(la~w kartari Prathama Madhyama)").is_err());
        assert!(params("(la~w kartari eka dvi)").is_err());
        // Wrong order.
        assert!(params("(la~w kartari dvi Prathama)").is_err());
        // Neither a purusha nor a vacana.
        assert!(params("(la~w kartari xyz)").is_err());
        assert!(params("(la~w kartari Prathama xyz)").is_err());
    }

    #[test]
    fn tinanta_cross_product_is_purusha_major() {
        let sexp = parse("(tiN (:DAtu (BU BvAdi)) (la~w kartari))").expect("ok");
        let all = lisp().eval_tinanta(&sexp, None).expect("ok");
        assert_eq!(all.len(), 9);
        let got: Vec<_> = all.iter().map(|a| (a.purusha(), a.vacana())).collect();
        let mut expected = Vec::new();
        for p in ALL_PURUSHAS {
            for v in ALL_VACANAS {
                expected.push((p, v));
            }
        }
        assert_eq!(got, expected);
    }

    fn krdanta(input: &str) -> Result<Krdanta, String> {
        only(lisp().eval_krdanta(&parse(input)?)?)
    }

    fn taddhitanta(input: &str) -> Result<Taddhitanta, String> {
        only(lisp().eval_taddhitanta(&parse(input)?)?)
    }

    #[test]
    fn parses_simple_krdanta() {
        let k = krdanta("(kft (:DAtu (BU BvAdi)) tavya)").expect("ok");
        assert_eq!(k.krt(), Krt::from(BaseKrt::tavya));
        assert_eq!(k.dhatu().aupadeshika(), Some("BU"));
    }

    #[test]
    fn parses_krdanta_options() {
        let k =
            krdanta("(kft (:DAtu (BU BvAdi)) Satf (lakAra la~w) (prayoga kartari))").expect("ok");
        assert_eq!(k.lakara(), Some(Lakara::Lat));
        assert_eq!(k.prayoga(), Some(Prayoga::Kartari));
    }

    #[test]
    fn parses_krdanta_upapada() {
        let k = krdanta("(kft (:DAtu (qukf\\Y tanAdi)) wa (upapada kumBa))").expect("ok");
        assert!(k.upapada().is_some());
    }

    #[test]
    fn kvip_is_written_kvip_though_the_engine_labels_it_kvp() {
        // The engine's label has no `i`, but the grammar writes the traditional name. The old
        // spellings still parse.
        let expected = parse_krt("kvip").expect("ok");
        assert_eq!(parse_krt("kvp"), Ok(expected));
        assert_eq!(parse_krt("kvi~p"), Ok(expected));
        let unadi = parse_krt("uRAdi:kvip").expect("ok");
        assert_ne!(unadi, expected);
        assert_eq!(parse_krt("uRAdi:kvi~p"), Ok(unadi));
        assert_eq!(parse_krt("unAdi:kvip"), Ok(unadi));
        assert_eq!(parse_krt("unAdi:kvi~p"), Ok(unadi));

        let krts = completions().krts;
        assert!(krts.iter().any(|k| k == "kvip"));
        assert!(krts.iter().any(|k| k == "uRAdi:kvip"));
        assert!(!krts
            .iter()
            .any(|k| k.contains("kvp") || k.contains("kvi~p")));
    }

    #[test]
    fn the_vuk_of_bhu_is_doubled_with_the_dhatu() {
        // vuk is the last part of the dhatu (1.1.46), so 6.1.8 doubles `BUv` and 7.4.60 then
        // reduces the abhyasa to `BU`.
        let d = first_derivation("(tiN (:DAtu (BU BvAdi)) (li~w kartari praTama eka))");
        let step = |code: &str| d.steps.iter().find(|s| s.code == code).expect("step");
        assert_eq!(step("6.1.8").terms, ["BUv", "BUv", "a"]);
        assert_eq!(step("7.4.60").terms, ["BU", "BUv", "a"]);
    }

    #[test]
    fn the_yuk_of_pa_is_merged_into_the_dhatu_before_doubling() {
        // 7.3.37 adds yuk to `pA` as part of the dhatu (`pAy`). 6.1.11 gives the abhyasa `pA`,
        // so 7.4.60 has nothing to do, and 7.4.4 makes the abhyasa `pI` (apIpyat).
        let d =
            first_derivation("(tiN (:DAtu (pA\\ BvAdi) (sanAdi Ric)) (lu~N kartari praTama eka))");
        let step = |code: &str| d.steps.iter().find(|s| s.code == code).expect("step");
        assert_eq!(step("6.1.11").terms[..2], ["pAy", "pAy"]);
        assert_eq!(step("7.4.4").terms[..2], ["pI", "py"]);
        assert_eq!(d.text, "apIpyat");
    }

    #[test]
    fn a_step_shows_kvip_before_its_it_letters_are_gone() {
        let d = first_derivation("(kft (:DAtu (BU BvAdi) (upasarga pra)) kvi~p)");
        let step = |code: &str| d.steps.iter().find(|s| s.code == code).expect("step");
        assert_eq!(step("1.3.3").terms.last().map(String::as_str), Some("kvip"));
        assert_eq!(step("1.3.9").terms.last().map(String::as_str), Some("v"));
    }

    #[test]
    fn krdanta_accepts_unadi_labels() {
        assert!(parse_krt("kvip").is_ok());
        assert!(parse_krt("nosuch").is_err());
    }

    #[test]
    fn unadi_pratyayas_derive_through_krt() {
        let v = lisp().vyakarana();
        let forms = |input: &str| {
            let mut ret: Vec<String> = v
                .derive_krdantas(&krdanta(input).unwrap())
                .iter()
                .map(|p| p.text())
                .collect();
            ret.sort();
            ret.dedup();
            ret
        };
        assert_eq!(forms("(kft (:DAtu (qukf\\Y tanAdi)) uR)"), vec!["kAru"]);
        assert_eq!(
            forms("(kft (:DAtu (jIva~ BvAdi)) radAnuk)"),
            vec!["jIradAnu"]
        );
        assert_eq!(forms("(kft (:DAtu (ava~ BvAdi)) wizac)"), vec!["aviza"]);
        assert_eq!(forms("(kft (:DAtu (maha~ BvAdi)) wizac)"), vec!["mahiza"]);

        // A valid label that does not apply to the dhatu derives nothing.
        assert!(forms("(kft (:DAtu (kf\\Y tanAdi)) uR)").is_empty());
    }

    #[test]
    fn base_krt_wins_over_unadi_for_shared_labels() {
        for unadi in Unadi::iter() {
            let label = unadi.as_str();
            if let Ok(base) = parse_enum!(BaseKrt, label) {
                assert_eq!(parse_krt(label).unwrap(), Krt::from(base), "{}", label);
            }
        }
    }

    #[test]
    fn unadi_prefix_selects_the_unadi() {
        for unadi in Unadi::iter() {
            let label = format!("{}{}", UNADI_PREFIX, unadi.as_str());
            assert_eq!(parse_krt(&label).unwrap(), Krt::from(unadi), "{}", label);
        }
        // `Ru` alone is the base krt `ru`.
        assert_eq!(parse_krt("Ru").unwrap(), Krt::from(BaseKrt::ru));
        assert_eq!(parse_krt("uRAdi:Ru").unwrap(), Krt::from(Unadi::Ru));
        assert!(parse_krt("uRAdi:nosuch").is_err());
        assert!(parse_krt("uRAdi:").is_err());
    }

    #[test]
    fn unadi_prefix_has_the_alias_unadi() {
        for unadi in Unadi::iter() {
            let label = format!("{}{}", UNADI_PREFIX_ALIAS, unadi.as_str());
            assert_eq!(parse_krt(&label).unwrap(), Krt::from(unadi), "{}", label);
        }
        assert!(parse_krt("unAdi:nosuch").is_err());
        assert_eq!(
            derived_forms("(kft (:DAtu (zWA\\ BvAdi)) unAdi:Ru)"),
            derived_forms("(kft (:DAtu (zWA\\ BvAdi)) uRAdi:Ru)")
        );
        // The editor suggests only the canonical prefix.
        let krts = completions().krts;
        assert!(krts.iter().any(|k| k == "uRAdi:Ru"));
        assert!(!krts.iter().any(|k| k.starts_with(UNADI_PREFIX_ALIAS)));
    }

    #[test]
    fn unadi_prefix_derives_stha_nu() {
        // 3.37 sTARu (the label `Ru` alone is the base krt `ru`).
        let forms = derived_forms("(kft (:DAtu (zWA\\ BvAdi)) uRAdi:Ru)");
        assert_eq!(forms, vec!["sTARu"]);
    }

    #[test]
    fn rejects_bad_krdanta() {
        assert!(krdanta("(kft (:DAtu (BU BvAdi)) nosuch)").is_err());
        assert!(krdanta("(kft (:DAtu (BU BvAdi)))").is_err());
        assert!(krdanta("(kft (:DAtu (BU BvAdi)) tavya bogus(x))").is_err());
        assert!(krdanta("(kfd (:DAtu (BU BvAdi)) tavya)").is_err());
        // `artha` takes exactly one value.
        assert!(krdanta("(kft (:DAtu (BU BvAdi)) tavya (arTa Karta Karma))").is_err());
    }

    #[test]
    fn parses_simple_taddhitanta() {
        let t = taddhitanta("(tadDita (:prAtipadika upagu) aR (arTa TasyaApatyam))").expect("ok");
        assert_eq!(t.taddhita(), Taddhita::aR);
        assert_eq!(t.artha(), Some(TaddhitaArtha::TasyaApatyam));
        assert!(matches!(t.pratipadika(), Pratipadika::Basic(_)));
    }

    #[test]
    fn rejects_require_option() {
        // `require` is not part of the grammar.
        assert!(taddhitanta("(tadDita (:prAtipadika dUra) izWan require(davizWa))").is_err());
        assert!(krdanta("(kft (:DAtu (BU BvAdi)) Satf require(Bavat))").is_err());
    }

    /// Returns the texts of every form derived from `taddhitantas`.
    fn forms(taddhitantas: &[Taddhitanta]) -> Vec<String> {
        let v = lisp().vyakarana();
        taddhitantas
            .iter()
            .flat_map(|t| v.derive_taddhitantas(t))
            .map(|p| p.text())
            .collect()
    }

    #[test]
    fn nested_taddhitanta_derives_without_require() {
        let ts = lisp()
            .eval_taddhitanta(
                &parse("(tadDita (:tadDitAnta (:prAtipadika upagu) aR) tva)").expect("ok"),
            )
            .expect("ok");
        assert!(forms(&ts).contains(&"Opagavatva".to_string()));
    }

    #[test]
    fn nested_taddhitanta_is_expanded_once_per_form() {
        // `yuvan` + `izWan` has two forms (yavizWa, kanizWa), so the outer derivation must be
        // applied to both.
        let ts = lisp()
            .eval_taddhitanta(
                &parse("(tadDita (:tadDitAnta (:prAtipadika yuvan) izWan) tva)").expect("ok"),
            )
            .expect("ok");
        assert_eq!(ts.len(), 2);
        let forms = forms(&ts);
        assert!(forms.contains(&"yavizWatva".to_string()));
        assert!(forms.contains(&"kanizWatva".to_string()));
    }

    #[test]
    fn parses_chained_bases() {
        let t = taddhitanta("(tadDita (:tadDitAnta (:prAtipadika upagu) aR) tva)").expect("ok");
        assert!(matches!(t.pratipadika(), Pratipadika::Taddhitanta(_)));

        let t = taddhitanta("(tadDita (:kfdanta (:DAtu (kf\\Y tanAdi)) tfc) tva)").expect("ok");
        assert!(matches!(t.pratipadika(), Pratipadika::Krdanta(_)));
    }

    #[test]
    fn namadhatu_accepts_pratipadika_expression() {
        let input = "(:nAmaDAtu (:kfdanta (:DAtu (aSa~ BvAdi)) lyuw) kyac)";
        match dhatu(input).expect("ok") {
            Dhatu::Nama(n) => {
                assert!(matches!(n.pratipadika(), Pratipadika::Krdanta(_)));
                assert_eq!(n.nama_sanadi(), &Some(Sanadi::kyac));
            }
            other => panic!("expected nama dhatu, got {:?}", other),
        }
    }

    #[test]
    fn rejects_bad_taddhitanta() {
        assert!(taddhitanta("(tadDita (:prAtipadika upagu) nosuch)").is_err());
        assert!(taddhitanta("(tadDita (:prAtipadika upagu) aR (arTa Nope))").is_err());
        assert!(taddhitanta("(tadDita (:prAtipadika upagu) aR (lakAra la~w))").is_err());
        assert!(taddhitanta("(tadDita upagu aR)").is_err());
        assert!(taddhitanta("(tadDita (:bogus upagu) aR)").is_err());
    }

    fn subantas(input: &str) -> Result<Vec<Subanta>, String> {
        lisp().eval_sup(&parse(input)?, false)
    }

    /// Returns the texts of every form derived from `subantas`.
    fn sup_forms(subantas: &[Subanta]) -> Vec<String> {
        let v = lisp().vyakarana();
        subantas
            .iter()
            .flat_map(|s| v.derive_subantas(s))
            .map(|p| p.text())
            .collect()
    }

    #[test]
    fn upasarga_of_a_krdanta_does_not_make_the_stem_nadi() {
        // `ni` ends in `i`, but it is only the upasarga of `nizad`, so 1.4.6 does not apply.
        let s = subantas(
            "(sup (:kfdanta (:DAtu (za\\dx~ tudAdi) (upasarga ni)) kvip) strI caturTI eka)",
        )
        .expect("ok");
        assert_eq!(sup_forms(&s), vec!["nizade".to_string()]);
    }

    #[test]
    fn upapada_of_a_krdanta_does_not_make_the_stem_nadi() {
        // `agni` and `Denu` end in `i` and `u`, but they are only the upapada of the stem.
        for upapada in ["agni", "Denu"] {
            let input = format!(
                "(sup (:kfdanta (:DAtu (za\\dx~ tudAdi)) kvip (upapada {upapada})) strI caturTI eka)"
            );
            let s = subantas(&input).expect("ok");
            assert_eq!(sup_forms(&s), vec![format!("{upapada}zade")], "{upapada}");
        }
    }

    #[test]
    fn sup_single_form() {
        let s = subantas("(sup (:prAtipadika bahu) puM praTamA bahu)").expect("ok");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].linga(), Linga::Pum);
        assert_eq!(s[0].vibhakti(), Vibhakti::Prathama);
        assert_eq!(s[0].vacana(), Vacana::Bahu);
        assert_eq!(sup_forms(&s), vec!["bahavaH".to_string()]);
    }

    #[test]
    fn sup_omitted_vibhakti_prints_the_paradigm() {
        let s = subantas("(sup (:prAtipadika rAma) puM)").expect("ok");
        assert_eq!(s.len(), 24);
        // Vibhakti-major, in order.
        assert_eq!(s[0].vibhakti(), Vibhakti::Prathama);
        assert_eq!(s[0].vacana(), Vacana::Eka);
        assert_eq!(s[1].vacana(), Vacana::Dvi);
        assert_eq!(s[23].vibhakti(), Vibhakti::Sambodhana);
        assert_eq!(s[23].vacana(), Vacana::Bahu);
    }

    #[test]
    fn sup_lone_vacana_is_classified_by_value() {
        let s = subantas("(sup (:prAtipadika rAma) puM dvi)").expect("ok");
        assert_eq!(s.len(), 8);
        assert!(s.iter().all(|x| x.vacana() == Vacana::Dvi));
    }

    #[test]
    fn sup_accepts_variant_names() {
        let s = subantas("(sup (:prAtipadika rAma) Pum Trtiya Eka)").expect("ok");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].vibhakti(), Vibhakti::Trtiya);
    }

    #[test]
    fn sup_rejects_bad_input() {
        assert!(subantas("(sup (:prAtipadika rAma))").is_err()); // no linga
        assert!(subantas("(sup (:prAtipadika rAma) xyz)").is_err());
        assert!(subantas("(sup (:prAtipadika rAma) puM eka praTamA)").is_err()); // wrong order
        assert!(subantas("(sup (:prAtipadika rAma) puM praTamA dvitIyA)").is_err());
        assert!(subantas("(sup (:prAtipadika rAma) puM eka dvi)").is_err());
        assert!(subantas("(sup (:prAtipadika rAma) puM praTamA eka bahu)").is_err());
        assert!(subantas("(subanta (:prAtipadika rAma) puM)").is_err());
    }

    /// Returns the sorted forms of the first-case singular of `base` in `linga`.
    fn first_singular(base: &str, linga: &str) -> Vec<String> {
        let s = subantas(&format!("(sup {} {} praTamA eka)", base, linga)).expect("ok");
        let mut forms = sup_forms(&s);
        forms.sort();
        forms
    }

    /// Returns `krdanta` as `(sup (:kft ...) linga ...)`, whose first case singular is asked for.
    fn first_singular_of(base: &str, linga: &str) -> Vec<String> {
        first_singular(&base.replace("(kft", "(:kft"), linga)
    }

    #[test]
    fn krdanta_lisp_writes_the_options_of_a_dhatu() {
        let bhu = Dhatu::mula(slp1("BU").unwrap(), Gana::Bhvadi);
        let text = |k: Krdanta| krdanta_lisp(&k).expect("ok");

        assert_eq!(
            text(Krdanta::new(bhu.clone(), BaseKrt::ac)),
            "(kft (:DAtu (BU BvAdi)) ac)"
        );
        assert_eq!(
            text(Krdanta::new(
                bhu.clone().with_prefix("anu").with_prefix("vi"),
                BaseKrt::kta
            )),
            "(kft (:DAtu (BU BvAdi) (upasarga anu vi)) kta)"
        );
        assert_eq!(
            text(Krdanta::new(
                bhu.clone().with_sanadi(&[Sanadi::Ric, Sanadi::san]),
                BaseKrt::tfc
            )),
            "(kft (:DAtu (BU BvAdi) (sanAdi Ric san)) tfc)"
        );
        let satf = Krdanta::builder()
            .dhatu(bhu.clone())
            .krt(BaseKrt::Satf)
            .lakara(Lakara::Lrt)
            .prayoga(Prayoga::Karmani)
            .build()
            .expect("ok");
        assert_eq!(
            text(satf),
            "(kft (:DAtu (BU BvAdi)) Satf~ (lakAra lf~w) (prayoga karmaRi))"
        );
        assert_eq!(
            text(Krdanta::new(bhu, Unadi::Ru)),
            "(kft (:DAtu (BU BvAdi)) uRAdi:Ru)"
        );

        let nama = Dhatu::nama(
            Pratipadika::basic(slp1("putra").unwrap()),
            Some(Sanadi::kyac),
        );
        assert_eq!(
            text(Krdanta::new(nama, BaseKrt::ac)),
            "(kft (:nAmaDAtu (:prAtipadika putra) kyac) ac)"
        );
    }

    #[test]
    fn subanta_lisp_wraps_the_krdanta_in_a_sup() {
        let k = Krdanta::new(
            Dhatu::mula(slp1("BU").unwrap(), Gana::Bhvadi),
            BaseKrt::ktin,
        );
        for (linga, name) in [
            (Linga::Pum, "puM"),
            (Linga::Stri, "strI"),
            (Linga::Napumsaka, "napuMsaka"),
        ] {
            let text = subanta_lisp(&k, linga).expect("ok");
            assert_eq!(text, format!("(sup (:kft (:DAtu (BU BvAdi)) ktin) {name})"));
            assert!(subantas(&format!("{text}")).is_ok());
        }
    }

    #[test]
    fn krdanta_lisp_is_none_for_a_part_it_cannot_write() {
        let bhu = Dhatu::mula(slp1("BU").unwrap(), Gana::Bhvadi);
        let with_artha = Krdanta::builder()
            .dhatu(bhu.clone())
            .krt(BaseKrt::ac)
            .artha(KrtArtha::Karta)
            .build()
            .expect("ok");
        assert_eq!(krdanta_lisp(&with_artha), None);

        let gati = bhu.with_gati(GatiKind::Cvi, "Sukla");
        assert_eq!(krdanta_lisp(&Krdanta::new(gati, BaseKrt::ktvA)), None);
    }

    #[test]
    fn krdanta_lisp_gives_the_krdanta_again() {
        let mula = |upadesha: &str, gana| Dhatu::mula(slp1(upadesha).unwrap(), gana);
        let cases = vec![
            Krdanta::new(mula("BU", Gana::Bhvadi), BaseKrt::ac),
            Krdanta::new(mula("BU", Gana::Bhvadi).with_prefix("anu"), BaseKrt::kta),
            Krdanta::new(
                mula("BU", Gana::Bhvadi).with_sanadi(&[Sanadi::Ric]),
                BaseKrt::tfc,
            ),
            Krdanta::new(mula("qukf\\Y", Gana::Tanadi), BaseKrt::lyuw),
            Krdanta::builder()
                .dhatu(mula("tu\\da~^", Gana::Tudadi))
                .krt(BaseKrt::Satf)
                .lakara(Lakara::Lat)
                .build()
                .unwrap(),
            Krdanta::new(mula("zWA\\", Gana::Bhvadi), Unadi::Ru),
            Krdanta::new(
                Dhatu::nama(
                    Pratipadika::basic(slp1("putra").unwrap()),
                    Some(Sanadi::kyac),
                ),
                BaseKrt::ac,
            ),
        ];
        for krdanta in cases {
            let text = krdanta_lisp(&krdanta).expect("ok");
            let evaluated = lisp()
                .eval_krdanta(&parse(&text).expect("parses"))
                .expect("ok");
            assert_eq!(evaluated, vec![krdanta], "{text}");
        }
    }

    #[test]
    fn a_krdanta_of_a_dhatu_gives_the_forms_of_its_lingas() {
        let base = "(kft (:DAtu (BU BvAdi)) ac)";
        assert_eq!(first_singular_of(base, "puM"), vec!["BavaH".to_string()]);
        assert_eq!(first_singular_of(base, "strI"), vec!["BavA".to_string()]);
        assert_eq!(
            first_singular_of(base, "napuMsaka"),
            vec!["Bavam".to_string()]
        );
        assert_eq!(
            first_singular_of("(kft (:DAtu (qukf\\Y tanAdi)) lyuw)", "napuMsaka"),
            vec!["karaRam".to_string()]
        );
        assert_eq!(
            first_singular_of("(kft (:DAtu (BU BvAdi)) ktin)", "strI"),
            vec!["BUtiH".to_string()]
        );
    }

    #[test]
    fn a_stri_of_a_satf_gives_both_of_its_forms() {
        let base = "(kft (:DAtu (tuda~ tudAdi)) Satf (lakAra la~w) (prayoga kartari))";
        assert_eq!(
            first_singular_of(base, "strI"),
            vec!["tudantI".to_string(), "tudatI".to_string()]
        );
        // The same when the strI pratyaya is written out.
        assert_eq!(
            first_singular(
                &format!("(:strI {})", base.replace("(kft", "(:kft")),
                "strI"
            ),
            vec!["tudantI".to_string(), "tudatI".to_string()]
        );
    }

    #[test]
    fn sup_chains_from_krdanta_and_taddhitanta() {
        let s =
            subantas("(sup (:kfdanta (:DAtu (qukf\\Y tanAdi)) tfc) puM praTamA eka)").expect("ok");
        assert_eq!(sup_forms(&s), vec!["kartA".to_string()]);

        let s =
            subantas("(sup (:tadDitAnta (:prAtipadika upagu) aR) puM praTamA eka)").expect("ok");
        assert_eq!(sup_forms(&s), vec!["OpagavaH".to_string()]);
    }

    // The terms inside a finished base are not given `Bha` or `Pada` again in a later pass. With
    // `Bha`, the bhasya rules ran on them again: the `an` of `ana` (lyuw) was lost before `Ca`
    // once a sup or another taddhita was added. With `Pada` (before an elided pratyaya), the
    // tripadi treated the stem as the end of a word, and `n` was lost or `t` became `d`.
    #[test]
    fn a_later_pratyaya_does_not_retag_the_terms_inside_a_base() {
        let lyuw = r"(:kft (:DAtu (qukf\Y tanAdi)) lyuw)";
        let cha = format!("(:tadDita {lyuw} Ca)");
        let pada = "(:sup (:prAtipadika rAjan) puM zazWI eka)";
        for (expression, expected) in [
            // 6.4.144 removed `an` here.
            (format!("(sup {cha} puM praTamA eka)"), "karaRIyaH"),
            (format!("(tadDita {cha} tva)"), "karaRIyatva"),
            (
                format!("(sup (:tadDita {lyuw} Wak) puM praTamA eka)"),
                "kAraRikaH",
            ),
            (
                format!("(samAsa tatpuruza {pada} (:sup {cha} puM praTamA eka))"),
                "rAjakaraRIya",
            ),
            (
                "(sup (:tadDita (:kft (:DAtu (BU BvAdi)) lyuw) Ca) puM praTamA eka)".to_string(),
                "BavanIyaH",
            ),
            // 6.4.135 and 7.3.54 changed `han` here.
            (
                r"(sup (:tadDita (:kft (:DAtu (ha\na~ adAdi)) ac) Ca) puM praTamA eka)".to_string(),
                "hanIyaH",
            ),
            // 8.2.7 removed the `n` here.
            (
                "(sup (:strI (:tadDita (:prAtipadika devana) aR)) strI praTamA eka)".to_string(),
                "dEvanI",
            ),
            // 8.2.39 changed `t` to `d` here.
            (
                "(sup (:strI (:tadDita (:kft (:DAtu (BU BvAdi)) kta) aR)) strI praTamA eka)"
                    .to_string(),
                "BOtI",
            ),
        ] {
            // Two sutras can add the same pratyaya (4.2.47 and 4.4.2 add `Wak`).
            let mut forms = derived_forms(&expression);
            forms.dedup();
            assert_eq!(forms, vec![expected], "{expression}");
        }
    }

    // 7.3.54 needs a Yit or Rit pratyaya that is taught after a dhatu. It also applied before a
    // taddhita, which gave GAna for hAna.
    #[test]
    fn a_taddhita_does_not_give_han_the_kutva_of_7_3_54() {
        let ac = r"(:kft (:DAtu (ha\na~ adAdi)) ac)";
        for (expression, expected) in [
            (format!("(tadDita {ac} aR)"), "hAna"),
            (format!("(sup (:tadDita {ac} aR) puM praTamA eka)"), "hAnaH"),
            // A krt still gets it.
            (r"(kft (:DAtu (ha\na~ adAdi)) GaY)".to_string(), "GAta"),
        ] {
            let mut forms = derived_forms(&expression);
            forms.dedup();
            assert_eq!(forms, vec![expected], "{expression}");
        }
    }

    #[test]
    fn sup_expands_each_form_of_a_nested_base() {
        let s =
            subantas("(sup (:tadDitAnta (:prAtipadika yuvan) izWan) puM praTamA eka)").expect("ok");
        // The sup derives the nested base itself, so there is one subanta for both forms.
        let forms = sup_forms(&s);
        assert!(forms.contains(&"yavizWaH".to_string()));
        assert!(forms.contains(&"kanizWaH".to_string()));
    }

    #[test]
    fn a_nested_taddhitanta_in_a_samasa_gives_one_vigraha_step() {
        // `idam` + `tva` has two forms by the optional 8.4.59. A pin for each form would make a
        // second samasa that derives nothing, and a second step with an empty text.
        let eval = |input: &str| {
            lisp()
                .derive_vigraha_steps(&parse(input).expect("ok"))
                .expect("ok")
        };
        let steps = eval(
            "(samAsa karmaDAraya (:sup (:prAtipadika nIla) napuMsaka praTamA eka) \
             (:sup (:tadDita (:prAtipadika idam) tva) napuMsaka praTamA eka))",
        );
        assert_eq!(steps.len(), 1, "{steps:?}");
        assert_eq!(
            steps[0].samasa,
            vec!["nIledaMtva".to_string(), "nIledantva".to_string()]
        );
        assert_eq!(
            steps[0].vigrahas,
            vec!["nIlam ca ( tad / tat ) ( idaMtvam / idantvam ) ca".to_string()]
        );
    }

    #[test]
    fn sup_avyaya() {
        let s = subantas("(sup (:avyaya ca))").expect("ok");
        assert_eq!(s.len(), 1);
        assert!(s[0].is_avyaya());
        assert_eq!(sup_forms(&s), vec!["ca".to_string()]);

        // An avyaya krdanta.
        let s = subantas("(sup (:kfdanta (:DAtu (BU BvAdi)) ktvA))").expect("ok");
        assert_eq!(sup_forms(&s), vec!["BUtvA".to_string()]);

        // An avyaya takes no further atoms.
        assert!(subantas("(sup (:avyaya ca) puM)").is_err());
    }

    #[test]
    fn sup_avyaya_taddhitanta_takes_no_linga() {
        // cvi-anta words are avyaya (1.1.38).
        let s = subantas("(sup (:tadDitAnta (:prAtipadika Sukla) cvi~))").expect("ok");
        assert!(s[0].is_avyaya());
        assert_eq!(sup_forms(&s), vec!["SuklI".to_string()]);
        assert!(subantas("(sup (:tadDitAnta (:prAtipadika Sukla) cvi~) puM praTamA eka)").is_err());

        // Other taddhitantas still need a linga.
        assert!(subantas("(sup (:tadDitAnta (:prAtipadika upagu) aR))").is_err());
        assert!(subantas("(sup (:tadDitAnta (:prAtipadika upagu) aR) puM praTamA eka)").is_ok());
    }

    #[test]
    fn samasa_with_a_cvi_anta_first_member() {
        let s = samasas(
            "(samAsa tatpuruza (:sup (:tadDitAnta (:prAtipadika Sukla) cvi~)) \
             (:sup (:kfdanta (:DAtu (qukf\\Y tanAdi)) ktvA)))",
        )
        .expect("ok");
        let v = Vyakarana::new();
        let forms: Vec<_> = s
            .iter()
            .flat_map(|x| v.derive_samasas(x))
            .map(|p| p.text())
            .collect();
        assert_eq!(forms, vec!["SuklIkftya".to_string()]);
    }

    #[test]
    fn upapada_accepts_a_sup_component() {
        let k = krdanta(
            "(kft (:DAtu (qukf\\Y tanAdi)) aR (upapada (:sup (:prAtipadika kumBa) puM dvitIyA eka)))",
        )
        .expect("ok");
        let upapada = k.upapada().expect("present");
        assert_eq!(upapada.vibhakti(), Vibhakti::Dvitiya);

        // A bare `(:sup ...)` component must have every slot.
        assert!(krdanta(
            "(kft (:DAtu (qukf\\Y tanAdi)) aR (upapada (:sup (:prAtipadika kumBa) puM)))"
        )
        .is_err());
    }

    fn samasas(input: &str) -> Result<Vec<Samasa>, String> {
        lisp().eval_samasa(&parse(input)?)
    }

    #[test]
    fn samasa_parses_type_and_padas() {
        let s = samasas(
            "(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
             (:sup (:prAtipadika puruza) puM praTamA eka))",
        )
        .expect("ok");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].samasa_type(), SamasaType::Tatpurusha);
        assert_eq!(s[0].padas().len(), 2);
        assert!(!s[0].stri());
    }

    #[test]
    fn samasa_derives() {
        let s = samasas(
            "(samAsa bahuvrIhi (:sup (:prAtipadika UQa) puM praTamA eka) \
             (:sup (:prAtipadika raTa) puM praTamA eka))",
        )
        .expect("ok");
        let v = lisp().vyakarana();
        let forms: Vec<_> = s
            .iter()
            .flat_map(|x| v.derive_samasas(x))
            .map(|p| p.text())
            .collect();
        assert!(forms.contains(&"UQaraTa".to_string()));
    }

    #[test]
    fn samasa_history_shows_the_sup_of_the_last_pada() {
        let r = lisp()
            .evaluate_str(
                "(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
                 (:sup (:prAtipadika puruza) puM praTamA eka))",
            )
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        assert_eq!(ds[0].text, "rAjapuruza");
        let steps: Vec<_> = ds[0].steps.iter().map(|s| s.terms.join(" + ")).collect();
        assert!(
            steps.contains(&"rAjan + Nas + puruza + su~".to_string()),
            "{steps:?}"
        );
    }

    #[test]
    fn samasa_with_avyaya_pada_and_stri_option() {
        let s = samasas(
            "(samAsa avyayIBAva (:sup (:avyaya upa)) \
             (:sup (:prAtipadika agni) puM praTamA eka) (strI true))",
        )
        .expect("ok");
        assert!(s[0].padas()[0].is_avyaya());
        assert!(s[0].stri());
    }

    #[test]
    fn samasa_bare_avyaya_pada_is_shorthand_for_sup() {
        let long = samasas(
            "(samAsa avyayIBAva (:sup (:avyaya upa)) (:sup (:prAtipadika kumBa) puM praTamA eka))",
        )
        .expect("ok");
        let short = samasas(
            "(samAsa avyayIBAva (:avyaya upa) (:sup (:prAtipadika kumBa) puM praTamA eka))",
        )
        .expect("ok");
        assert_eq!(long, short);
        assert!(short[0].padas()[0].is_avyaya());

        // It also works for the later padas and in a nested samasa.
        assert!(samasas(
            "(samAsa tatpuruza (:sup (:prAtipadika kumBa) puM praTamA eka) (:avyaya ca))"
        )
        .is_ok());
        assert!(samasas(
            "(samAsa tatpuruza (:avyaya naY) (:sup (:prAtipadika brAhmaRa) puM praTamA eka))"
        )
        .is_ok());

        // An avyaya still takes no linga, vibhakti or vacana.
        assert!(samasas(
            "(samAsa tatpuruza (:avyaya naY puM) (:sup (:prAtipadika kumBa) puM praTamA eka))"
        )
        .is_err());
        // Two padas are still needed.
        assert!(samasas("(samAsa tatpuruza (:avyaya naY))").is_err());
    }

    #[test]
    fn samasa_kevala_is_a_sandhi_of_its_padas() {
        let s = samasas("(samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka))")
            .expect("ok");
        assert_eq!(s.len(), 1);
        let v = lisp().vyakarana();
        let forms: Vec<_> = v.derive_samasas(&s[0]).iter().map(|p| p.text()).collect();
        assert_eq!(forms, vec!["nEka".to_string()]);
    }

    /// Returns the first vigraha of each step of `input`.
    fn first_vigrahas(input: &str) -> Vec<String> {
        lisp()
            .derive_vigraha_steps(&parse(input).expect("ok"))
            .expect("ok")
            .into_iter()
            .map(|step| step.vigrahas[0].clone())
            .collect()
    }

    const BRAHMA_PRAKRTI: &str =
        "(:samAsa bahuvrIhi (:sup (:prAtipadika brahman) napuMsaka praTamA eka) \
         (:sup (:prAtipadika prakfti) puM praTamA eka))";

    #[test]
    fn a_bahuvrihi_vigraha_agrees_with_the_sup() {
        for (linga, vacana, tail) in [
            ("puM", "eka", "yasya saH"),
            ("puM", "dvi", "yayoH tO"),
            ("puM", "bahu", "yezAm te"),
            ("strI", "eka", "yasyAH sA"),
            ("strI", "dvi", "yayoH te"),
            ("strI", "bahu", "yAsAm tAH"),
            ("napuMsaka", "eka", "yasya ( tad / tat )"),
            ("napuMsaka", "dvi", "yayoH te"),
            ("napuMsaka", "bahu", "yezAm tAni"),
        ] {
            let input = format!("(sup {BRAHMA_PRAKRTI} {linga} praTamA {vacana})");
            assert_eq!(
                first_vigrahas(&input),
                vec![format!("brahma prakftiH {tail}")],
                "{linga} {vacana}"
            );
        }
    }

    #[test]
    fn a_bahuvrihi_vigraha_does_not_follow_the_vibhakti_of_the_sup() {
        let input = format!("(sup {BRAHMA_PRAKRTI} puM tftIyA eka)");
        assert_eq!(first_vigrahas(&input), vec!["brahma prakftiH yasya saH"]);
    }

    #[test]
    fn a_saha_bahuvrihi_vigraha_agrees_with_the_sup() {
        let input = "(sup (:samAsa bahuvrIhi (:avyaya saha) \
                     (:sup (:prAtipadika putra) puM tftIyA eka)) puM praTamA dvi)";
        assert_eq!(first_vigrahas(input), vec!["saha putreRa yO tO"]);
    }

    #[test]
    fn a_vigraha_pada_gives_only_the_vibhakti_under_a_sup() {
        let input = "(sup (:samAsa bahuvrIhi (vigraha-pada yAn) \
                     (:sup (:prAtipadika prApta) napuMsaka praTamA eka) \
                     (:sup (:prAtipadika udaka) napuMsaka praTamA eka)) puM praTamA eka)";
        assert_eq!(first_vigrahas(input), vec!["prAptam udakam yam saH"]);
    }

    #[test]
    fn a_nested_bahuvrihi_vigraha_agrees_with_its_pada() {
        let input = format!(
            "(samAsa tatpuruza (:sup {BRAHMA_PRAKRTI} strI zazWI bahu) \
             (:sup (:prAtipadika Darma) puM praTamA eka))"
        );
        let vigrahas = first_vigrahas(&input);
        assert_eq!(vigrahas[1], "brahma prakftiH yAsAm tAH");
    }

    #[test]
    fn vigraha_steps_of_a_samasa_and_a_sup_of_a_samasa() {
        let eval = |input: &str| {
            let sexp = parse(input).expect("ok");
            lisp().derive_vigraha_steps(&sexp).expect("ok")
        };
        let kevala = "(samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka))";

        let steps = eval(kevala);
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].samasa, vec!["nEka".to_string()]);
        assert_eq!(steps[0].vigrahas, vec!["na ekaH".to_string()]);

        // A sup whose pratipadika is a samasa has the vigraha of that samasa, and a nested samasa
        // has a step of its own.
        let nested = "(sup (:samAsa bahuvrIhi \
                      (:sup (:samAsa kevala (:avyaya na) \
                            (:sup (:prAtipadika eka) puM praTamA eka)) puM praTamA eka) \
                      (:sup (:prAtipadika mAya) puM praTamA eka)) puM caturTI eka)";
        let steps = eval(nested);
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[1].vigrahas, vec!["na ekaH".to_string()]);

        // Anything else has no steps.
        assert!(eval("(sup (:prAtipadika rAma) puM tftIyA eka)").is_empty());
        assert!(eval("(tiN (:DAtu (BU BvAdi)) (la~w kartari Prathama eka))").is_empty());
    }

    #[test]
    fn a_taddhita_or_stri_over_a_samasa_has_the_vigraha_of_the_samasa() {
        let eval = |input: &str| {
            lisp()
                .derive_vigraha_steps(&parse(input).expect("ok"))
                .expect("ok")
        };
        let base = "(:samAsa tatpuruza (:avyaya anu) (:sup (:prAtipadika yoga) puM praTamA eka))";

        // The steps are those of the samasa, with no linga, since the samasa is not the whole word.
        let steps = eval(&format!("(tadDita {} Wak)", base));
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].samasa, vec!["anuyoga".to_string()]);
        assert_eq!(steps[0].vigrahas, vec!["anu yogaH".to_string()]);
        assert_eq!(steps[0].linga, None);

        assert_eq!(eval(&format!("(strI {})", base)), steps);
        assert_eq!(
            eval(&format!("(sup (:tadDitAnta {} Wak) puM praTamA eka)", base)),
            steps
        );
        // A taddhita over a samasa with the anuSatikAdi option has the same vigraha.
        let marked = "(tadDita (:samAsa tatpuruza (:avyaya anu) \
                      (:sup (:prAtipadika yoga) puM praTamA eka) (anuSatikAdi true)) Wak)";
        assert_eq!(eval(marked), steps);

        // A taddhita over a pratipadika that is not a samasa has none.
        assert!(eval("(tadDita (:prAtipadika rAma) aR)").is_empty());
    }

    #[test]
    fn a_vakya_has_the_vigraha_of_the_samasas_of_its_padas() {
        let eval = |input: &str| {
            lisp()
                .derive_vigraha_steps(&parse(input).expect("ok"))
                .expect("ok")
        };
        let nizwa = "(:samAsa karmaDAraya \
               (:sup (:kft (:DAtu (zWA\\ BvAdi) (upasarga ni)) ka) napuMsaka praTamA eka) \
               (:sup (:tadDita (:prAtipadika idam) tva) napuMsaka praTamA eka))";
        let avacchinna = "(:sup (:kft (:DAtu (Ci\\di~^r ruDAdi) (upasarga ava)) kta) \
                          napuMsaka praTamA eka)";
        let steps = eval(&format!(
            "(vAkya (:sup {nizwa} napuMsaka tftIyA eka) {avacchinna})"
        ));
        assert_eq!(steps.len(), 1, "{steps:?}");
        assert_eq!(
            steps[0].samasa,
            vec!["nizWedaMtva".to_string(), "nizWedantva".to_string()]
        );
        // It is the vigraha of the samasa alone.
        assert_eq!(steps, eval(&format!("(sup {nizwa} napuMsaka tftIyA eka)")));

        // A vakya with no samasa has none, and a tiN pada is skipped.
        assert!(eval(&format!("(vAkya {avacchinna} {avacchinna})")).is_empty());
        let tin = "(:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka))";
        assert_eq!(
            eval(&format!(
                "(vAkya (:sup {nizwa} napuMsaka tftIyA eka) {tin})"
            )),
            steps
        );
    }

    #[test]
    fn a_nasal_from_8_4_58_is_not_the_final_n_of_a_pratipadika_in_a_vakya() {
        // `idam` + `tva` gives `idantva` by 8.4.58, which comes after 8.2.7 and 8.3.7. The vakya
        // runs the tripadi again, and must not drop the `n` (8.2.7) or give `ru` (8.3.7).
        let forms = derived_forms(
            "(vAkya (:sup (:samAsa karmaDAraya \
               (:sup (:kft (:DAtu (zWA\\ BvAdi) (upasarga ni)) ka) napuMsaka praTamA eka) \
               (:sup (:tadDita (:prAtipadika idam) tva) napuMsaka praTamA eka)) napuMsaka tftIyA eka) \
             (:sup (:kft (:DAtu (Ci\\di~^r ruDAdi) (upasarga ava)) kta) napuMsaka praTamA eka))",
        );
        let mut forms = forms;
        forms.sort();
        assert_eq!(
            forms,
            vec!["nizWedaMtvenAvacCinnam", "nizWedantvenAvacCinnam"]
        );
    }

    #[test]
    fn an_augment_of_a_pada_final_consonant_ends_the_first_pada_of_a_vakya() {
        // The `wuk` of 8.3.28 belongs to the preceding pada ("pUrvAnta"), so the space comes after
        // it: `sugaRw Sete`, not `sugaR wSe te`.
        let mut forms = derived_forms(
            r"(vAkya (:sup (:prAtipadika sugaR) puM praTamA eka)
                (:tiN (:DAtu (SIN adAdi)) (la~w kartari praTama eka)))",
        );
        forms.sort();
        assert_eq!(
            forms,
            vec![
                "sugaR Sete",
                "sugaRW Cete",
                "sugaRW Sete",
                "sugaRw Cete",
                "sugaRw Sete"
            ]
        );

        // An `nuw` before a vowel (8.3.32) is in the first pada too.
        let forms = derived_forms(
            r"(vAkya (:tiN (:DAtu (BU BvAdi)) (laN kartari praTama bahu))
                (:sup (:prAtipadika indra) puM praTamA eka))",
        );
        assert!(forms.iter().any(|f| f == "aBavann indraH"), "{:?}", forms);
    }

    #[test]
    fn a_final_n_from_8_2_23_is_kept_in_a_vakya() {
        // 8.2.23 gives the `n` of `ASramavAn`, so it is asiddha for 8.2.7.
        let mut forms = derived_forms(
            "(vAkya (:sup (:samAsa bahuvrIhi \
               (:sup (:prAtipadika suzupta) napuMsaka praTamA eka) \
               (:sup (:prAtipadika sTAna) napuMsaka praTamA eka)) puM praTamA eka) \
             (:sup (:tadDita (:prAtipadika ASrama) matu~p) puM praTamA eka))",
        );
        forms.sort();
        // The second has the optional `kap` of 5.4.154.
        assert_eq!(
            forms,
            vec!["suzuptasTAna ASramavAn", "suzuptasTAnaka ASramavAn"]
        );

        // Before `ca`, the `n` is the final `n` of a pada (8.3.7).
        for (stem, expected) in [
            (
                "(:tadDita (:prAtipadika ASrama) matu~p)",
                ["ASramavAMS ca", "ASramavA~S ca"],
            ),
            (
                "(:kft (:DAtu (BU BvAdi)) ktavatu~)",
                ["BUtavAMS ca", "BUtavA~S ca"],
            ),
            (
                r"(:kft (:DAtu (qupa\ca~^z BvAdi)) Satf)",
                ["pacaMS ca", "paca~S ca"],
            ),
        ] {
            let mut forms = derived_forms(&format!(
                "(vAkya (:sup {stem} puM praTamA eka) (:avyaya ca))"
            ));
            forms.sort();
            assert_eq!(forms, expected, "{stem}");
        }
    }

    #[test]
    fn the_final_n_of_a_pada_is_not_made_an_anusvara_in_a_vakya() {
        // 8.3.24 applies only to an `n` that does not end a pada.
        const PASHYAN: &str = r"(:sup (:kft (:DAtu (df\Si~r BvAdi)) Satf~) puM praTamA eka)";

        // 8.4.40, with the optional `tuk` of 8.3.31, then 8.4.63 and 8.4.65.
        let mut forms = derived_forms(&format!(
            r"(vAkya {PASHYAN} (:sup (:kft (:DAtu (Sru\ BvAdi)) Satf~) puM praTamA eka))"
        ));
        forms.sort();
        assert_eq!(
            forms,
            [
                "paSyaY CfRvan",
                "paSyaY SfRvan",
                "paSyaYc CfRvan",
                "paSyaYc SfRvan"
            ]
        );

        for (dhatu, expected) in [
            (r"(qukf\Y tanAdi)", vec!["paSyan karoti", "paSyan kurute"]),
            (r"(ji\ BvAdi)", vec!["paSyaY jayati"]),
            // The optional `Duw` of 8.3.30.
            (r"(za\dx~ BvAdi)", vec!["paSyan sIdati", "paSyant sIdati"]),
        ] {
            let mut forms = derived_forms(&format!(
                "(vAkya {PASHYAN} (:tiN (:DAtu {dhatu}) (la~w kartari praTama eka)))"
            ));
            forms.sort();
            assert_eq!(forms, expected, "{dhatu}");
        }
    }

    #[test]
    fn a_guna_word_takes_luk_of_matup() {
        // 5.2.94.1: the stem agrees with what has the quality, with no trace of the pratyaya.
        for pratyaya in ["matu~p", "ini~", "Wan"] {
            let base =
                format!("(:tadDita (:prAtipadika Sukla) {pratyaya} (arTa guRavacana-matup))");
            for (linga, expected) in [
                ("puM", "SuklaH"),
                ("strI", "SuklA"),
                ("napuMsaka", "Suklam"),
            ] {
                let forms = derived_forms(&format!("(sup {base} {linga} praTamA eka)"));
                assert_eq!(forms, vec![expected], "{pratyaya} {linga}");
            }
        }
    }

    #[test]
    fn a_derived_pada_keeps_its_interior_in_a_vakya() {
        // `kurvanti` has no natva (8.4.2). Its `n` must not be seen as a new `n` that follows `r`.
        let mut forms = derived_forms(
            r"(vAkya (:tiN (:DAtu (qukf\Y tanAdi)) (la~w kartari praTama bahu))
                (:sup (:prAtipadika kamala) napuMsaka praTamA eka))",
        );
        forms.sort();
        assert_eq!(forms, vec!["kurvanti kamalam", "kurvate kamalam"]);

        // The rules for an `n` or `m` before a jhal (8.3.24, 8.4.58) are not run again on the
        // inside of a pada that is finished: the steps of the vakya itself have none of them.
        let count = |input: &str| -> usize {
            let r = lisp().evaluate_str(input).unwrap();
            let mut n = 0;
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        n += ds[0].steps.iter().filter(|s| s.code == "8.3.24").count();
                    }
                }
            }
            n
        };
        let pada = count("(sup (:prAtipadika candra) puM praTamA eka)");
        let vakya = count(
            "(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) \
               (:sup (:prAtipadika candra) puM praTamA eka))",
        );
        assert_eq!(pada, 1);
        assert_eq!(vakya, 0);
    }

    #[test]
    fn a_vigraha_step_has_the_linga_of_its_samasa() {
        let eval = |input: &str| {
            lisp()
                .derive_vigraha_steps(&parse(input).expect("ok"))
                .expect("ok")
        };
        let lingas =
            |input: &str| -> Vec<Option<Linga>> { eval(input).iter().map(|s| s.linga).collect() };

        // The sutras give a dvigu its linga, whatever the expression says.
        assert_eq!(
            lingas(
                "(sup (:samAsa dvigu (:sup (:prAtipadika navan) napuMsaka praTamA bahu) \
                 (:sup (:prAtipadika rAtra) napuMsaka praTamA bahu)) puM praTamA eka)"
            ),
            vec![Some(Linga::Napumsaka)]
        );
        assert_eq!(
            lingas(
                "(sup (:samAsa samAhAradvigu (:sup (:prAtipadika tri) puM praTamA eka) \
                 (:sup (:prAtipadika loka) puM praTamA eka)) napuMsaka praTamA eka)"
            ),
            vec![Some(Linga::Stri)]
        );

        // Another samasa has the linga that it was given with, and so does a nested one.
        assert_eq!(
            lingas(
                "(sup (:samAsa bahuvrIhi \
                 (:sup (:samAsa kevala (:avyaya na) \
                       (:sup (:prAtipadika eka) puM praTamA eka)) strI praTamA eka) \
                 (:sup (:prAtipadika mAya) puM praTamA eka)) napuMsaka praTamA eka)"
            ),
            vec![Some(Linga::Napumsaka), Some(Linga::Stri)]
        );

        // A bare samasa has no linga to give, unless a sutra decides it.
        assert_eq!(
            lingas("(samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka))"),
            vec![None]
        );
        assert_eq!(
            lingas(
                "(samAsa samAhAradvigu (:sup (:prAtipadika tri) puM praTamA eka) \
                 (:sup (:prAtipadika loka) puM praTamA eka))"
            ),
            vec![Some(Linga::Stri)]
        );
    }

    #[test]
    fn evaluation_has_the_vigraha_of_a_samasa() {
        let eval = |input: &str| lisp().evaluate(&parse(input).expect("ok")).expect("ok");

        let e = eval("(samAsa kevala (:avyaya na) (:sup (:prAtipadika eka) puM praTamA eka))");
        assert_eq!(e.vigraha.len(), 1);
        assert_eq!(e.vigraha[0].vigrahas, vec!["na ekaH".to_string()]);

        // Any other expression has none.
        assert!(eval("(sup (:prAtipadika rAma) puM tftIyA eka)")
            .vigraha
            .is_empty());
    }

    #[test]
    fn an_ekadesha_of_the_final_vowel_keeps_the_first_member_from_being_pada_final() {
        // 6.1.87 joins the `a` of `ka` with the `i` of `idam`. The ekAdeza `e` is part of the first
        // member (6.1.85), so 8.2.23 does not drop the `T` of `sT`, and 8.3.65 gives `zW`.
        let forms = derived_forms(
            "(samAsa karmaDAraya \
               (:sup (:kft (:DAtu (zWA\\ BvAdi) (upasarga ni)) ka) napuMsaka praTamA eka) \
               (:sup (:tadDita (:prAtipadika idam) tva) napuMsaka praTamA eka))",
        );
        assert!(forms.contains(&"nizWedantva".to_string()), "{forms:?}");
        assert!(forms.iter().all(|f| !f.starts_with("nire")), "{forms:?}");
    }

    #[test]
    fn a_samasa_in_an_upapada_has_its_vigraha() {
        let expr = r"(kft (:DAtu (janI~\ divAdi)) qa (upapada (:sup (:samAsa tatpuruza
            (:sup (:prAtipadika jagat) napuMsaka zazWI eka)
            (:sup (:prAtipadika Adi) puM praTamA eka)) puM saptamI eka)))";
        let steps = lisp().derive_vigraha_steps(&parse(expr).unwrap()).unwrap();
        // The krdanta comes first, then the samasa in its upapada.
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[1].samasa, vec!["jagadAdi"]);
        assert_eq!(steps[1].vigrahas, vec!["jagataH AdiH"]);

        // The same krdanta as the base of a sup, and as a pada of a vakya.
        let sup = format!(
            "(:sup {} puM praTamA eka)",
            expr.replacen("(kft", "(:kft", 1)
        );
        assert_eq!(
            lisp().derive_vigraha_steps(&parse(&sup).unwrap()).unwrap(),
            steps
        );
        let vakya = format!("(vAkya {})", sup);
        assert_eq!(
            lisp()
                .derive_vigraha_steps(&parse(&vakya).unwrap())
                .unwrap(),
            steps
        );

        // A one-word upapada has no vigraha.
        let simple = r"(kft (:DAtu (janI~\ divAdi)) qa (upapada jagat))";
        assert!(lisp()
            .derive_vigraha_steps(&parse(simple).unwrap())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn an_upapada_that_contains_a_dhatu_does_not_hide_the_dhatu_of_the_krt() {
        // `jagat` is itself a krdanta (an unadi word), so its `jag` is a dhatu before the real one.
        let forms = derived_forms(
            r"(kft (:DAtu (janI~\ divAdi)) qa (upapada (:sup (:samAsa tatpuruza
                (:sup (:kft (:DAtu (ga\mx~ BvAdi)) ati~) napuMsaka zazWI eka)
                (:sup (:prAtipadika Adi) puM praTamA eka)) puM saptamI eka)))",
        );
        assert_eq!(forms, vec!["jagadAdija"]);
    }

    #[test]
    fn a_dhatuja_member_after_a_pradi_may_be_deleted_by_2_2_24_1() {
        // `pra` is a member of its own.
        let forms = derived_forms(
            r"(samAsa bahuvrIhi (:avyaya pra)
                (:sup (:kft (:DAtu (patx~ BvAdi)) kta) puM praTamA bahu)
                (:sup (:prAtipadika parRa) napuMsaka praTamA bahu) (arTa saMjYAyAm))",
        );
        assert_eq!(forms, vec!["praparRa", "prapatitaparRa"]);

        // `pra` is the upasarga of the dhatu.
        let forms = derived_forms(
            r"(samAsa bahuvrIhi
                (:sup (:kft (:DAtu (patx~ BvAdi) (upasarga pra)) kta) puM praTamA bahu)
                (:sup (:prAtipadika parRa) napuMsaka praTamA bahu) (arTa saMjYAyAm))",
        );
        assert_eq!(forms, vec!["praparRa", "prapatitaparRa"]);
    }

    #[test]
    fn an_avyaya_upapada_can_omit_the_sup() {
        let longer =
            derived_forms(r"(kft (:DAtu (qukf\Y tanAdi)) ktvA (upapada (:sup (:avyaya nAnA))))");
        assert_eq!(longer, vec!["nAnAkftya"]);
        let shorter = derived_forms(r"(kft (:DAtu (qukf\Y tanAdi)) ktvA (upapada (:avyaya nAnA)))");
        assert_eq!(shorter, longer);
    }

    #[test]
    fn a_samasa_upapada_gives_the_krt_that_needs_its_vibhakti() {
        // 3.2.97 needs the saptami of the upapada, which comes after the last member of the samasa.
        let forms = derived_forms(
            r"(kft (:DAtu (janI~\ divAdi)) qa (upapada (:sup (:samAsa tatpuruza
                (:sup (:prAtipadika jagat) napuMsaka zazWI eka)
                (:sup (:prAtipadika Adi) puM praTamA eka)) puM saptamI eka)))",
        );
        assert_eq!(forms, vec!["jagadAdija"]);
    }

    #[test]
    fn a_krdanta_with_an_upasarga_is_not_an_ekac_uttarapada_for_8_4_12() {
        // `nizWa` is `ni + sT + a`, with two vowels, so the `n` of `ni` does not get Natva.
        let nizwa = "(:sup (:kft (:DAtu (zWA\\ BvAdi) (upasarga ni)) ka) napuMsaka praTamA eka)";
        let saptami = |first: &str, linga: &str| {
            format!("(samAsa tatpuruza (:sup (:prAtipadika {first}) {linga} saptamI eka) {nizwa})")
        };
        assert_eq!(
            derived_forms(&saptami("vyaktimAtra", "napuMsaka")),
            vec!["vyaktimAtranizWa"]
        );
        assert_eq!(derived_forms(&saptami("grAma", "puM")), vec!["grAmanizWa"]);
        let with_kala = format!(
            "(samAsa karmaDAraya (:sup (:samAsa tatpuruza (:sup (:prAtipadika vyaktimAtra) \
             napuMsaka saptamI eka) {nizwa}) napuMsaka praTamA eka) \
             (:sup (:prAtipadika kAla) napuMsaka praTamA eka))"
        );
        assert_eq!(derived_forms(&with_kala), vec!["vyaktimAtranizWakAla"]);
        // The vigraha has the same compound text.
        let steps = lisp()
            .derive_vigraha_steps(&parse(&saptami("vyaktimAtra", "napuMsaka")).expect("ok"))
            .expect("ok");
        assert_eq!(steps[0].samasa, vec!["vyaktimAtranizWa".to_string()]);
    }

    #[test]
    fn an_upapada_krdanta_is_still_an_ekac_uttarapada_for_8_4_12() {
        // The `mAn` of `harimAn` has the Natva of 8.4.12 (the `ni` rule above does not apply).
        assert_eq!(
            derived_forms("(strI (:kft (:DAtu (ma\\na~\\ divAdi)) kvip (upapada hari)))"),
            vec!["harimARI"]
        );
    }

    #[test]
    fn manyoge_skips_the_at_agama() {
        // 6.4.74 na mANyoge: no `aT` before the ending of luN and laN.
        assert_eq!(
            derived_forms("(tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka))"),
            vec!["aBUt", "aBUd"]
        );
        assert_eq!(
            derived_forms("(tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka) (mANyoge true))"),
            vec!["BUt", "BUd"]
        );
        assert_eq!(
            derived_forms("(tiN (:DAtu (BU BvAdi)) (laN kartari praTama eka) (mANyoge true))"),
            vec!["Bavat", "Bavad"]
        );
        // `false` is the same as no option.
        assert_eq!(
            derived_forms("(tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka) (mANyoge false))"),
            vec!["aBUt", "aBUd"]
        );
        // A lakara with no `aT` is not changed.
        assert_eq!(
            derived_forms("(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka) (mANyoge true))"),
            derived_forms("(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka))")
        );
    }

    #[test]
    fn manyoge_applies_to_a_tinanta_in_a_vakya() {
        let forms = derived_forms(
            "(vAkya (:avyaya mA) (:tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka) (mANyoge true)))",
        );
        assert!(
            forms.iter().any(|f| f.contains("BUt") || f.contains("BUd")),
            "{forms:?}"
        );
        assert!(forms.iter().all(|f| !f.contains("aBU")), "{forms:?}");
    }

    #[test]
    fn manyoge_rejects_bad_options() {
        let err = |input: &str| lisp().evaluate_str(input).map(|_| ()).unwrap_err();
        let base = "(tiN (:DAtu (BU BvAdi)) (lu~N kartari praTama eka)";
        assert!(err(&format!("{base} (mANyoge maybe))")).contains("mANyoge"));
        assert!(err(&format!("{base} (mANyoge))")).contains("mANyoge"));
        assert!(err(&format!("{base} (mANyoge true) (mANyoge false))")).contains("more than once"));
        assert!(err(&format!("{base} (nothing true))")).contains("unknown tiN option"));
    }

    #[test]
    fn an_unadi_krdanta_base_gives_mahan_in_the_sup_the_samasa_and_the_vigraha() {
        // `mahat` is the unadi `ati~` after `maha~`. A plain `(:prAtipadika mahat)` has no `num`.
        let mahat = "(:sup (:kft (:DAtu (maha~ BvAdi)) ati~) puM praTamA eka)";
        assert_eq!(
            derived_forms("(sup (:kft (:DAtu (maha~ BvAdi)) ati~) puM praTamA eka)"),
            vec!["mahAn"]
        );

        // The samasa has `mahA` (6.3.46), and the vigraha has the word `mahAn`.
        let input = format!(
            "(samAsa bahuvrIhi {mahat} \
             (:sup (:kft (:DAtu (svana~ BvAdi)) ap) puM praTamA eka))"
        );
        let forms = derived_forms(&input);
        assert!(forms.contains(&"mahAsvana".to_string()), "{forms:?}");
        let steps = lisp()
            .derive_vigraha_steps(&parse(&input).expect("ok"))
            .expect("ok");
        assert_eq!(
            steps[0].vigrahas,
            vec!["mahAn svanaH yasya saH".to_string()]
        );
    }

    #[test]
    fn saptami_bahuvrihi_deletes_the_krdanta_member_but_keeps_it_in_the_vigraha() {
        // 2.2.24.3: after a saptami first member, the krdanta second member is deleted.
        let input = "(samAsa bahuvrIhi \
                     (:sup (:prAtipadika kaRWa) puM saptamI eka) \
                     (:sup (:kft (:DAtu (zWA\\ BvAdi)) kta) puM praTamA eka) \
                     (:sup (:prAtipadika kAla) puM praTamA eka))";
        let forms = derived_forms(input);
        assert!(forms.contains(&"kaRWekAla".to_string()), "{forms:?}");
        // No form keeps the deleted member.
        assert!(forms.iter().all(|f| !f.contains("sTita")), "{forms:?}");

        // The vigraha has every member.
        let steps = lisp()
            .derive_vigraha_steps(&parse(input).expect("ok"))
            .expect("ok");
        assert_eq!(
            steps[0].vigrahas,
            vec!["kaRWe sTitaH kAlaH yasya saH".to_string()]
        );
    }

    #[test]
    fn vigraha_pada_chooses_the_form_of_yad() {
        let vigraha = |pada: &str, extra: &str| {
            let input = format!(
                "(samAsa bahuvrIhi (:sup (:prAtipadika prApta) napuMsaka praTamA eka) \
                 (:sup (:prAtipadika udaka) napuMsaka praTamA eka) {extra} (vigraha-pada {pada}))"
            );
            let steps = lisp()
                .derive_vigraha_steps(&parse(&input).expect("ok"))
                .expect("ok");
            steps[0].vigrahas.clone()
        };
        // The default is the genitive.
        let input = "(samAsa bahuvrIhi (:sup (:prAtipadika prApta) napuMsaka praTamA eka) \
                     (:sup (:prAtipadika udaka) napuMsaka praTamA eka))";
        let steps = lisp()
            .derive_vigraha_steps(&parse(input).expect("ok"))
            .expect("ok");
        assert_eq!(
            steps[0].vigrahas,
            vec!["prAptam udakam yasya saH".to_string()]
        );

        // A form of yad, or a vibhakti.
        assert_eq!(
            vigraha("yam", ""),
            vec!["prAptam udakam yam saH".to_string()]
        );
        assert_eq!(
            vigraha("dvitIyA", ""),
            vec!["prAptam udakam yam saH".to_string()]
        );
        assert_eq!(
            vigraha("yasmin", ""),
            vec!["prAptam udakam yasmin saH".to_string()]
        );
        assert_eq!(
            vigraha("yena", ""),
            vec!["prAptam udakam yena saH".to_string()]
        );
        // The linga of the form is kept.
        // (Both pausal forms of `yad` and `tad` are given, as in the other vigrahas.)
        assert_eq!(
            vigraha("yat", ""),
            vec!["prAptam udakam ( yad / yat ) ( tad / tat )".to_string()]
        );
        assert_eq!(
            vigraha("yAm", ""),
            vec!["prAptam udakam yAm sA".to_string()]
        );
        // With `strI`, a feminine form is preferred. A vibhakti gives the feminine form.
        assert_eq!(
            vigraha("yasyAm", "(strI true)"),
            vec!["prAptam udakam yasyAm sA".to_string()]
        );
        assert_eq!(
            vigraha("saptamI", "(strI true)"),
            vec!["prAptam udakam yasyAm sA".to_string()]
        );
        // The vacana of the form is kept: yE tE.
        assert_eq!(
            vigraha("yAn", ""),
            vec!["prAptam udakam yAn te".to_string()]
        );

        // Anything else is an error.
        let input = "(samAsa bahuvrIhi (:sup (:prAtipadika prApta) napuMsaka praTamA eka) \
                     (:sup (:prAtipadika udaka) napuMsaka praTamA eka) (vigraha-pada rAma))";
        assert!(parse(input)
            .ok()
            .map(|s| lisp().derive_vigraha_steps(&s))
            .unwrap()
            .is_err());
    }

    #[test]
    fn the_forms_of_a_word_are_written_together_in_the_vigraha() {
        // Each word with several forms is written once, in parentheses, with its forms joined by ` / `.
        let input = "(samAsa bahuvrIhi (vigraha-pada yasmAt) \
            (:sup (:samAsa karmaDAraya (:sup (:prAtipadika sarva) puM praTamA bahu) \
                   (:sup (:prAtipadika yoga) puM praTamA bahu)) puM praTamA bahu) \
            (:sup (:kfdanta (:DAtu (sf\\ BvAdi) (upasarga vi nis)) kta) puM praTamA bahu))";
        let steps = lisp()
            .derive_vigraha_steps(&parse(input).expect("ok"))
            .expect("ok");
        assert_eq!(
            steps[0].vigrahas,
            vec!["sarvayogAH ( viniHsftAH / vinissftAH ) ( yasmAd / yasmAt ) saH".to_string()]
        );
    }

    #[test]
    fn samasa_options_may_come_before_or_between_the_padas() {
        let purva = "(:sup (:prAtipadika prApta) napuMsaka praTamA eka)";
        let uttara = "(:sup (:prAtipadika udaka) napuMsaka praTamA eka)";
        let vigraha = |body: &str| {
            let input = format!("(samAsa bahuvrIhi {body})");
            let sexp = parse(&input).expect("ok");
            let steps = lisp().derive_vigraha_steps(&sexp).expect("ok");
            (samasas(&input).expect("ok"), steps[0].vigrahas.clone())
        };
        let option = "(vigraha-pada yam)";
        let after = vigraha(&format!("{purva} {uttara} {option}"));
        assert_eq!(after.1, vec!["prAptam udakam yam saH".to_string()]);
        assert_eq!(vigraha(&format!("{option} {purva} {uttara}")), after);
        assert_eq!(vigraha(&format!("{purva} {option} {uttara}")), after);

        // The order of the padas is the order they are written in.
        let swapped = vigraha(&format!("{option} {uttara} {purva}"));
        assert_eq!(swapped.1, vec!["udakam prAptam yam saH".to_string()]);
        assert_ne!(swapped.0, after.0);

        // An unknown option is still an error, wherever it is.
        assert!(samasas(&format!("(samAsa bahuvrIhi (bogus x) {purva} {uttara})")).is_err());
        // The padas still need to be two.
        assert!(samasas(&format!("(samAsa bahuvrIhi {option} {purva})")).is_err());
    }

    #[test]
    fn samasa_rejects_bad_input() {
        let rama = "(:sup (:prAtipadika rAma) puM praTamA eka)";
        assert!(samasas(&format!("(samAsa Nope {rama} {rama})")).is_err());
        assert!(samasas(&format!("(samAsa dvandva {rama})")).is_err());
        assert!(samasas(&format!("(samAsa dvandva {rama} {rama} bogus(x))")).is_err());
        assert!(samasas(&format!("(samAsa dvandva {rama} {rama} (strI maybe))")).is_err());
        // A pada needs every slot.
        assert!(samasas(&format!(
            "(samAsa dvandva {rama} (:sup (:prAtipadika kfzRa) puM))"
        ))
        .is_err());
    }

    #[test]
    fn stri_derives() {
        let ps = lisp()
            .eval_stri(&parse("(strI (:prAtipadika nara))").expect("ok"))
            .expect("ok");
        assert_eq!(ps.len(), 1);
        let v = lisp().vyakarana();
        let forms: Vec<_> = v
            .derive_stryantas(&ps[0])
            .iter()
            .map(|p| p.text())
            .collect();
        assert_eq!(forms, vec!["narA".to_string()]);

        assert!(lisp().eval_stri(&parse("(stri)").expect("ok")).is_err());
        assert!(lisp()
            .eval_stri(&parse("(strI nara)").expect("ok"))
            .is_err());
    }

    #[test]
    fn rejects_old_dhatu_heads() {
        assert!(dhatu("(dhatu (BU BvAdi))").is_err());
        assert!(dhatu("(namadhatu (putra kyac))").is_err());
    }

    #[test]
    fn stri_chains_into_sup() {
        let v = lisp().vyakarana();
        let args = lisp()
            .eval_sup(
                &parse("(sup (:strI (:prAtipadika nara)) strI tftIyA eka)").unwrap(),
                false,
            )
            .unwrap();
        assert_eq!(args.len(), 1);
        let texts: Vec<_> = v
            .derive_subantas(&args[0])
            .iter()
            .map(|p| p.text())
            .collect();
        assert_eq!(texts, vec!["narayA"]);
    }

    #[test]
    fn history_shows_the_derivation_of_a_samasa_base() {
        let derivations = |expr: &str| -> Vec<Derivation> {
            let r = lisp().evaluate_str(expr).unwrap();
            let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
                panic!("expected derivations");
            };
            ds.clone()
        };
        let ds = derivations(
            "(sup (:samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
             (:sup (:prAtipadika puruza) puM praTamA eka)) puM praTamA eka)",
        );
        let d = ds
            .iter()
            .find(|d| d.text == "rAjapuruzaH")
            .expect("derived");
        let base = d.bases.first().expect("has a base");
        // The samasa rule is in the base, and the sup of the whole word is after it.
        let codes = |d: &Derivation| d.steps.iter().map(|s| s.code.clone()).collect::<Vec<_>>();
        assert!(
            codes(base).contains(&"2.2.8".to_string()),
            "{:?}",
            codes(base)
        );
        assert_eq!(base.text, "rAjan + puruza");
        assert!(d
            .steps
            .iter()
            .any(|s| s.terms.last().map_or(false, |t| t == "su~")));
        assert!(!codes(d).contains(&"2.2.8".to_string()));

        // A plain samasa has no base.
        let ds = derivations(
            "(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
             (:sup (:prAtipadika puruza) puM praTamA eka))",
        );
        assert!(ds.iter().all(|d| d.bases.is_empty()));
    }

    #[test]
    fn samasa_inside_pratipadika_keeps_its_hiatus() {
        // 8.3.19 leaves `rajaupahita`; sandhi must not run again on the finished word.
        for expr in [
            "(:prAtipadika (samAsa karmaDAraya (:sup (:prAtipadika rajas) puM praTamA eka) \
             (:sup (:prAtipadika upahita) puM praTamA eka)))",
            "(:samAsa karmaDAraya (:sup (:prAtipadika rajas) puM praTamA eka) \
             (:sup (:prAtipadika upahita) puM praTamA eka))",
        ] {
            let r = lisp()
                .evaluate_str(&format!("(sup {expr} puM praTamA eka)"))
                .unwrap();
            let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
                panic!("expected derivations");
            };
            let texts: Vec<_> = ds.iter().map(|d| d.text.as_str()).collect();
            assert_eq!(texts, ["rajaupahitaH"], "{expr}");
        }
    }

    #[test]
    fn samasa_is_a_pratipadika_base() {
        let samasa = "(:samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
                      (:sup (:prAtipadika puruza) puM praTamA eka))";
        // As a base, the samasa takes sup, and tripadi runs once, at the end.
        assert_eq!(
            derived_forms(&format!("(sup {} puM praTamA eka)", samasa)),
            derived_forms(
                "(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
                 (:sup (:prAtipadika puruza) puM praTamA eka))"
            )
            .iter()
            .map(|f| format!("{}H", f))
            .collect::<Vec<_>>()
        );
        // The na-lopa of 8.2.7 still comes before the vowel sandhi (`yogISvara`, not `yogiISvara`).
        assert_eq!(
            derived_forms(
                "(sup (:samAsa tatpuruza (:sup (:prAtipadika yogin) puM zazWI eka) \
                 (:sup (:prAtipadika ISvara) puM praTamA eka)) puM praTamA eka)"
            ),
            vec!["yogISvaraH"]
        );
        // `(:samAsa ...)` also takes the `(strI true)` option and nests in a samasa.
        assert!(derived_forms(&format!("(strI {})", samasa)).contains(&"rAjapuruzA".to_string()));
        assert_eq!(
            derived_forms(&format!(
                "(samAsa tatpuruza (:sup {} puM zazWI eka) (:sup (:prAtipadika putra) puM praTamA eka))",
                samasa
            )),
            vec!["rAjapuruzaputra"]
        );
    }

    #[test]
    fn stri_keeps_a_krdanta_that_gets_no_stri_pratyaya() {
        // `uKAsras` takes no strI-pratyaya (4.1.6.2). Chaining it into `sup` must still give
        // `uKAsrat` (8.2.72), which needs the dhatu `sransu~\\`, not `uKAsraH`.
        let v = lisp().vyakarana();
        let forms = |expr: &str| -> Vec<String> {
            let args = lisp().eval_sup(&parse(expr).unwrap(), false).unwrap();
            let mut out: Vec<String> = args
                .iter()
                .flat_map(|a| v.derive_subantas(a))
                .map(|p| p.text())
                .collect();
            out.sort();
            out.dedup();
            out
        };
        let direct =
            forms("(sup (:kfdanta (:DAtu (sransu~\\ BvAdi)) kvip (upapada uKA)) strI praTamA eka)");
        let chained = forms(
            "(sup (:strI (:kfdanta (:DAtu (sransu~\\ BvAdi)) kvip (upapada uKA))) strI praTamA eka)",
        );
        // 8.4.56 is optional at the end of an utterance.
        assert_eq!(direct, vec!["uKAsrad", "uKAsrat"]);
        assert_eq!(chained, direct);
    }

    #[test]
    fn sup_accepts_numeric_vibhakti() {
        let names = [
            "praTamA", "dvitIyA", "tftIyA", "caturTI", "paYcamI", "zazWI", "saptamI",
        ];
        for (i, name) in names.iter().enumerate() {
            let n = parse(&format!("(sup (:prAtipadika rAma) puM {} eka)", i + 1)).unwrap();
            let m = parse(&format!("(sup (:prAtipadika rAma) puM {} eka)", name)).unwrap();
            let n = lisp().eval_sup(&n, false).unwrap();
            let m = lisp().eval_sup(&m, false).unwrap();
            assert_eq!(n[0].vibhakti(), m[0].vibhakti());
        }
        assert!(lisp()
            .eval_sup(
                &parse("(sup (:prAtipadika rAma) puM 8 eka)").unwrap(),
                false
            )
            .is_err());
        // A number may be followed by a vacana, or stand alone.
        let s = lisp()
            .eval_sup(&parse("(sup (:prAtipadika rAma) puM 3)").unwrap(), false)
            .unwrap();
        assert_eq!(s.len(), 3);
    }

    #[test]
    fn sup_accepts_numeric_vacana() {
        for (n, name, count) in [("1", "eka", 1), ("2", "dvi", 2), ("3", "bahu", 3)] {
            let a = parse(&format!("(sup (:prAtipadika rAma) puM 3 {})", n)).unwrap();
            let b = parse(&format!("(sup (:prAtipadika rAma) puM tftIyA {})", name)).unwrap();
            let a = lisp().eval_sup(&a, false).unwrap();
            let b = lisp().eval_sup(&b, false).unwrap();
            assert_eq!(a.len(), 1, "{}", count);
            assert_eq!(a[0].vibhakti(), b[0].vibhakti());
            assert_eq!(a[0].vacana(), b[0].vacana());
        }
        // A lone number is a vibhakti; a numeric vacana needs a vibhakti before it.
        let s = lisp()
            .eval_sup(&parse("(sup (:prAtipadika rAma) puM 2)").unwrap(), false)
            .unwrap();
        assert_eq!(s.len(), 3);
        // Mixed names and numbers.
        let s = lisp()
            .eval_sup(
                &parse("(sup (:prAtipadika rAma) puM saptamI 3)").unwrap(),
                false,
            )
            .unwrap();
        assert_eq!(
            (s[0].vibhakti(), s[0].vacana()),
            (Vibhakti::Saptami, Vacana::Bahu)
        );
        let s = lisp()
            .eval_sup(
                &parse("(sup (:prAtipadika rAma) puM 7 dvi)").unwrap(),
                false,
            )
            .unwrap();
        assert_eq!(
            (s[0].vibhakti(), s[0].vacana()),
            (Vibhakti::Saptami, Vacana::Dvi)
        );
        // Invalid.
        for bad in ["3 4", "8 1", "eka 3", "3 3 3", "0"] {
            let e = parse(&format!("(sup (:prAtipadika rAma) puM {})", bad)).unwrap();
            assert!(lisp().eval_sup(&e, false).is_err(), "{}", bad);
        }
    }

    #[test]
    fn grid_shapes_follow_the_given_slots() {
        let v = lisp().vyakarana();
        let sup = |s: &str| lisp().eval_sup(&parse(s).unwrap(), false).unwrap();
        let shape = |args: &[Subanta]| {
            let g = Table::from_entries(
                args.iter()
                    .map(|a| {
                        (
                            a.vibhakti().as_str().to_string(),
                            a.vacana().as_str().to_string(),
                            v.derive_subantas(a).iter().map(|p| p.text()).collect(),
                        )
                    })
                    .collect(),
            );
            (g.row_labels.len(), g.col_labels.len())
        };
        assert_eq!(shape(&sup("(sup (:prAtipadika rAma) puM)")), (8, 3));
        assert_eq!(shape(&sup("(sup (:prAtipadika rAma) puM 3)")), (1, 3));
        assert_eq!(shape(&sup("(sup (:prAtipadika rAma) puM dvi)")), (8, 1));
        assert_eq!(sup("(sup (:prAtipadika rAma) puM 3 eka)").len(), 1);
    }

    #[test]
    fn sarvanama_is_detected_by_rule_1_1_27() {
        let v = lisp().vyakarana();
        let is_sarvanama = |text: &str| {
            let args = lisp()
                .eval_sup(
                    &parse(&format!("(sup (:prAtipadika {}) puM praTamA eka)", text)).unwrap(),
                    false,
                )
                .unwrap();
            v.derive_subantas(&args[0])
                .iter()
                .any(|p| p.history().iter().any(|s| s.rule().code() == "1.1.27"))
        };
        assert!(is_sarvanama("tad"));
        assert!(is_sarvanama("yuzmad"));
        assert!(is_sarvanama("asmad"));
        assert!(!is_sarvanama("rAma"));
    }

    #[test]
    fn upadesha_resolution_handles_exact_unknown_and_ambiguous() {
        assert_eq!(
            lisp().resolve_upadesha("jYA\\", Gana::Kryadi).unwrap(),
            "jYA\\"
        );
        assert_eq!(
            lisp().resolve_upadesha("jYA", Gana::Kryadi).unwrap(),
            "jYA\\"
        );
        // Not in the dhatupatha: left alone.
        assert_eq!(lisp().resolve_upadesha("zzq", Gana::Bhvadi).unwrap(), "zzq");

        // Find two upadeshas in one gana that differ only by markers.
        let key = |s: &str| s.replace(['\\', '^', '~'], "");
        let dhatus = lisp().known_dhatus();
        let pair = dhatus.iter().find_map(|(u, g)| {
            dhatus
                .iter()
                .find(|(v, h)| h == g && v != u && key(v) == key(u))
                .map(|_| (key(u), *g))
        });
        if let Some((k, g)) = pair {
            assert!(lisp().resolve_upadesha(&k, g).is_err(), "{}", k);
        }
    }

    /// Runs the `tiN` expansion like `evaluate`, returning the forms of each pada.
    fn forms_by_pada(input: &str) -> Vec<(DhatuPada, Vec<String>)> {
        let v = lisp().vyakarana();
        let sexp = parse(input).unwrap();
        [DhatuPada::Parasmaipada, DhatuPada::Atmanepada]
            .into_iter()
            .map(|pada| {
                let mut forms = Vec::new();
                for args in lisp().eval_tinanta(&sexp, Some(pada)).unwrap() {
                    for p in v.derive_tinantas(&args) {
                        if !forms.contains(&p.text()) {
                            forms.push(p.text());
                        }
                    }
                }
                (pada, forms)
            })
            .collect()
    }

    #[test]
    fn ubhayapadi_dhatu_has_forms_in_both_padas() {
        let r = forms_by_pada("(tiN (:DAtu (ci\\Y svAdi)) (la~w kartari praTama eka))");
        assert_eq!(r[0], (DhatuPada::Parasmaipada, vec!["cinoti".to_string()]));
        assert_eq!(r[1], (DhatuPada::Atmanepada, vec!["cinute".to_string()]));
    }

    #[test]
    fn single_pada_dhatus_have_one_pada() {
        let r = forms_by_pada("(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka))");
        assert_eq!(r[0].1, vec!["Bavati".to_string()]);
        assert!(r[1].1.is_empty());

        let r = forms_by_pada("(tiN (:DAtu (eDa~\\ BvAdi)) (la~w kartari praTama eka))");
        assert!(r[0].1.is_empty());
        assert_eq!(r[1].1, vec!["eDate".to_string()]);
    }

    #[test]
    fn karmani_is_atmanepada() {
        let r = forms_by_pada("(tiN (:DAtu (BU BvAdi)) (la~w karmaRi praTama eka))");
        assert!(r[0].1.is_empty());
        assert_eq!(r[1].1, vec!["BUyate".to_string()]);
    }

    #[test]
    fn pratipadika_can_take_the_text_of_an_expression() {
        let v = lisp().vyakarana();
        let texts = |input: &str| {
            let args = lisp().eval_taddhitanta(&parse(input).unwrap()).unwrap();
            let mut ret: Vec<String> = args
                .iter()
                .flat_map(|a| v.derive_taddhitantas(a))
                .map(|p| p.text())
                .collect();
            ret.sort();
            ret.dedup();
            ret
        };
        let forms = texts("(tadDita (:prAtipadika (kft (:DAtu (dfha~ BvAdi)) kta)) izWan)");
        // The texts of the krdanta (`dfhita`, `dfQa`) are used as plain stems.
        assert_eq!(forms, vec!["dfhitizWa".to_string(), "draQizWa".to_string()]);
        // Errors: an unknown head, and a list that is not an expression.
        assert!(lisp()
            .eval_pratipadika(&parse("(:prAtipadika (foo bar))").unwrap())
            .is_err());
        // Plain text still works.
        assert!(lisp()
            .eval_pratipadika(&parse("(:prAtipadika rAma)").unwrap())
            .is_ok());
    }

    #[test]
    fn tinanta_accepts_numeric_purusha_and_vacana() {
        let by_name = lisp()
            .eval_tinanta(
                &parse("(tiN (:DAtu (BU BvAdi)) (la~w kartari maDyama bahu))").unwrap(),
                None,
            )
            .unwrap();
        let by_number = lisp()
            .eval_tinanta(
                &parse("(tiN (:DAtu (BU BvAdi)) (la~w kartari 2 3))").unwrap(),
                None,
            )
            .unwrap();
        assert_eq!(by_name, by_number);

        // A lone number is a purusha.
        let one = lisp()
            .eval_tinanta(
                &parse("(tiN (:DAtu (BU BvAdi)) (la~w kartari 3))").unwrap(),
                None,
            )
            .unwrap();
        assert_eq!(one.len(), 3);
        assert!(one.iter().all(|a| a.purusha() == Purusha::Uttama));

        // Names and numbers mix; a number after a name is a vacana.
        let mixed = lisp()
            .eval_tinanta(
                &parse("(tiN (:DAtu (BU BvAdi)) (la~w kartari uttama 2))").unwrap(),
                None,
            )
            .unwrap();
        assert_eq!(mixed.len(), 1);
        assert_eq!(mixed[0].vacana(), Vacana::Dvi);

        for bad in ["1 4", "4 1", "dvi 1", "1 2 3", "0"] {
            let e = parse(&format!("(tiN (:DAtu (BU BvAdi)) (la~w kartari {}))", bad)).unwrap();
            assert!(lisp().eval_tinanta(&e, None).is_err(), "{}", bad);
        }
    }

    #[test]
    fn every_form_in_a_table_has_its_derivation() {
        for input in [
            "(sup (:prAtipadika rAma) puM)",
            "(tiN (:DAtu (BU BvAdi)) (la~w kartari))",
        ] {
            let r = lisp().evaluate_str(input).unwrap();
            let SectionBody::Table(t) = &r.blocks[0].sections[0].body else {
                panic!("{input}: expected a table");
            };
            let mut seen = 0;
            for (i, row) in t.cells.iter().enumerate() {
                for (j, forms) in row.iter().enumerate() {
                    let ds = &t.derivations[i][j];
                    assert_eq!(forms.len(), ds.len(), "{input}");
                    for (f, d) in forms.iter().zip(ds) {
                        assert_eq!(f, &d.text, "{input}");
                        assert!(!d.steps.is_empty(), "{input}");
                        seen += 1;
                    }
                }
            }
            assert!(seen > 0, "{input}");
        }
    }

    #[test]
    fn evaluate_returns_a_table_unless_every_slot_is_given() {
        let shape = |input: &str| {
            let r = lisp().evaluate_str(input).unwrap();
            assert_eq!(r.blocks.len(), 1, "{}", input);
            let sections = &r.blocks[0].sections;
            match &sections[0].body {
                SectionBody::Table(t) => (t.row_labels.len(), t.col_labels.len()),
                SectionBody::Derivations(d) => (d.len(), 0),
            }
        };
        assert_eq!(shape("(sup (:prAtipadika rAma) puM)"), (8, 3));
        assert_eq!(shape("(sup (:prAtipadika tad) puM)"), (7, 3));
        assert_eq!(shape("(sup (:prAtipadika rAma) puM 3)"), (1, 3));
        assert_eq!(shape("(sup (:prAtipadika rAma) puM dvi)"), (8, 1));
        assert_eq!(shape("(sup (:prAtipadika rAma) puM 3 eka)"), (1, 0));
        assert_eq!(shape("(tiN (:DAtu (BU BvAdi)) (la~w kartari))"), (3, 3));
        assert_eq!(
            shape("(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama))"),
            (1, 3)
        );
    }

    #[test]
    fn evaluate_splits_tinanta_by_pada() {
        let r = lisp()
            .evaluate_str("(tiN (:DAtu (ci\\Y svAdi)) (la~w kartari))")
            .unwrap();
        let sections = &r.blocks[0].sections;
        assert_eq!(sections.len(), 2);
        assert_eq!(sections[0].heading.as_deref(), Some("parasmEpadam"));
        assert_eq!(sections[1].heading.as_deref(), Some("Atmanepadam"));

        // One pada: no heading.
        let r = lisp()
            .evaluate_str("(tiN (:DAtu (BU BvAdi)) (la~w kartari))")
            .unwrap();
        assert_eq!(r.blocks[0].sections.len(), 1);
        assert_eq!(r.blocks[0].sections[0].heading, None);
    }

    #[test]
    fn evaluate_attaches_the_derivation_of_a_base() {
        let r = lisp()
            .evaluate_str("(tadDita (:prAtipadika (kft (:DAtu (dfha~ BvAdi)) kta)) izWan)")
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let d = ds.iter().find(|d| d.text == "dfhitizWa").expect("derived");
        let base = d.bases.first().expect("has a base");
        assert_eq!(base.text, "dfhita");
        assert!(base.steps.iter().any(|s| s.code == "3.2.102"));
        // Steps carry the source of the rule and which terms changed.
        let step = base.steps.iter().find(|s| s.code == "3.2.102").unwrap();
        assert_eq!(step.source, "ashtadhyayi");
        assert_eq!(step.terms.len(), step.changed.len());
        assert!(step.changed.iter().any(|c| *c));
        assert!(d.steps.iter().any(|s| s.code == "5.3.55"));
        // A plain stem has no base.
        let r = lisp().evaluate_str("(strI (:prAtipadika nara))").unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        assert!(ds.iter().all(|d| d.bases.is_empty()));
    }

    #[test]
    fn upasarga_options_accumulate() {
        let prefixes = |input: &str| {
            let d = dhatu(input).unwrap();
            d.prefixes().to_vec()
        };
        let want = vec!["pra".to_string(), "upa".to_string()];
        assert_eq!(prefixes("(:DAtu (BU BvAdi) (upasarga pra upa))"), want);
        assert_eq!(
            prefixes("(:DAtu (BU BvAdi) (upasarga pra) (upasarga upa))"),
            want
        );
        assert_eq!(
            prefixes("(:nAmaDAtu putra kyac (upasarga pra))"),
            vec!["pra".to_string()]
        );
    }

    /// The samjnas that each term of `input` has at the end of its first derivation.
    fn final_samjnas(input: &str) -> Vec<(String, Vec<&'static str>)> {
        let sexp = parse(input).expect("parses");
        let blocks = lisp().evaluate(&sexp).expect("ok").blocks;
        let SectionBody::Derivations(derivations) = &blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let mut samjnas = std::collections::BTreeMap::new();
        let mut order = Vec::new();
        // A term that is elided is not in later steps, so keep what each position last had.
        for step in derivations[0].steps.iter().filter(|s| !s.is_debug) {
            order = step.terms.clone();
            for (text, s) in step.terms.iter().zip(&step.samjnas) {
                samjnas.insert(text.clone(), s.samjnas.clone());
            }
        }
        order
            .into_iter()
            .map(|t| {
                let s = samjnas[&t].clone();
                (t, s)
            })
            .collect()
    }

    #[test]
    fn the_last_pratyaya_is_not_an_anga() {
        // 1.4.13
        let terms = final_samjnas("(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka))");
        let is_anga: Vec<_> = terms.iter().map(|(_, s)| s.contains(&"aNga")).collect();
        assert_eq!(is_anga, vec![true, true, false], "{terms:?}");
    }

    #[test]
    fn a_last_krt_is_not_an_anga() {
        let sexp = parse(r"(kft (:DAtu (DyE\\ BvAdi) (upasarga pra)) kvip)").expect("parses");
        let blocks = lisp().evaluate(&sexp).expect("ok").blocks;
        let SectionBody::Derivations(derivations) = &blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let step = |code: &str| {
            let found = derivations[0].steps.iter().find(|s| s.code == code);
            found.expect("uses the rule")
        };
        let anga = step("1.4.13");
        assert_eq!(anga.terms, vec!["pra", "DI", "v"]);
        assert!(!anga.samjnas[2].samjnas.contains(&"aNga"), "{anga:?}");
    }

    #[test]
    fn an_elision_is_reported_with_the_text_it_removed() {
        let sexp = parse(r"(kft (:DAtu (DyE\\ BvAdi) (upasarga pra)) kvip)").expect("parses");
        let blocks = lisp().evaluate(&sexp).expect("ok").blocks;
        let SectionBody::Derivations(derivations) = &blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let step = |code: &str| {
            let found = derivations[0].steps.iter().find(|s| s.code == code);
            found.expect("uses the rule")
        };
        let lopa = step("6.1.67");
        let elided: Vec<_> = lopa
            .elided
            .iter()
            .filter_map(|e| Some((e.position, e.samjnas.elided_text.as_deref()?)))
            .collect();
        assert_eq!(elided, vec![(2, "v")]);
    }

    #[test]
    fn a_sup_is_not_an_anga() {
        // The elided sup of `su` in su + DyE + kvip has a pratyaya after it.
        let sexp = parse(r"(sup (:kft (:DAtu (DyE\\ BvAdi)) kvip (upapada su)) strI praTamA eka)")
            .expect("parses");
        let blocks = lisp().evaluate(&sexp).expect("ok").blocks;
        let SectionBody::Derivations(derivations) = &blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let elided_sups: Vec<_> = derivations[0]
            .steps
            .iter()
            .flat_map(|s| &s.elided)
            .filter(|e| e.samjnas.samjnas.contains(&"sup"))
            .collect();
        assert!(!elided_sups.is_empty());
        for e in elided_sups {
            assert!(!e.samjnas.samjnas.contains(&"aNga"), "{e:?}");
        }
    }

    #[test]
    fn a_last_nyap_pratyaya_is_not_an_anga() {
        // Check the 1.4.13 step itself, since 6.1.101 later joins the two terms.
        let sexp = parse("(strI (:prAtipadika aja))").expect("parses");
        let blocks = lisp().evaluate(&sexp).expect("ok").blocks;
        let SectionBody::Derivations(derivations) = &blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let step = derivations[0].steps.iter().find(|s| s.code == "1.4.13");
        let step = step.expect("uses 1.4.13");
        let is_anga: Vec<_> = step
            .samjnas
            .iter()
            .map(|s| s.samjnas.contains(&"aNga"))
            .collect();
        assert_eq!(is_anga, vec![true, false], "{:?}", step.terms);
    }

    #[test]
    fn an_elided_term_that_gains_a_samjna_is_reported() {
        // 1.4.3 puts nadI on the elided kvip of su + DI.
        let sexp = parse(r"(sup (:kft (:DAtu (DyE\ BvAdi)) kvip (upapada su)) strI praTamA eka)")
            .expect("parses");
        let blocks = lisp().evaluate(&sexp).expect("ok").blocks;
        let SectionBody::Derivations(derivations) = &blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let step = derivations
            .iter()
            .flat_map(|d| &d.steps)
            .find(|s| s.code == "1.4.3")
            .expect("uses 1.4.3");
        assert_eq!(step.terms, vec!["su", "DI", "s"]);
        let nadi: Vec<_> = step
            .elided
            .iter()
            .filter(|e| e.samjnas.added.contains(&"nadI"))
            .map(|e| (e.position, e.samjnas.added.clone()))
            .collect();
        assert_eq!(nadi, vec![(2, vec!["nadI"])], "{:?}", step.elided);
        assert_eq!(step.elided.len(), 1, "{:?}", step.elided);
    }

    #[test]
    fn the_su_of_each_prefix_is_removed_by_2_4_82() {
        for (expr, count) in [
            (r"(kft (:DAtu (quDA\Y juhotyAdi) (upasarga pra)) lyuw)", 1),
            (
                r"(tiN (:DAtu (BU BvAdi) (upasarga pra)) (la~w kartari Prathama eka))",
                1,
            ),
            (r"(kft (:DAtu (BU BvAdi) (upasarga sam pra)) lyuw)", 2),
        ] {
            let sexp = parse(expr).expect("parses");
            let blocks = lisp().evaluate(&sexp).expect("ok").blocks;
            let SectionBody::Derivations(derivations) = &blocks[0].sections[0].body else {
                panic!("expected derivations");
            };
            let steps: Vec<_> = derivations[0]
                .steps
                .iter()
                .filter(|s| s.code == "2.4.82")
                .collect();
            assert_eq!(steps.len(), count, "{expr}");
            for step in steps {
                let added_sup = step.elided.iter().any(|e| e.samjnas.added.contains(&"sup"));
                assert!(added_sup, "{expr}: {:?}", step.elided);
            }
        }
    }

    /// Returns, for each term of `step`, whether it has the `aNga` samjna.
    fn anga_marks(step: &Step) -> Vec<bool> {
        step.samjnas
            .iter()
            .map(|s| s.samjnas.contains(&"aNga"))
            .collect()
    }

    const SAMATMAN_CATURTHI: &str = "(sup (:samAsa bahuvrIhi \
        (:sup (:prAtipadika sama) puM praTamA eka) \
        (:sup (:prAtipadika Atman) puM praTamA eka) (arTa saMjYAyAm)) puM caturTI eka)";

    #[test]
    fn a_pratipadika_with_no_pratyaya_after_it_is_not_anga() {
        let word = first_derivation(SAMATMAN_CATURTHI);

        // The base: no pratyaya follows `Atman`, and the sup after `sama` was deleted by luk, so
        // nothing is marked (1.1.63).
        let marks = word.bases[0].steps.iter().filter(|s| s.code == "1.4.13");
        assert_eq!(marks.count(), 0);

        // Once `Ne` is added, `Atman` is the end of the anga.
        let marks: Vec<_> = word.steps.iter().filter(|s| s.code == "1.4.13").collect();
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].terms, ["sama", "Atman", "e"]);
        assert_eq!(anga_marks(marks[0]), [true, true, false]);
    }

    #[test]
    fn a_sanadi_pratyaya_is_an_anga_only_when_a_pratyaya_follows_it() {
        let word = first_derivation(r"(kft (:DAtu (qukf\Y tanAdi) (sanAdi Ric)) lyu~w)");
        let marks: Vec<_> = word.steps.iter().filter(|s| s.code == "1.4.13").collect();
        assert_eq!(marks.len(), 2);
        // In kf + Ric, only kf is an anga.
        assert_eq!(marks[0].terms, ["kf", "i"]);
        assert_eq!(anga_marks(marks[0]), [true, false]);
        // Before lyuw, kAri is the anga.
        assert_eq!(marks[1].terms, ["kAr", "i", "ana"]);
        assert_eq!(anga_marks(marks[1]), [true, true, false]);
    }

    #[test]
    fn rule_3_1_32_makes_each_sanadi_pratyaya_a_dhatu() {
        let word = first_derivation(r"(kft (:DAtu (qukf\Y tanAdi) (sanAdi Ric)) lyu~w)");
        let i = word
            .steps
            .iter()
            .position(|s| s.code == "3.1.32")
            .expect("3.1.32");
        assert_eq!(word.steps[i - 1].code, "3.1.26");
        let step = &word.steps[i];
        assert_eq!(step.terms, ["kf", "Ric"]);
        assert!(step.samjnas[1].added.contains(&"DAtu"));
        // The step before it does not yet show Ric as a dhatu.
        assert!(!word.steps[i - 1].samjnas[1].samjnas.contains(&"DAtu"));

        // One 3.1.32 for each sanadi pratyaya.
        let word = first_derivation(
            "(tiN (:DAtu (BU BvAdi) (sanAdi san Ric)) (la~w kartari praTama eka))",
        );
        let codes: Vec<_> = word.steps.iter().map(|s| s.code.as_str()).collect();
        let after = |code: &str| codes[codes.iter().position(|c| *c == code).unwrap() + 1];
        assert_eq!(codes.iter().filter(|c| **c == "3.1.32").count(), 2);
        assert_eq!(after("3.1.7"), "3.1.32");
        assert_eq!(after("3.1.26"), "3.1.32");
    }

    #[test]
    fn a_samasa_with_only_luk_sups_has_no_new_anga() {
        // BU + ta + [su~] + Atman + [su~]: both sups are deleted by luk (2.4.71), so 1.4.13 is
        // only in the derivation of the krdanta BUta, not in the samasa (1.1.63).
        let word = first_derivation(
            "(samAsa karmaDAraya \
             (:sup (:kft (:DAtu (BU BvAdi)) kta) puM praTamA eka) \
             (:sup (:prAtipadika Atman) puM praTamA eka))",
        );
        let marks: Vec<_> = word.steps.iter().filter(|s| s.code == "1.4.13").collect();
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].terms, ["BU", "ta"]);
        let i_luk = word
            .steps
            .iter()
            .position(|s| s.code == "2.4.71")
            .expect("2.4.71");
        let i_anga = word
            .steps
            .iter()
            .position(|s| s.code == "1.4.13")
            .expect("1.4.13");
        assert!(i_anga < i_luk);
    }

    #[test]
    fn the_anga_of_a_finished_base_is_marked_again_by_the_next_pratyaya() {
        // The base is a finished word, so it does not bring its marks. `Ne` marks it again.
        let word = first_derivation(SAMATMAN_CATURTHI);
        let add_sup = &word.steps[0];
        assert_eq!(add_sup.code, "4.1.2");
        assert_eq!(add_sup.terms, ["sama", "Atman", "Ne"]);
        assert_eq!(anga_marks(add_sup), [false, false, false]);
        let marks = word
            .steps
            .iter()
            .find(|s| s.code == "1.4.13")
            .expect("1.4.13");
        assert_eq!(anga_marks(marks), [true, true, false]);

        // A dhatu in a krdanta base, too.
        let word = first_derivation("(sup (:kfdanta (:DAtu (BU BvAdi)) tavya) puM praTamA eka)");
        let first = word.steps.iter().find(|s| s.code == "4.1.2").expect("sup");
        assert!(anga_marks(first).iter().all(|m| !m), "{:?}", first.terms);
        let marks = word
            .steps
            .iter()
            .find(|s| s.code == "1.4.13")
            .expect("1.4.13");
        assert!(anga_marks(marks)[0], "{:?}", marks.terms);
    }

    #[test]
    fn ru_is_udit_and_loses_its_u_by_1_3_9() {
        let sexp = parse("(sup (:prAtipadika payas) napuMsaka praTamA eka)").expect("parses");
        let blocks = lisp().evaluate(&sexp).expect("ok").blocks;
        let SectionBody::Derivations(derivations) = &blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let steps: Vec<_> = derivations[0]
            .steps
            .iter()
            .filter(|s| !s.is_debug)
            .collect();
        let i = steps.iter().position(|s| s.code == "8.2.66").expect("ru");
        let (mark, lopa) = (steps[i + 1], steps[i + 2]);
        assert_eq!((mark.code.as_str(), lopa.code.as_str()), ("1.3.2", "1.3.9"));
        assert_eq!(mark.terms, steps[i].terms);
        assert_eq!(mark.terms[0], "payaru~");
        assert!(
            mark.samjnas[0].added.contains(&"udit"),
            "{:?}",
            mark.samjnas
        );
        assert_eq!(lopa.terms[0], "payar");
    }

    #[test]
    fn samasa_types_use_slp1_names_only() {
        let rama = "(:sup (:prAtipadika rAma) puM praTamA eka)";
        for name in [
            "tatpuruza",
            "karmaDAraya",
            "avyayIBAva",
            "bahuvrIhi",
            "dvandva",
            "dvigu",
        ] {
            assert!(
                samasas(&format!("(samAsa {name} {rama} {rama})")).is_ok(),
                "{name}"
            );
        }
        for name in [
            "Tatpurusha",
            "tatpurusha",
            "Karmadharaya",
            "Avyayibhava",
            "Bahuvrihi",
            "Dvandva",
            "Dvigu",
            "dviGu",
        ] {
            let e = samasas(&format!("(samAsa {name} {rama} {rama})")).unwrap_err();
            assert!(e.contains("tatpuruza"), "{name}: {e}");
        }
    }

    #[test]
    fn samahara_dvandva_gets_the_samasanta_pratyaya() {
        // 5.4.106 adds `ac` to a samahara dvandva of `vAc` and `tvac`, but not to a plain dvandva.
        let form = |samasa_type: &str| -> Vec<String> {
            samasas(&format!(
                "(samAsa {samasa_type} (:sup (:prAtipadika vAc) puM praTamA eka) \
                 (:sup (:prAtipadika tvac) puM praTamA eka))"
            ))
            .expect("ok")
            .iter()
            .flat_map(|s| Vyakarana::new().derive_samasas(s))
            .map(|p| p.text())
            .collect()
        };
        assert_eq!(form("samAhAradvandva"), ["vAktvaca"]);
        assert_eq!(form("dvandva"), ["vAktvac"]);
    }

    #[test]
    fn samahara_dvigu_is_neuter_and_singular() {
        // 2.4.1 and 2.4.17
        let forms = |samasa_type: &str, uttara: &str, linga: &str, vacana: &str| -> Vec<String> {
            derived_forms(&format!(
                "(sup (:samAsa {samasa_type} (:sup (:prAtipadika paYcan) puM praTamA eka) \
                 (:sup (:prAtipadika {uttara}) puM praTamA eka)) {linga} praTamA {vacana})"
            ))
        };
        // `pAtra` is in the pAtrAdi gana, which keeps the group neuter.
        assert_eq!(
            forms("samAhAradvigu", "pAtra", "napuMsaka", "eka"),
            ["paYcapAtram"]
        );
        // The gender of the group is fixed.
        assert_eq!(
            forms("samAhAradvigu", "pAtra", "puM", "eka"),
            ["paYcapAtram"]
        );
        // A samahara dvigu has no plural.
        assert!(forms("samAhAradvigu", "pAtra", "napuMsaka", "bahu").is_empty());
        // A plain dvigu follows the gender that is asked for.
        assert_eq!(forms("dvigu", "pAtra", "puM", "eka"), ["paYcapAtraH"]);
    }

    #[test]
    fn samahara_dvigu_of_ratra_is_always_neuter() {
        // 4.1.21.2
        let forms = |extra: &str| -> Vec<String> {
            derived_forms(&format!(
                "(sup (:samAsa samAhAradvigu (:sup (:prAtipadika navan) puM praTamA eka) \
                 (:sup (:prAtipadika rAtra) puM praTamA eka){extra}) puM praTamA eka)"
            ))
        };
        assert_eq!(forms(""), ["navarAtram"]);
        assert_eq!(forms(" (strI true)"), ["navarAtram"]);
    }

    #[test]
    fn jhal_before_a_that_merged_into_next_member_is_not_pada_final() {
        // `vfz + a + udara` -> `vfzodara`, not `vfqodara` (8.2.39 must not see `vfz` as a pada).
        let forms = derived_forms(
            "(sup (:samAsa bahuvrIhi (:sup (:kfdanta (:DAtu (vfzu~ BvAdi)) ka) puM praTamA eka) \
             (:sup (:prAtipadika udara) napuMsaka praTamA eka) (arTa saMjYAyAm)) puM caturTI eka)",
        );
        assert_eq!(forms, ["vfzodarAya"]);
    }

    #[test]
    fn natva_in_a_samasa_checks_that_the_whole_uttarapada_is_ekac() {
        // 8.4.12: `nivAsa` and `Ananda` are not ekac, even though `ni` and `A` (an upasarga of
        // the krdanta) are.
        let forms = |purva: &str, upasarga: &str, dhatu: &str, linga: &str| -> Vec<String> {
            derived_forms(&format!(
                "(sup (:samAsa bahuvrIhi (:sup (:prAtipadika {purva}) {linga} praTamA eka) \
                 (:sup (:kfdanta (:DAtu ({dhatu}) (upasarga {upasarga})) GaY) puM praTamA eka) \
                 (arTa saMjYAyAm)) puM caturTI eka)"
            ))
        };
        assert_eq!(forms("SrI", "ni", "va\\sa~ BvAdi", "strI"), ["SrInivAsAya"]);
        assert_eq!(forms("sura", "A", "wunadi~ BvAdi", "puM"), ["surAnandAya"]);
        // An ekac uttarapada still takes natva.
        let agrani = derived_forms(
            "(sup (:samAsa tatpuruza (:sup (:prAtipadika agra) puM zazWI eka) \
             (:sup (:kfdanta (:DAtu (RI\\Y BvAdi)) kvip) puM praTamA eka)) puM praTamA eka)",
        );
        assert_eq!(agrani, ["agraRIH"]);
    }

    #[test]
    fn kvin_word_before_vini_is_not_changed_again_by_8_2_62() {
        // 8.2.30 makes the `j` of `sraj + vin` a `g`, so 8.2.62 must not turn it into `k`.
        let vini = derived_forms(
            "(sup (:tadDitAnta (:kfdanta (:DAtu (sfja~ tudAdi)) kvin) vini) puM caturTI eka)",
        );
        assert_eq!(vini, ["sragviRe"]);
        // On its own, the kvin word still takes 8.2.62.
        let alone = derived_forms("(sup (:kfdanta (:DAtu (sfja~ tudAdi)) kvin) puM praTamA eka)");
        assert_eq!(alone, ["srak", "srag"]);
    }

    #[test]
    fn kvin_word_gets_the_closest_ku_in_8_2_62() {
        // 8.2.39 makes the final sound of `dfS` a `q`. The ku that is closest to it is `g`, and
        // 8.4.56 makes the optional `k`.
        let drk = derived_forms("(sup (:kfdanta (:DAtu (df\\Si~r BvAdi)) kvi~n) strI praTamA eka)");
        assert_eq!(drk, ["dfk", "dfg"]);
        let drk_s =
            derived_forms("(sup (:kfdanta (:DAtu (df\\Si~r BvAdi)) kvi~n) strI saptamI bahu)");
        assert_eq!(drk_s, ["dfkzu"]);
        let drg_bhyam =
            derived_forms("(sup (:kfdanta (:DAtu (df\\Si~r BvAdi)) kvi~n) strI tftIyA dvi)");
        assert_eq!(drg_bhyam, ["dfgByAm"]);
    }

    #[test]
    fn plain_dvigu_of_ratra_is_always_neuter() {
        // 4.1.21.2 applies to any numeral + rAtra, not just samahara dvigu.
        for linga in ["puM", "strI", "napuMsaka"] {
            let forms = derived_forms(&format!(
                "(sup (:samAsa dvigu (:sup (:prAtipadika navan) puM praTamA bahu) \
                 (:sup (:prAtipadika rAtra) puM praTamA eka)) {linga} praTamA eka)"
            ));
            assert_eq!(forms, ["navarAtram"], "{linga}");
        }
    }

    #[test]
    fn samahara_dvigu_that_ends_in_a_is_always_feminine() {
        // 4.1.21 with 4.1.21.1, with or without `(strI true)`.
        let forms = |extra: &str, vacana: &str| -> Vec<String> {
            derived_forms(&format!(
                "(sup (:samAsa samAhAradvigu (:sup (:prAtipadika paYcan) puM praTamA eka) \
                 (:sup (:prAtipadika vawa) puM praTamA eka){extra}) puM caturTI {vacana})"
            ))
        };
        assert_eq!(forms("", "eka"), ["paYcavawyE"]);
        assert_eq!(forms(" (strI true)", "eka"), ["paYcavawyE"]);
        assert!(forms("", "bahu").is_empty());
    }

    #[test]
    fn the_numeral_dvi_is_dual_only() {
        let forms = |linga: &str, vacana: &str| {
            derived_forms(&format!(
                "(sup (:prAtipadika dvi) {linga} praTamA {vacana})"
            ))
        };
        assert_eq!(forms("puM", "dvi"), ["dvO"]);
        assert_eq!(forms("strI", "dvi"), ["dve"]);
        assert!(forms("puM", "eka").is_empty());
        assert!(forms("napuMsaka", "bahu").is_empty());
    }

    #[test]
    fn a_feminine_samasa_that_ends_in_i_has_am_in_the_saptami() {
        // 7.3.116 applies to the samasa's own last stem, not to an earlier member.
        let saptami = derived_forms(
            "(sup (:samAsa samAhAradvigu (:sup (:prAtipadika paYcan) puM praTamA eka) \
             (:sup (:prAtipadika vawa) puM praTamA eka)) strI saptamI eka)",
        );
        assert_eq!(saptami, ["paYcavawyAm"]);
    }

    #[test]
    fn samasa_head_is_spelled_samasa_with_long_a() {
        let args = "tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
                    (:sup (:prAtipadika puruza) puM praTamA eka)";
        assert!(samasas(&format!("(samAsa {args})")).is_ok());
        assert!(samasas(&format!("(:samAsa {args})")).is_ok());
        assert!(samasas(&format!("(samasa {args})")).is_err());
        assert!(samasas(&format!("(:samasa {args})")).is_err());
        let e = lisp()
            .evaluate_str(&format!("(sup (:samasa {args}) puM praTamA eka)"))
            .unwrap_err();
        assert!(e.contains("unknown pratipadika type: `:samasa`"), "{e}");
        // The `strI` command and the `(strI true)` option of a samAsa are spelled alike. The old
        // spelling `stri` is neither.
        assert!(lisp().evaluate_str("(strI (:prAtipadika nara))").is_ok());
        let e = lisp()
            .evaluate_str("(stri (:prAtipadika nara))")
            .unwrap_err();
        assert!(e.contains("unsupported expression type: `stri`"), "{e}");
        assert!(samasas(&format!("(samAsa {args} (strI true))")).is_ok());
        let e = samasas(&format!("(samAsa {args} (stri true))")).unwrap_err();
        assert!(e.contains("unknown samasa option: `stri`"), "{e}");
        let e = lisp()
            .evaluate_str(&format!("(samasa {args})"))
            .unwrap_err();
        assert!(e.contains("unsupported expression type: `samasa`"), "{e}");
    }

    /// Returns the first derivation of the first section of the first block.
    fn first_derivation(input: &str) -> Derivation {
        let r = lisp().evaluate_str(input).unwrap();
        match &r.blocks[0].sections[0].body {
            SectionBody::Derivations(ds) => ds[0].clone(),
            SectionBody::Table(_) => panic!("expected derivations"),
        }
    }

    #[test]
    fn a_derivation_lists_its_dhatu_with_the_artha() {
        let d = first_derivation(
            "(sup (:kfdanta (:DAtu (Ci\\di~^r ruDAdi) (upasarga ud)) ktin) strI praTamA eka)",
        );
        assert_eq!(
            d.dhatus,
            vec![DhatuInfo {
                upadesha: "Ci\\di~^r".to_string(),
                artha: "dvEDIkaraRe".to_string(),
            }]
        );
    }

    #[test]
    fn a_samasa_lists_the_dhatu_of_its_member_once() {
        let d = first_derivation(
            "(samAsa tatpuruza (:avyaya naY) (:sup (:kfdanta (:DAtu (Ci\\di~^r ruDAdi) (upasarga ud)) ktin) strI praTamA eka))",
        );
        // The samasa is one history that starts from the dhatu, so it lists the dhatu itself.
        assert_eq!(d.text, "anucCitti");
        assert!(d.bases.is_empty());
        assert_eq!(d.dhatus.len(), 1);
        assert_eq!(d.dhatus[0].artha, "dvEDIkaraRe");
    }

    #[test]
    fn a_krt_that_is_followed_by_the_samasanta_is_not_an_avyaya() {
        // `Dar + ma` loses the `a` of `ma` before the samasanta `anic`. The word does not end in
        // a krt, so 1.1.39 does not apply.
        let d = first_derivation(
            "(sup (:samAsa bahuvrIhi (:sup (:samAsa tatpuruza (:avyaya naY) (:sup (:kfdanta (:DAtu (Ci\\di~^r ruDAdi) (upasarga ud)) ktin) strI praTamA eka)) strI praTamA eka) (:sup (:kfdanta (:DAtu (Df\\Y BvAdi)) man) puM praTamA eka)) puM praTamA eka)",
        );
        assert_eq!(d.text, "anucCittiDarmA");
        assert!(!d.steps.iter().any(|s| s.code == "1.1.39"));
    }

    /// Returns whether 1.1.43 is in the history of the first derivation of `input`.
    fn has_1_1_43(input: &str) -> bool {
        fn any(d: &Derivation) -> bool {
            d.steps.iter().any(|s| s.code == "1.1.43") || d.bases.iter().any(any)
        }
        any(&first_derivation(input))
    }

    #[test]
    fn a_member_sup_follows_the_linga_of_its_member() {
        // `navan` and `rAtra` are neuter, so the `su~` of `navan` is not a sarvanamasthana.
        assert!(!has_1_1_43(
            "(sup (:samAsa dvigu (:sup (:prAtipadika navan) napuMsaka praTamA bahu) \
             (:sup (:prAtipadika rAtra) napuMsaka praTamA bahu)) napuMsaka praTamA eka)"
        ));
        // A masculine member still gets it, even though the samasa as a whole is not masculine.
        assert!(has_1_1_43(
            "(sup (:samAsa samAhAradvigu (:sup (:prAtipadika tri) puM praTamA eka) \
             (:sup (:prAtipadika loka) puM praTamA eka)) strI praTamA eka)"
        ));
    }

    #[test]
    fn a_samasa_as_a_member_follows_the_linga_that_its_sutras_gave_it() {
        // The inner samahara dvigu is `paYcapAtra` (neuter by 2.4.17, since `pAtra` is in the
        // pAtrAdi gana) or `paYcavawI` (feminine by 4.1.21.1). The expression gives both as
        // masculine, but the linga that the sutras gave decides whether the `su~` of the inner
        // samasa gets 1.1.43.
        fn count_1_1_43(d: &Derivation) -> usize {
            d.steps.iter().filter(|s| s.code == "1.1.43").count()
                + d.bases.iter().map(count_1_1_43).sum::<usize>()
        }
        let count = |uttara: &str| {
            count_1_1_43(&first_derivation(&format!(
                "(sup (:samAsa bahuvrIhi (:sup (:samAsa samAhAradvigu \
                 (:sup (:prAtipadika paYcan) puM praTamA eka) \
                 (:sup (:prAtipadika {uttara}) puM praTamA eka)) puM praTamA eka) \
                 (:sup (:prAtipadika puruza) puM praTamA eka)) puM praTamA eka)"
            )))
        };
        assert_eq!(count("pAtra") + 1, count("vawa"));
    }

    #[test]
    fn an_aadesha_or_agama_term_says_how_it_joins() {
        let joined = |lisp: &str, code: &str| -> Vec<(String, String)> {
            let d = first_derivation(lisp);
            let step = d
                .steps
                .iter()
                .find(|s| s.code == code)
                .expect("has the rule");
            assert_eq!(step.terms.len(), step.joins.len());
            step.terms
                .iter()
                .cloned()
                .zip(step.joins.iter().cloned())
                .filter(|(_, j)| !j.is_empty())
                .collect()
        };
        // 6.4.77 puts `uva~N` beside `BrU`: it joins the term before it.
        let d = joined("(sup (:prAtipadika BrU) puM tftIyA eka)", "6.4.77");
        assert_eq!(d, vec![("uva~N".to_string(), "previous".to_string())]);
        // 6.4.71 puts the wit Agama `aw` before the dhatu: it joins the term after it.
        let d = joined(
            "(tiN (:DAtu (BU BvAdi)) (la~N kartari prathama eka))",
            "6.4.71",
        );
        assert_eq!(d, vec![("aw".to_string(), "next".to_string())]);
        let step = first_derivation("(tiN (:DAtu (BU BvAdi)) (la~N kartari prathama eka))")
            .steps
            .into_iter()
            .find(|s| s.code == "6.4.71")
            .unwrap();
        assert_eq!(step.agama, vec![true, false, false, false]);
        // No other step of an ordinary derivation joins anything.
        let other = first_derivation("(sup (:prAtipadika rAma) puM praTamA eka)");
        assert!(other
            .steps
            .iter()
            .all(|s| s.joins.iter().all(|j| j.is_empty())));
    }

    #[test]
    fn an_agama_does_not_join_once_its_host_is_elided() {
        // 8.2.28 elides `sic`, the host of `iw`. 6.1.101 then puts `I` in the `iw` term and empties
        // `Iw`, the Agama of `ti`. Neither may be shown with a term that was never its host.
        let d = first_derivation("(tiN (:DAtu (hisi~ ruDAdi)) (lu~N kartari prathama eka))");
        let after = d
            .steps
            .iter()
            .position(|s| s.code == "6.1.101")
            .expect("has 6.1.101");
        for step in &d.steps[after..] {
            let joined: Vec<&str> = step
                .terms
                .iter()
                .zip(&step.joins)
                .filter(|(_, j)| !j.is_empty())
                .map(|(t, _)| t.as_str())
                .collect();
            // Only `aw`, whose host is still there.
            assert_eq!(joined, vec!["a"], "{}", step.code);
        }
    }

    #[test]
    fn an_agama_does_not_join_an_abhyasa_that_dvitva_puts_beside_it() {
        // The derivation of `form`.
        let derivation = |lisp_text: &str, form: &str| {
            let r = lisp().evaluate_str(lisp_text).unwrap();
            match &r.blocks[0].sections[0].body {
                SectionBody::Derivations(ds) => ds
                    .iter()
                    .find(|d| d.text == form)
                    .expect("has form")
                    .clone(),
                SectionBody::Table(_) => panic!("expected derivations"),
            }
        };
        // How `agama` joins at the last step of `code`.
        let joins = |d: &Derivation, code: &str, agama: &str| {
            let step = d
                .steps
                .iter()
                .rev()
                .find(|s| s.code == code)
                .expect("has step");
            let i = step
                .terms
                .iter()
                .position(|t| t == agama)
                .expect("has Agama");
            step.joins[i].to_string()
        };

        // A + p + e: dvitva puts `pi` between `A` and its `pu~k`.
        let d = derivation(
            "(tiN (:DAtu (i\\N adAdi) (upasarga aDi) (sanAdi Ric san)) (la~w kartari praTama eka))",
            "aDyApipayizati",
        );
        assert_eq!(joins(&d, "3.1.7", "p"), "previous");
        assert_eq!(joins(&d, "6.1.5", "p"), "");

        // Irzy + i + sa: dvitva puts the abhyasa `si` between `iw` and its `sa`.
        let d = derivation(
            "(tiN (:DAtu (Irzya~ BvAdi) (sanAdi san)) (la~w kartari praTama eka))",
            "Irzyizizati",
        );
        assert_eq!(joins(&d, "7.2.35", "iw"), "next");
        assert_eq!(joins(&d, "1.4.14", "i"), "");
    }

    #[test]
    fn the_saq_of_a_krdanta_of_sah_takes_za() {
        // 8.3.56: `sah` with Ric and kvip after the upapada `turA`.
        let d = first_derivation(
            "(sup (:kft (:DAtu (zaha~\\ BvAdi) (sanAdi Ric)) kvip (upapada turA)) puM praTamA eka)",
        );
        assert!(d.steps.iter().any(|s| s.code == "8.3.56"));
        assert!(d
            .steps
            .last()
            .expect("has steps")
            .terms
            .concat()
            .starts_with("turAzA"));
    }

    #[test]
    fn a_namadhatu_derivation_has_no_artha_to_list() {
        let d = first_derivation("(tiN (:nAmaDAtu putra kyac) (la~w kartari praTama eka))");
        assert!(d.dhatus.iter().all(|x| !x.upadesha.is_empty()));
        assert!(d.dhatus.iter().all(|x| x.artha.is_empty()));
    }

    #[test]
    fn stri_base_is_spelled_stri_with_long_i_and_stri_is_an_alias() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret
        };
        let want = forms("(sup (:strI (:prAtipadika nara)) strI tftIyA eka)");
        assert_eq!(want, vec!["narayA"]);
        assert_eq!(
            forms("(sup (:stri (:prAtipadika nara)) strI tftIyA eka)"),
            want
        );
    }

    #[test]
    fn every_derived_stem_of_a_word_is_attached_as_a_base() {
        let r = lisp()
            .evaluate_str(
                "(sup (:samAsa karmaDAraya \
                 (:sup (:prAtipadika (kft (:DAtu (qukf\\Y tanAdi) (sanAdi Ric)) lyu~w)) puM praTamA eka) \
                 (:sup (:prAtipadika (kft (:DAtu (ra\\nja^~ BvAdi)) asu~n)) puM praTamA eka)) \
                 puM praTamA eka)",
            )
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let d = &ds[0];
        let texts: Vec<_> = d.bases.iter().map(|b| b.text.as_str()).collect();
        assert_eq!(texts, vec!["kAraRa", "rajas"]);
    }

    #[test]
    fn artha_and_lakara_options_are_spelled_with_capitals() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret
        };
        let want = forms("(kft (:DAtu (BU BvAdi)) Satf (lakAra la~w) (arTa Karta))");
        assert!(!want.is_empty());
        assert_eq!(
            forms("(kft (:DAtu (BU BvAdi)) Satf (lakara la~w) (artha Karta))"),
            want
        );
        let want = forms("(tadDita (:prAtipadika upagu) aR (arTa TasyaApatyam))");
        assert!(!want.is_empty());
        assert_eq!(
            forms("(tadDita (:prAtipadika upagu) aR (artha TasyaApatyam))"),
            want
        );
    }

    #[test]
    fn artha_values_are_spelled_as_slp1_labels_and_rust_names_are_aliases() {
        let t = taddhitanta("(tadDita (:prAtipadika upagu) aR (arTa tasya-apatyam))").expect("ok");
        assert_eq!(t.artha(), Some(TaddhitaArtha::TasyaApatyam));
        let k = krdanta("(kft (:DAtu (BU BvAdi)) Satf (arTa kartA))").expect("ok");
        assert_eq!(k.artha(), Some(KrtArtha::Karta));
        // Every label parses to its variant. The Rust name still does too.
        for a in TaddhitaArtha::iter() {
            assert_eq!(parse_taddhita_artha("arTa", taddhita_artha_label(a)), Ok(a));
            assert_eq!(parse_taddhita_artha("arTa", &format!("{:?}", a)), Ok(a));
        }
        for a in KrtArtha::iter() {
            assert_eq!(parse_krt_artha("arTa", krt_artha_label(a)), Ok(a));
            assert_eq!(parse_krt_artha("arTa", &format!("{:?}", a)), Ok(a));
        }
        assert!(parse_taddhita_artha("arTa", "tasya apatyam").is_err());
        let c = completions();
        assert!(c.taddhita_arthas.contains(&"tasya-apatyam".to_string()));
        assert!(!c.taddhita_arthas.contains(&"TasyaApatyam".to_string()));
        assert!(c.krt_arthas.contains(&"kartA".to_string()));
    }

    #[test]
    fn sanadi_option_is_spelled_sanadi_with_long_a() {
        let a = dhatu("(:DAtu (jYA\\ kryAdi) (sanAdi san))").expect("ok");
        let b = dhatu("(:DAtu (jYA\\ kryAdi) (sanadi san))").expect("ok");
        assert_eq!(a, b);
        let e = dhatu("(:DAtu (BU BvAdi) (bogus san))").unwrap_err();
        assert!(
            e.contains("expected sanAdi, upasarga, gati, antargana, arTa or vyatyAsa"),
            "{e}"
        );
    }

    #[test]
    fn a_step_that_elides_a_term_counts_as_changed() {
        let r = lisp()
            .evaluate_str("(kft (:DAtu (BU BvAdi) (upasarga pra)) kvip)")
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let step = |code: &str| {
            ds[0]
                .steps
                .iter()
                .find(|s| s.code == code)
                .expect(code)
                .clone()
        };
        // 6.1.67 elides `v`. The term is not in `terms`, so no flag in `changed` is set.
        let lopa = step("6.1.67");
        assert!(lopa.changed.iter().all(|c| !c), "{:?}", lopa);
        assert!(lopa.any_changed);
        // The step that follows changes nothing.
        assert!(!step("8.4.68").any_changed);
    }

    #[test]
    fn an_accepted_optional_rule_is_marked_as_a_choice() {
        // `ancu~` + kvip: 6.4.30 blocks the n-lopa and changes nothing.
        let r = lisp()
            .evaluate_str("(kft (:DAtu (ancu~ BvAdi)) kvip (upapada go))")
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let blocked = ds
            .iter()
            .find(|d| d.steps.iter().any(|s| s.code == "6.4.30"))
            .expect("a derivation with 6.4.30");
        let step = blocked.steps.iter().find(|s| s.code == "6.4.30").unwrap();
        assert!(!step.any_changed);
        assert!(step.is_choice);
        // An obligatory rule is not a choice.
        let obligatory = blocked.steps.iter().find(|s| s.code == "6.1.67").unwrap();
        assert!(!obligatory.is_choice);
    }

    /// The derivations of `expr`, each with the steps of the rules in `codes`.
    fn pada_steps(expr: &str, codes: &[&str]) -> Vec<(String, Vec<(String, bool, bool)>)> {
        let r = lisp().evaluate_str(expr).unwrap();
        let mut ret = Vec::new();
        for block in &r.blocks {
            for section in &block.sections {
                let SectionBody::Derivations(ds) = &section.body else {
                    continue;
                };
                for d in ds {
                    let steps = d
                        .steps
                        .iter()
                        .filter(|s| codes.contains(&s.code.as_str()))
                        .map(|s| (s.code.clone(), s.any_changed, s.is_choice))
                        .collect();
                    ret.push((d.text.clone(), steps));
                }
            }
        }
        ret
    }

    #[test]
    fn a_rule_that_decides_the_pada_counts_as_a_change() {
        // 1.3.68 only adds the `Atmanepada` tag of the prakriya, but a display that hides steps
        // that change nothing must still show it. It applies without a choice when the caller
        // gives the sense.
        let given = pada_steps(
            r"(tiN (:DAtu (zmi\N BvAdi) (sanAdi Ric) (arTa hetuBaye)) (la~w kartari praTama eka))",
            &["1.3.68"],
        );
        assert_eq!(given.len(), 2);
        for (text, steps) in &given {
            assert_eq!(steps.len(), 1, "{text}");
            assert!(steps[0].1, "{text}: {steps:?}");
            assert!(!steps[0].2, "{text}: {steps:?}");
        }

        // The residual rule 1.3.78 decides the pada as well.
        let general = pada_steps(
            r"(tiN (:DAtu (zmi\N BvAdi) (sanAdi Ric)) (la~w kartari praTama eka))",
            &["1.3.78", "1.3.68", "1.3.74"],
        );
        assert_eq!(general.len(), 4);
        for (text, steps) in &general {
            assert_eq!(steps.len(), 1, "{text}");
            assert!(steps[0].1, "{text}: {steps:?}");
        }
        let texts: Vec<_> = general.iter().map(|(t, _)| t.as_str()).collect();
        assert!(texts.contains(&"smAyayati"));

        // A later step that only repeats the pada does not count.
        let r = lisp()
            .evaluate_str("(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka))")
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let flagged: Vec<_> = ds[0].steps.iter().filter(|s| s.code == "1.3.78").collect();
        assert_eq!(flagged.len(), 1);
        assert!(flagged[0].any_changed);
        assert!(
            !ds[0]
                .steps
                .iter()
                .find(|s| s.code == "8.4.68")
                .unwrap()
                .any_changed
        );
    }

    #[test]
    fn old_option_spellings_are_rejected() {
        // `name(...)` is no longer an option syntax.
        for input in [
            "(:DAtu (BU BvAdi) sanadi(san))",
            "(:DAtu (BU BvAdi) prefixes(pra))",
            "(:DAtu (BU BvAdi) (prefixes pra))",
            "(:DAtu (BU BvAdi) (prefix pra))",
            "(:nAmaDAtu putra kyac (prefix pra))",
        ] {
            assert!(dhatu(input).is_err(), "{}", input);
        }
        let e = dhatu("(:DAtu (BU BvAdi) sanadi(san))").unwrap_err();
        assert!(e.contains("(sanadi VALUE)"), "{}", e);
        assert!(krdanta("(kft (:DAtu (qukf\\Y tanAdi)) Rvul artha(Karta))").is_err());
        assert!(krdanta("(kft (:DAtu (qukf\\Y tanAdi)) Rvul (arTa kartA))").is_ok());
    }

    #[test]
    fn head_aliases_match_the_canonical_heads() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret
        };
        // `kft`/`krt`, `:DAtu`/`:dhatu`
        let want = forms("(kft (:DAtu (BU BvAdi)) tavya)");
        assert!(!want.is_empty());
        assert_eq!(forms("(krt (:dhatu (BU BvAdi)) tavya)"), want);
        // `:kft`, with `:krt`, `:kfdanta` and `:krdanta` as aliases, and `taddhita` for `tadDita`
        let want = forms("(tadDita (:kft (:DAtu (dfha~ BvAdi)) kta) izWan)");
        assert!(!want.is_empty());
        for alias in [":krt", ":kfdanta", ":krdanta"] {
            assert_eq!(
                forms(&format!(
                    "(tadDita ({alias} (:DAtu (dfha~ BvAdi)) kta) izWan)"
                )),
                want,
                "{alias}"
            );
        }
        // `:tadDita`, with `:taddhita` and `:tadDitAnta` as aliases.
        let want = forms("(tadDita (:tadDita (:prAtipadika upagu) aR) tva)");
        assert!(!want.is_empty());
        for alias in [":taddhita", ":tadDitAnta"] {
            assert_eq!(
                forms(&format!("(tadDita ({alias} (:prAtipadika upagu) aR) tva)")),
                want,
                "{alias}"
            );
        }
        // `:taddhitanta` is not a head.
        assert!(lisp()
            .evaluate_str("(tadDita (:taddhitanta (:prAtipadika upagu) aR) tva)")
            .is_err());
        // An alias also works as the head of a nested expression and of a `(:prAtipadika ...)`.
        let want = forms("(tadDita (:prAtipadika (kft (:DAtu (dfha~ BvAdi)) kta)) izWan)");
        assert_eq!(
            forms("(tadDita (:prAtipadika (kft (:DAtu (dfha~ BvAdi)) kta)) izWan)"),
            want
        );
        // `:nAmaDAtu`, with `:namadhatu` and `:nAmaDatu` as aliases.
        let want = forms("(tiN (:nAmaDAtu putra kyac) (la~w kartari praTama eka))");
        assert!(!want.is_empty());
        for alias in [":namadhatu", ":nAmaDatu"] {
            let input = format!("(tiN ({} putra kyac) (la~w kartari praTama eka))", alias);
            assert_eq!(forms(&input), want, "{}", alias);
        }
        // `:dhatu`-headed expressions through `tiN`.
        let r = lisp().evaluate_str("(tiN (:dhatu (BU BvAdi)) (la~w kartari praTama eka))");
        assert!(r.is_ok());
    }

    #[test]
    fn tadita_head_and_pratipadika_spelling() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret
        };
        let want = forms("(tadDita (:prAtipadika upagu) aR (arTa TasyaApatyam))");
        assert!(!want.is_empty());
        // `taddhita` is an alias of `tadDita`.
        assert_eq!(
            forms("(taddhita (:prAtipadika upagu) aR (arTa TasyaApatyam))"),
            want
        );
        // `:pratipadika` is no longer accepted.
        let e = lisp()
            .evaluate_str("(tadDita (:pratipadika upagu) aR)")
            .unwrap_err();
        assert!(e.contains(":prAtipadika"), "{}", e);
        assert!(lisp()
            .evaluate_str("(sup (:pratipadika rAma) puM)")
            .is_err());
    }

    #[test]
    fn non_ascii_text_has_a_readable_error() {
        // U+0952 (anudatta) must be converted to `\` before it gets here.
        let e = lisp()
            .evaluate_str("(tiN (:DAtu (mA\u{952}N juhotyAdi)) (la~w kartari praTama eka))")
            .unwrap_err();
        assert!(e.contains("U+0952"), "{}", e);
        assert!(e.contains("not an ASCII SLP1 character"), "{}", e);
        assert!(!e.contains("ParseError"), "{}", e);

        let e = lisp()
            .evaluate_str("(sup (:prAtipadika r\u{101}ma) puM)")
            .unwrap_err();
        assert!(e.contains("U+0101"), "{}", e);
    }

    #[test]
    fn stri_takes_the_vayasi_prathame_artha() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret.sort();
            ret
        };
        // 4.1.20 with the artha, 4.1.4 and 4.1.20 without it.
        assert_eq!(
            forms("(strI (:prAtipadika kumAra) (arTa vayasi-praTame))"),
            vec!["kumArI"]
        );
        assert_eq!(
            forms("(strI (:prAtipadika kumAra) (artha vayasi-praTame))"),
            vec!["kumArI"]
        );
        assert_eq!(
            forms("(strI (:prAtipadika kumAra))"),
            vec!["kumArA", "kumArI"]
        );
        assert_eq!(forms("(strI (:prAtipadika rAma))"), vec!["rAmA"]);
        // As a base.
        assert_eq!(
            forms("(sup (:strI (:prAtipadika kumAra) (arTa vayasi-praTame)) strI tftIyA eka)"),
            vec!["kumAryA"]
        );
        // Rust names are accepted as aliases, and bad values and options are errors.
        assert_eq!(
            forms("(strI (:prAtipadika kumAra) (arTa VayasiPrathame))"),
            vec!["kumArI"]
        );
        assert!(lisp()
            .evaluate_str("(strI (:prAtipadika kumAra) (arTa bogus))")
            .is_err());
        assert!(lisp()
            .evaluate_str("(strI (:prAtipadika kumAra) (bogus x))")
            .is_err());
        for (a, l) in STRI_ARTHA_LABELS {
            assert_eq!(parse_stri_artha("arTa", l), Ok(*a));
        }
        assert!(completions()
            .stri_arthas
            .contains(&"vayasi-praTame".to_string()));
    }

    #[test]
    fn stri_takes_the_jati_arthas_of_4_1_66() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret.sort();
            ret
        };
        assert_eq!(
            forms("(strI (:prAtipadika kuru) (arTa manuzya-jAtiH))"),
            vec!["kurU"]
        );
        assert_eq!(
            forms("(strI (:prAtipadika alAbu) (arTa aprARi-jAtiH))"),
            vec!["alAbU"]
        );
    }

    #[test]
    fn a_hrasva_from_1_2_47_does_not_take_the_tuk_of_6_1_71() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret.sort();
            ret
        };
        // `BU` is long when the kvip is acted on, so 6.1.71 does not apply. The neuter hrasva
        // (1.2.47) comes later.
        // 6.4.77 then gives `uvaN` to the `Bu` that is still a dhatu, so there is no `num`.
        assert_eq!(
            forms("(sup (:kft (:DAtu (BU BvAdi)) kvip) napuMsaka tftIyA eka)"),
            vec!["BuvA"]
        );
        // A dhatu that is already hrasva takes the tuk.
        assert_eq!(forms("(kft (:DAtu (ji\\ BvAdi)) kvip)"), vec!["jit"]);
    }

    #[test]
    fn samasa_takes_the_samjnayam_artha() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret.sort();
            ret
        };
        let samasa = |option: &str| {
            format!(
                "(samAsa bahuvrIhi (:sup (:prAtipadika padma) napuMsaka praTamA eka) \
                 (:sup (:prAtipadika nABa) puM praTamA eka){})",
                option
            )
        };
        // 5.4.154 makes kap optional, and 5.4.155 blocks it in a name.
        assert_eq!(forms(&samasa("")), vec!["padmanABa", "padmanABaka"]);
        assert_eq!(forms(&samasa(" (arTa saMjYAyAm)")), vec!["padmanABa"]);
        assert_eq!(forms(&samasa(" (artha saMjYAyAm)")), vec!["padmanABa"]);
        // Rust names are accepted as aliases, and bad values are errors.
        assert_eq!(forms(&samasa(" (arTa Samjnayam)")), vec!["padmanABa"]);
        assert!(lisp().evaluate_str(&samasa(" (arTa bogus)")).is_err());
        for (a, l) in SAMASA_ARTHA_LABELS {
            assert_eq!(parse_samasa_artha("arTa", l), Ok(*a));
        }
    }

    #[test]
    fn samasa_takes_the_akrosha_artha() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret.sort();
            ret
        };
        let samasa = |option: &str| {
            format!(
                "(samAsa tatpuruza (:sup (:prAtipadika cOra) puM zazWI eka) \
                 (:sup (:prAtipadika kula) napuMsaka praTamA eka){})",
                option
            )
        };
        // 6.3.21 keeps the sup of the first member only when the samasa is an abuse.
        assert_eq!(forms(&samasa("")), vec!["cOrakula"]);
        assert_eq!(forms(&samasa(" (arTa AkroSa)")), vec!["cOrasyakula"]);
        assert_eq!(forms(&samasa(" (arTa Akrosha)")), vec!["cOrasyakula"]);
        assert!(completions().samasa_arthas.contains(&"AkroSa".to_string()));
    }

    #[test]
    fn an_avyayibhava_does_not_decline() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret.sort();
            ret.dedup();
            ret
        };
        let upa = |vibhakti: &str, vacana: &str| {
            forms(&format!(
                "(sup (:samAsa avyayIBAva (:avyaya upa) \
                 (:sup (:prAtipadika kfzRa) puM praTamA eka)) puM {} {})",
                vibhakti, vacana
            ))
        };
        // 2.4.83: the sup after an a-ending avyayibhava becomes `am`, whatever its vibhakti and
        // vacana.
        for vacana in ["eka", "dvi", "bahu"] {
            assert_eq!(upa("praTamA", vacana), vec!["upakfzRam"]);
            assert_eq!(upa("dvitIyA", vacana), vec!["upakfzRam"]);
            assert_eq!(upa("zazWI", vacana), vec!["upakfzRam"]);
        }
        // 2.4.84: in the tritiya and saptami, the usual ending is also allowed.
        assert_eq!(upa("tftIyA", "eka"), vec!["upakfzRam", "upakfzRena"]);
        assert_eq!(upa("saptamI", "bahu"), vec!["upakfzRam", "upakfzRezu"]);
        // 2.4.83 excludes the pancami, which keeps its ending.
        assert_eq!(upa("paYcamI", "eka"), vec!["upakfzRAd", "upakfzRAt"]);
        // Other avyayibhavas lose their sup (2.4.82), and no later rule restores it.
        for vibhakti in [
            "praTamA", "dvitIyA", "tftIyA", "caturTI", "paYcamI", "zazWI", "saptamI",
        ] {
            for vacana in ["eka", "dvi", "bahu"] {
                let yatha = forms(&format!(
                    "(sup (:samAsa avyayIBAva (:avyaya yaTA) \
                     (:sup (:prAtipadika Sakti) strI praTamA eka)) puM {} {})",
                    vibhakti, vacana
                ));
                assert_eq!(yatha, vec!["yaTASakti"], "{} {}", vibhakti, vacana);
            }
        }
    }

    #[test]
    fn anushatikadi_option_gives_vrddhi_in_the_second_member() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret.sort();
            ret.dedup();
            ret
        };
        let taddhita = |option: &str| {
            format!(
                "(tadDita (:samAsa tatpuruza (:avyaya anu) \
                 (:sup (:prAtipadika yoga) puM praTamA eka){}) Wak)",
                option
            )
        };
        // 7.3.20: the gaNa is an akrti-gaNa, so the caller can mark a word that is not listed.
        assert_eq!(forms(&taddhita("")), vec!["Anuyogika"]);
        assert_eq!(forms(&taddhita(" (anuSatikAdi true)")), vec!["AnuyOgika"]);
        assert_eq!(forms(&taddhita(" (anuSatikAdi false)")), vec!["Anuyogika"]);
        assert!(lisp()
            .evaluate_str(&taddhita(" (anuSatikAdi maybe)"))
            .is_err());
    }

    #[test]
    fn man_after_a_consonant_in_a_previous_term_keeps_its_vowel() {
        // 6.4.137 looks at the whole base: `Sar` + `man` has a consonant before `ma`, so the `a`
        // of `man` is not dropped before a vowel-initial sup.
        let r = lisp()
            .evaluate_str("(sup (:kfdanta (:DAtu (SF kryAdi)) uRAdi:manin) puM caturTI eka)")
            .unwrap();
        let mut forms = Vec::new();
        for block in &r.blocks {
            for section in &block.sections {
                if let SectionBody::Derivations(ds) = &section.body {
                    forms.extend(ds.iter().map(|d| d.text.clone()));
                }
            }
        }
        assert_eq!(forms, vec!["SarmaRe"]);
    }

    #[test]
    fn bhazitapumska_flag_gives_the_pumvat_forms_of_7_1_74() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut forms = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        forms.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            forms
        };
        // Off by default.
        assert_eq!(
            forms("(sup (:prAtipadika BUri) napuMsaka caturTI eka)"),
            vec!["BUriRe"]
        );
        // The flag can follow the linga or the last slot.
        for input in [
            "(sup (:prAtipadika BUri) napuMsaka BAzitapuMska caturTI eka)",
            "(sup (:prAtipadika BUri) napuMsaka caturTI eka BAzitapuMska)",
        ] {
            let mut got = forms(input);
            got.sort();
            assert_eq!(got, vec!["BUraye", "BUriRe"], "{}", input);
        }
        // A nested `:sup` takes it too.
        let r = lisp().evaluate_str(
            "(sup (:samAsa tatpuruza (:sup (:prAtipadika BUri) napuMsaka praTamA eka \
                 BAzitapuMska) (:sup (:prAtipadika vana) napuMsaka praTamA eka)) \
                 napuMsaka caturTI eka)",
        );
        assert!(r.is_ok());
        // An avyaya cannot carry it, and it cannot be repeated.
        assert!(lisp()
            .evaluate_str("(sup (:avyaya ca) BAzitapuMska)")
            .is_err());
        assert!(lisp()
            .evaluate_str("(sup (:prAtipadika BUri) napuMsaka BAzitapuMska BAzitapuMska)")
            .is_err());
    }

    #[test]
    fn a_neuter_div_compound_has_the_same_nominative_and_accusative() {
        // The `su` of the neuter nominative is deleted by luk (7.1.23). 1.1.63 blocks the
        // `diO` of 7.1.84, so the result is vimaladyu, like the accusative.
        let forms = |vibhakti: &str| -> Vec<String> {
            let input = format!(
                "(sup (:samAsa bahuvrIhi (:sup (:prAtipadika vimala) puM praTamA eka) \
                 (:sup (:prAtipadika div) strI praTamA eka) (arTa saMjYAyAm)) \
                 napuMsaka {vibhakti} eka)"
            );
            let r = lisp().evaluate_str(&input).unwrap();
            let mut forms = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        forms.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            forms
        };
        assert_eq!(forms("praTamA"), vec!["vimaladyu"]);
        assert_eq!(forms("dvitIyA"), vec!["vimaladyu"]);
    }

    #[test]
    fn a_sarvadi_word_in_a_bahuvrihi_is_not_a_sarvanama() {
        // 1.1.29 *na bahuvrIhO*: priyaviSvAya (not priyaviSvasmE), maNgalaparAya.
        let forms = |a: &str, b: &str| -> Vec<String> {
            let input = format!(
                "(sup (:samAsa bahuvrIhi (:sup (:prAtipadika {a}) puM praTamA eka) \
                 (:sup (:prAtipadika {b}) puM praTamA eka)) puM caturTI eka)"
            );
            let r = lisp().evaluate_str(&input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret.sort();
            ret
        };
        assert_eq!(
            forms("priya", "viSva"),
            vec!["priyaviSvAya", "priyaviSvakAya"]
        );
        assert_eq!(
            forms("maNgala", "para"),
            vec!["maNgalaparAya", "maNgalaparakAya"]
        );
        // Outside a bahuvrihi, the word is still a sarvanama.
        let r = lisp()
            .evaluate_str("(sup (:prAtipadika viSva) puM caturTI eka)")
            .unwrap();
        let mut plain = Vec::new();
        for block in &r.blocks {
            for section in &block.sections {
                if let SectionBody::Derivations(ds) = &section.body {
                    plain.extend(ds.iter().map(|d| d.text.clone()));
                }
            }
        }
        assert_eq!(plain, vec!["viSvasmE"]);
    }

    #[test]
    fn num_agama_is_not_added_twice_to_a_derived_base() {
        // 7.1.59 ran once for the krdanta and again for the sup, which gave `govinnda`.
        let r = lisp()
            .evaluate_str(
                "(sup (:kfdanta (:DAtu (vi\\dx~^ tudAdi)) Sa (upapada go)) puM caturTI eka)",
            )
            .unwrap();
        let mut forms = Vec::new();
        for block in &r.blocks {
            for section in &block.sections {
                if let SectionBody::Derivations(ds) = &section.body {
                    forms.extend(ds.iter().map(|d| d.text.clone()));
                }
            }
        }
        forms.dedup();
        assert_eq!(forms, vec!["govindAya"]);
    }

    #[test]
    fn nyap_stems_get_the_nyap_rules() {
        let forms = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        ret.extend(ds.iter().map(|d| d.text.clone()));
                    }
                }
            }
            ret
        };
        // Like `nyap("ramA")` and `nyap("strI")` in kaumudi_09.rs.
        assert_eq!(forms("(sup (:nyAp ramA) strI tftIyA eka)"), vec!["ramayA"]);
        assert_eq!(forms("(sup (:nyAp ramA) strI 1 dvi)"), vec!["rame"]);
        assert_eq!(forms("(sup (:nyAp nadI) strI praTamA eka)"), vec!["nadI"]);
        assert_eq!(forms("(sup (:nyAp strI) strI praTamA eka)"), vec!["strI"]);
        // A plain stem is not a nyAp stem, so su is kept (compare `lakzmIH` in kaumudi_09.rs).
        assert_eq!(
            forms("(sup (:prAtipadika nadI) strI praTamA eka)"),
            vec!["nadIH"]
        );
        // It is a pratipadika, so it can be used as a base.
        let r = lisp()
            .evaluate_str("(sup (:nyAp nadI) strI praTamA)")
            .unwrap();
        assert!(r.warnings.is_empty());
        assert!(lisp()
            .evaluate_str("(sup (:nyAp) strI praTamA eka)")
            .is_err());
    }

    #[test]
    fn history_of_a_nested_taddhitanta_includes_its_own_rules() {
        let r = lisp()
            .evaluate_str("(sup (:tadDitAnta (:prAtipadika dfQa) iyasUn) puM 7 1)")
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let d = ds.iter().find(|d| d.text == "draQIyasi").expect("derived");
        let codes: Vec<_> = d.steps.iter().map(|s| s.code.as_str()).collect();
        // The taddhita's rules come first, then the sup's.
        let taddhita = codes.iter().position(|c| *c == "5.3.57").expect("taddhita");
        let sup = codes.iter().position(|c| *c == "4.1.2").expect("sup");
        assert!(taddhita < sup, "{:?}", codes);
        assert!(codes.contains(&"6.4.161"), "{:?}", codes);
    }

    /// Returns the texts of all derivations in `input`, in order.
    fn derived_forms(input: &str) -> Vec<String> {
        let r = lisp().evaluate_str(input).unwrap();
        let mut ret = Vec::new();
        for block in &r.blocks {
            for section in &block.sections {
                if let SectionBody::Derivations(ds) = &section.body {
                    ret.extend(ds.iter().map(|d| d.text.clone()));
                }
            }
        }
        ret
    }

    #[test]
    fn a_krdanta_base_is_derived_before_the_taddhita_that_uses_it() {
        let r = lisp()
            .evaluate_str("(tadDita (:kfdanta (:DAtu (dfha~ BvAdi)) kta) izWan)")
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let d = ds.iter().find(|d| d.text == "dfhitezWa").expect("derived");
        let codes: Vec<_> = d.steps.iter().map(|s| s.code.as_str()).collect();
        let kta = codes.iter().position(|c| *c == "3.2.102").expect("kta");
        let izwan = codes.iter().position(|c| *c == "5.3.55").expect("izWan");
        assert!(kta < izwan, "{:?}", codes);
        // The base is complete before izWan is added: its it-agama is already in place, and
        // tripadi has not run (so dfh has not become dfQ).
        assert_eq!(d.steps[izwan].terms, vec!["dfh", "i", "ta", "izWan"]);
    }

    #[test]
    fn samasa_members_are_derived_in_isolation() {
        // The `a` of the taddhita `aR` in `Opagava` must not trigger vrddhi in `kartf`.
        assert_eq!(
            derived_forms(
                "(samAsa dvandva (:sup (:kfdanta (:DAtu (qukf\\Y tanAdi)) tfc) puM praTamA eka) \
                 (:sup (:tadDitAnta (:prAtipadika upagu) aR) puM praTamA eka))"
            ),
            vec!["kartrOpagava"]
        );
        assert_eq!(
            derived_forms(
                "(samAsa karmaDAraya (:sup (:tadDitAnta (:prAtipadika pawu) izWan) puM praTamA eka) \
                 (:sup (:kfdanta (:DAtu (dfha~ BvAdi)) kta) puM praTamA eka))"
            ),
            vec!["pawizWadfhita", "pawizWadfQa"]
        );
    }

    #[test]
    fn a_derived_base_keeps_its_forms_under_sup() {
        assert_eq!(
            derived_forms("(sup (:kfdanta (:DAtu (qukf\\Y tanAdi)) Satf) puM praTamA eka)"),
            vec!["kurvan"]
        );
        assert_eq!(
            derived_forms("(sup (:tadDitAnta (:prAtipadika yuvan) izWan) puM praTamA eka)"),
            vec!["kanizWaH", "yavizWaH"]
        );
    }

    #[test]
    fn a_stri_base_keeps_the_history_of_the_base_it_was_built_on() {
        let r = lisp()
            .evaluate_str("(sup (:strI (:kfdanta (:DAtu (zwu\\Y BvAdi)) kvasu)) strI praTamA eka)")
            .unwrap();
        let mut found = false;
        for block in &r.blocks {
            for section in &block.sections {
                if let SectionBody::Derivations(ds) = &section.body {
                    for d in ds {
                        let base = d.bases.first().expect("stri base is attached");
                        let codes: Vec<_> = base.steps.iter().map(|s| s.code.as_str()).collect();
                        // The kvasu rules come before the stri rules.
                        let kvasu = codes.iter().position(|c| *c == "3.2.107");
                        let stri = codes
                            .iter()
                            .position(|c| *c == "4.1.6" || c.starts_with("4.1."));
                        assert!(kvasu.is_some(), "{:?}", codes);
                        assert!(kvasu < stri, "{:?}", codes);
                        found = true;
                    }
                }
            }
        }
        assert!(found);
    }

    #[test]
    fn a_namadhatu_takes_its_pratipadika_and_sanadi_without_a_wrapping_list() {
        let want = derived_forms("(tiN (:nAmaDAtu putra kyac) (la~w kartari praTama eka))");
        assert_eq!(want, vec!["putrIyati"]);

        // A pratipadika expression can be the base, with or without a nama-sanadi.
        let forms = derived_forms(
            "(tiN (:nAmaDAtu (:prAtipadika (kft (:DAtu (aSa~ kryAdi)) lyuw)) kyac) \
             (la~w kartari praTama eka))",
        );
        assert!(forms.contains(&"aSanAyati".to_string()), "{:?}", forms);

        // The earlier `(PRATIPADIKA [NAMA_SANADI])` list is not accepted.
        for old in [
            "(tiN (:nAmaDAtu (putra kyac)) (la~w kartari praTama eka))",
            "(tiN (:nAmaDAtu (putra)) (la~w kartari praTama eka))",
        ] {
            let e = lisp().evaluate_str(old).unwrap_err();
            assert!(e.contains("not wrapped in a list"), "{}: {}", old, e);
        }
    }

    #[test]
    fn every_completion_is_accepted_by_the_evaluator() {
        let c = completions();
        assert!(!c.krts.is_empty() && !c.taddhitas.is_empty() && !c.krt_arthas.is_empty());
        for x in &c.krts {
            assert!(parse_krt(x).is_ok(), "krt {}", x);
        }
        for x in &c.taddhitas {
            assert!(parse_enum!(Taddhita, x).is_ok(), "taddhita {}", x);
        }
        for x in &c.lakaras {
            assert!(parse_lakara(x).is_ok(), "lakara {}", x);
        }
        for x in &c.prayogas {
            assert!(parse_prayoga(x).is_ok(), "prayoga {}", x);
        }
        for x in &c.purushas {
            assert!(parse_purusha(x).is_ok(), "purusha {}", x);
        }
        for x in &c.vacanas {
            assert!(parse_vacana(x).is_ok(), "vacana {}", x);
        }
        for x in &c.vibhaktis {
            assert!(parse_vibhakti(x).is_ok(), "vibhakti {}", x);
        }
        for x in &c.lingas {
            assert!(parse_enum!(Linga, x).is_ok(), "linga {}", x);
        }
        for x in &c.ganas {
            assert!(parse_enum!(Gana, x).is_ok(), "gana {}", x);
        }
        for x in &c.antarganas {
            assert!(parse_enum!(Antargana, x).is_ok(), "antargana {}", x);
        }
        for x in &c.sanadis {
            assert!(parse_enum!(Sanadi, x).is_ok(), "sanadi {}", x);
        }
        for x in &c.samasa_types {
            assert!(parse_samasa_type(x).is_ok(), "samasa {}", x);
        }
        for x in &c.krt_arthas {
            assert!(parse_krt_artha("artha", x).is_ok(), "krt artha {}", x);
        }
        for x in &c.taddhita_arthas {
            assert!(
                parse_taddhita_artha("artha", x).is_ok(),
                "taddhita artha {}",
                x
            );
        }
        // The nama-sanadis are exactly what `:nAmaDAtu` accepts.
        for x in &c.nama_sanadis {
            let input = format!("(:nAmaDAtu putra {})", x);
            assert!(
                lisp().eval_namadhatu(&parse(&input).unwrap()).is_ok(),
                "{}",
                input
            );
        }
        assert_eq!(c.nama_sanadis.len(), 4, "{:?}", c.nama_sanadis);
    }

    #[test]
    fn a_stri_pratyaya_is_added_once_to_a_stri_base() {
        let r = lisp()
            .evaluate_str(
                "(sup (:strI (:kfdanta (:DAtu (qupa\\ca~^z BvAdi)) Satf)) strI praTamA eka)",
            )
            .unwrap();
        let mut found = false;
        for block in &r.blocks {
            for section in &block.sections {
                if let SectionBody::Derivations(ds) = &section.body {
                    for d in ds {
                        let base = d.bases.first().expect("stri base is attached");
                        let n = base.steps.iter().filter(|s| s.code == "4.1.6").count();
                        assert_eq!(
                            n,
                            1,
                            "{:?}",
                            base.steps.iter().map(|s| &s.code).collect::<Vec<_>>()
                        );
                        found = true;
                    }
                }
            }
        }
        assert!(found);
        assert_eq!(
            derived_forms(
                "(sup (:strI (:kfdanta (:DAtu (qupa\\ca~^z BvAdi)) Satf)) strI praTamA eka)"
            ),
            vec!["pacantI"]
        );
    }

    #[test]
    fn kvasu_and_kanac_do_not_fork_on_the_dhatus_own_pada() {
        // `zwu\\Y` can take either pada (1.3.72, 1.3.78), but `kvasu` and `kAnac` fix it.
        assert_eq!(
            derived_forms("(sup (:kfdanta (:DAtu (zwu\\Y BvAdi)) kvasu) puM 2 3)"),
            vec!["tuzwuvuzaH"]
        );
        assert_eq!(
            derived_forms("(kft (:DAtu (zwu\\Y BvAdi)) kAnac)"),
            vec!["tuzwuvAna"]
        );
    }

    #[test]
    fn a_base_does_not_take_its_linga_into_a_taddhita() {
        // `ktin` makes a feminine word, but the taddhita `tva` is not feminine.
        assert_eq!(
            derived_forms("(tadDita (:kfdanta (:DAtu (BU BvAdi)) ktin) tva)"),
            vec!["BUtitva"]
        );
    }

    #[test]
    fn a_base_leaves_sandhi_to_the_pratyaya_that_follows() {
        // `ha + at` must not become `h + at` before NIp can add its num (7.1.80).
        let mut forms = derived_forms("(sup (:kfdanta (:DAtu (han adAdi)) Satf) strI praTamA eka)");
        forms.sort();
        assert_eq!(forms, vec!["hantI", "hatI"]);
    }

    #[test]
    fn sutra_6_4_92_does_not_apply_again_once_the_ric_is_deleted() {
        // `jYAp + aka` keeps its vrddhi after 6.4.51; `wAp` must not shorten it again.
        assert_eq!(
            derived_forms("(sup (:kft (:DAtu (jYapa~ curAdi)) Rvu~l) strI praTamA eka)"),
            vec!["jYApikA"]
        );
    }

    #[test]
    fn a_taddhita_stem_without_a_vowel_does_not_panic() {
        // The first vowel of `stry + Wak` is in the taddhita, not the stem (7.3.7).
        let _ = derived_forms("(tadDita (:prAtipadika stry) Wak)");
    }

    #[test]
    fn sutra_8_4_65_does_not_leave_a_stale_index_after_its_deletion() {
        // 8.4.65 deletes the `c` in `Y + c + C`; the loop must then continue from the `C`.
        let mut forms = derived_forms("(sup (:prAtipadika cs) napuMsaka praTamA bahu)");
        forms.sort();
        assert_eq!(forms, vec!["YCi", "YcCi", "YcSi"]);
    }

    #[test]
    fn a_stem_that_becomes_a_nadi_takes_nuw_before_am() {
        // 7.1.54 is checked again once the strI-pratyaya is added (`rAjan` + `NIp`).
        let mut a = derived_forms("(sup (:strI (:prAtipadika rAjan)) strI zazWI bahu)");
        let mut b = derived_forms("(sup (:prAtipadika rAjan) strI zazWI bahu)");
        a.sort();
        b.sort();
        assert_eq!(a, vec!["rAjYInAm"]);
        assert_eq!(a, b);
        // `nuw` is not added twice for a stem that already had it.
        assert_eq!(
            derived_forms("(sup (:prAtipadika kalyARa) strI zazWI bahu)").len(),
            2
        );
    }

    #[test]
    fn a_kvip_stem_is_not_shortened_by_7_3_80_before_a_sit_sup() {
        // 7.3.80 is for a dhatu before a `Sit` pratyaya, not for the sup `Sas`.
        assert_eq!(
            derived_forms("(sup (:kft (:DAtu (pUY kryAdi)) kvip) puM dvitIyA bahu)"),
            vec!["puvaH"]
        );
        assert_eq!(
            derived_forms("(sup (:kft (:DAtu (lUY kryAdi)) kvip) puM tftIyA eka)"),
            vec!["luvA"]
        );
    }

    #[test]
    fn sutra_6_4_98_applies_once_vas_becomes_us() {
        // Without the optional iw-Agama, 6.4.98 cannot apply to `gam + vas`. It can once 6.4.131
        // makes the pratyaya `us`.
        for (dhatu, expected) in [("ga\\mx~ BvAdi", "jagmuzaH"), ("ha\\na~ adAdi", "jaGnuzaH")] {
            let expr = format!("(sup (:kft (:DAtu ({})) kvasu) puM dvitIyA bahu)", dhatu);
            let mut forms = derived_forms(&expr);
            forms.dedup();
            assert_eq!(forms, vec![expected], "{}", dhatu);
        }
    }

    #[test]
    fn sutra_7_2_109_applies_before_the_num_of_a_napumsaka_plural() {
        for vibhakti in ["praTamA", "dvitIyA"] {
            let expr = format!("(sup (:prAtipadika idam) napuMsaka {} bahu)", vibhakti);
            assert_eq!(derived_forms(&expr), vec!["imAni"], "{}", vibhakti);
        }
        assert_eq!(
            derived_forms("(sup (:prAtipadika idam) napuMsaka praTamA dvi)"),
            vec!["ime"]
        );
    }

    #[test]
    fn a_stri_stem_without_a_sup_takes_its_num() {
        // 7.1.81 and 7.1.80 do not need a sup.
        assert_eq!(
            derived_forms("(strI (:kft (:DAtu (ga\\mx~ BvAdi)) Satf~ (lakAra la~w)))"),
            vec!["gacCantI"]
        );
        let mut forms = derived_forms("(strI (:kft (:DAtu (tuda~ tudAdi)) Satf~ (lakAra la~w)))");
        forms.sort();
        assert_eq!(forms, vec!["tudantI", "tudatI"]);
    }

    #[test]
    fn a_base_is_not_changed_again_by_rules_that_already_applied() {
        // 7.3.86 and 6.1.67 apply once, inside the base, not again once `su~` is added.
        assert_eq!(
            derived_forms("(sup (:kfdanta (:DAtu (ci svAdi)) Satf) puM praTamA eka)"),
            vec!["cinvan"]
        );
    }

    #[test]
    fn evaluate_warns_when_nothing_is_derived() {
        let r = lisp()
            .evaluate_str("(kft (:DAtu (kf\\Y tanAdi)) uR)")
            .unwrap();
        assert!(r.blocks.is_empty());
        assert_eq!(r.warnings.len(), 1);
    }

    //Todo(sriramg):  This has to be moved to its own unit-Test in the integration dir
    #[test]
    fn history_marks_where_each_krdanta_fragment_starts_and_ends() {
        let r = lisp()
            .evaluate_str(
                "(samAsa karmaDAraya
                   (:sup (:kfdanta (:DAtu (ma\\na~\\ divAdi)) asu~n) puM praTamA eka)
                   (:sup (:samAsa tatpuruza
                           (:sup (:prAtipadika Atman) puM zazWI eka)
                           (:sup (:kfdanta (:DAtu (vada~ BvAdi)) GaY) puM praTamA eka))
                         puM praTamA eka))",
            )
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let d = &ds[0];
        assert_eq!(d.bases.len(), 1);
        // The breaks are after `man + as`, before `vad` starts, and after `vAd + a`. The first
        // step of the final word follows a base, so it is marked too.
        let starts: Vec<(&str, String)> = d.bases[0]
            .steps
            .iter()
            .enumerate()
            .filter(|(_, s)| s.fragment_start)
            .map(|(i, s)| {
                // The text of the last rule before the break (debug lines are not rules).
                let before = d.bases[0].steps[..i].iter().rev().find(|x| !x.is_debug);
                (
                    s.code.as_str(),
                    before.map(|x| x.terms.join(" + ")).unwrap_or_default(),
                )
            })
            .collect();
        assert_eq!(starts.len(), 3, "{:?}", starts);
        assert_eq!(starts[0].1, "man + as");
        assert_eq!(starts[2].1, "vAd + a");
        // A word with no krdanta or taddhitanta fragment has no breaks.
        let r = lisp().evaluate_str("(samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) (:sup (:prAtipadika puruza) puM praTamA eka))").unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        assert!(ds[0].steps.iter().all(|s| !s.fragment_start));
    }

    #[test]
    fn a_samasa_member_names_itself_before_its_sup() {
        let r = lisp()
            .evaluate_str(
                "(samAsa karmaDAraya
                   (:sup (:samAsa tatpuruza
                           (:sup (:tadDitAnta (:prAtipadika kAraRa) cvi~))
                           (:sup (:kfdanta (:DAtu (BU BvAdi)) kta) puM praTamA eka))
                         puM praTamA eka)
                   (:sup (:samAsa karmaDAraya
                           (:sup (:kfdanta (:DAtu (ma\\na~\\ divAdi)) asu~n) puM praTamA eka)
                           (:sup (:prAtipadika Atman) puM praTamA eka))
                         puM praTamA eka))",
            )
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        let d = &ds[0];
        let named: Vec<(&str, &str)> = d
            .bases
            .iter()
            .chain(std::iter::once(d))
            .flat_map(|x| x.steps.iter())
            .filter_map(|s| s.finished_base.as_deref().map(|t| (s.code.as_str(), t)))
            .collect();
        // The first member names itself before its own sup. The last member is the base that is
        // shown apart, and its text names that table.
        assert!(
            named.contains(&("4.1.2", "kAraRI + BU + ta")),
            "{:?}",
            named
        );
        // Only a samasa names itself: a krdanta or taddhitanta does not.
        let r = lisp()
            .evaluate_str("(kft (:DAtu (BU BvAdi)) tavya)")
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        assert!(ds[0].steps.iter().all(|s| s.finished_base.is_none()));
    }

    #[test]
    #[allow(non_snake_case)]
    fn ktvA_after_a_samasa_member_becomes_lyap() {
        // 7.1.37: the base of the first member is a finished base, so the first term of the
        // prakriya is neither a pratipadika nor an upasarga.
        let r = lisp()
            .evaluate_str(
                "(samAsa tatpuruza (:sup (:tadDitAnta (:kfdanta (:DAtu (qukf\\Y tanAdi) \
                 (sanAdi Ric)) lyu~w) cvi~)) (:sup (:kfdanta (:DAtu (BU BvAdi)) ktvA)))",
            )
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        assert_eq!(ds[0].text, "kAraRIBUya");
        assert!(ds[0].steps.iter().any(|s| s.code == "7.1.37"));
    }

    #[test]
    #[allow(non_snake_case)]
    fn nan_before_a_kArazI_gati_member_keeps_lyap() {
        // The pUrvapada of the ktvA word is kAraRI, a gati, and not naY, so 7.1.37 still gives
        // lyap whether naY joins the finished samasa kAraRIBUya or comes first in a flat samasa.
        let kaarani = "(:tadDitAnta (:kfdanta (:DAtu (qukf\\Y tanAdi) (sanAdi Ric)) lyu~w) cvi~)";
        let bhutva = "(:kfdanta (:DAtu (BU BvAdi)) ktvA)";
        let nested = format!(
            "(samAsa tatpuruza (:sup (:avyaya naY)) (:sup (:samAsa tatpuruza (:sup {kaarani}) \
             (:sup {bhutva})) puM praTamA eka))"
        );
        assert_eq!(derived_forms(&nested), vec!["akAraRIBUya"]);
        let flat =
            format!("(samAsa tatpuruza (:sup (:avyaya naY)) (:sup {kaarani}) (:sup {bhutva}))");
        assert_eq!(derived_forms(&flat), vec!["akAraRIBUya"]);
    }

    #[test]
    #[allow(non_snake_case)]
    fn naY_directly_before_a_ktvA_word_blocks_lyap() {
        // 7.1.37 samAse 'naYpUrve: the Kashika's counter-examples akftvA and ahftvA. A gati or
        // upasarga that comes between keeps its lyap (aprakftya).
        let forms = |dhatu: &str| {
            derived_forms(&format!(
                "(samAsa tatpuruza (:sup (:avyaya naY)) (:sup (:kfdanta (:DAtu {dhatu}) ktvA)))"
            ))
        };
        assert_eq!(forms("(qukf\\Y tanAdi)"), vec!["akftvA"]);
        assert_eq!(forms("(hf\\Y BvAdi)"), vec!["ahftvA"]);
        assert_eq!(forms("(BU BvAdi)"), vec!["aBUtvA"]);
        assert_eq!(forms("(qukf\\Y tanAdi) (upasarga pra)"), vec!["aprakftya"]);
    }

    #[test]
    fn an_avyaya_upapada_compounds_with_a_krdanta_by_2_2_19() {
        // The Kashika's examples on 7.1.37 (nAnAkftya, pArSvataHkftya, dviDAkftya) are samasas of
        // an avyaya and a ktvA word, and so is nAnABUya. 2.2.19 makes them tatpuruza samasas.
        let forms = |avyaya: &str, dhatu: &str| {
            derived_forms(&format!(
                "(samAsa tatpuruza (:sup (:avyaya {avyaya})) \
                 (:sup (:kfdanta (:DAtu {dhatu}) ktvA)))"
            ))
        };
        assert_eq!(forms("nAnA", "(qukf\\Y tanAdi)"), vec!["nAnAkftya"]);
        assert_eq!(
            forms("pArSvataH", "(qukf\\Y tanAdi)"),
            vec!["pArSvataHkftya"]
        );
        assert_eq!(forms("dviDA", "(qukf\\Y tanAdi)"), vec!["dviDAkftya"]);
        assert_eq!(forms("nAnA", "(BU BvAdi)"), vec!["nAnABUya"]);
        let r = lisp()
            .evaluate_str(
                "(samAsa tatpuruza (:sup (:avyaya nAnA)) \
                 (:sup (:kfdanta (:DAtu (BU BvAdi)) ktvA)))",
            )
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        assert!(ds[0].steps.iter().any(|s| s.code == "2.2.19"));
        // naY still takes 2.2.6, and keeps ktvA.
        assert_eq!(
            derived_forms(
                "(samAsa tatpuruza (:sup (:avyaya naY)) (:sup (:kfdanta (:DAtu (BU BvAdi)) ktvA)))"
            ),
            vec!["aBUtvA"]
        );
    }

    #[test]
    fn vakya_derives_a_sentence_from_sup_and_tin_padas() {
        let forms = derived_forms(
            "(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) \
                    (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))",
        );
        // rAmaH + Bavati -> rAmo Bavati (6.1.114).
        assert_eq!(forms, vec!["rAmo Bavati"]);
    }

    #[test]
    fn vakya_applies_sandhi_between_a_subanta_and_a_tinanta() {
        let rama = "(:sup (:prAtipadika rAma) puM praTamA eka)";
        let tin = |dhatu: &str| format!("(:tiN {} (la~w kartari praTama eka))", dhatu);
        let gam = "(:DAtu (ga\\mx~ BvAdi))";
        let a_gam = "(:DAtu (ga\\mx~ BvAdi) (upasarga A))";
        let anu_gam = "(:DAtu (ga\\mx~ BvAdi) (upasarga anu))";

        // 6.1.114: rAmaH gacCati -> rAmo gacCati
        assert_eq!(
            derived_forms(&format!("(vAkya {} {})", rama, tin(gam))),
            vec!["rAmo gacCati"]
        );
        // 8.3.17, 8.3.19: rAmaH Agacchati -> rAma Agacchati
        assert_eq!(
            derived_forms(&format!("(vAkya {} {})", rama, tin(a_gam))),
            vec!["rAma AgacCati"]
        );
        // 6.1.113: rAmaH anugacchati -> rAmo'nugacchati (the avagraha replaces the space)
        assert_eq!(
            derived_forms(&format!("(vAkya {} {})", rama, tin(anu_gam))),
            vec!["rAmo'nugacCati"]
        );
        // 8.2.66: a pada-final `s` before a voiced sound becomes `r`, not a visarga.
        assert_eq!(
            derived_forms(
                "(vAkya (:sup (:prAtipadika dvi) puM zazWI dvi) \
                        (:sup (:kfdanta (:DAtu (ga\\mx~ BvAdi)) SAnac (prayoga karmaRi)) \
                         puM praTamA dvi))"
            ),
            vec!["dvayor gamyamAnO"]
        );
        // A vowel sandhi between padas joins them: 6.1.101, 6.1.87 (no separator).
        let lata = "(:sup (:nyAp latA) strI praTamA eka)";
        assert_eq!(
            derived_forms(&format!(
                "(vAkya {} {})",
                lata,
                tin("(:DAtu (BU BvAdi) (upasarga anu))")
            )),
            vec!["latAnuBavati"]
        );
        assert_eq!(
            derived_forms(&format!(
                "(vAkya {} {})",
                lata, "(:sup (:prAtipadika indra) puM praTamA eka)"
            )),
            vec!["latendraH"]
        );
        assert_eq!(
            derived_forms(&format!(
                "(vAkya {} (:sup (:kfdanta (:DAtu (ga\\mx~ BvAdi) (upasarga A)) SAnac \
                         (prayoga BAve)) napuMsaka praTamA eka))",
                lata
            )),
            vec!["latAgamyamAnam"]
        );
        // The last pada is in pausa (8.3.15).
        assert_eq!(
            derived_forms(&format!("(vAkya {} {})", tin(gam), rama)),
            vec!["gacCati rAmaH"]
        );
    }

    #[test]
    fn vakya_matches_derive_vakyas() {
        let v = lisp().vyakarana();
        let sexp = parse(
            "(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) \
                    (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))",
        )
        .unwrap();
        let combos = lisp().eval_vakya(&sexp).unwrap();
        assert!(!combos.is_empty());
        let mut expected: Vec<String> = combos
            .iter()
            .flat_map(|padas| v.derive_vakyas(padas))
            .map(|p| p.text())
            .collect();
        let actual = derived_forms(
            "(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) \
                    (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))",
        );
        // The lisp output separates the padas with a space.
        let mut actual: Vec<String> = actual.iter().map(|x| x.replace(' ', "")).collect();
        expected.sort();
        actual.sort();
        assert_eq!(actual, expected);
    }

    #[test]
    fn vakya_takes_the_cross_product_of_the_padas() {
        // 3 vacanas of the tiN pada.
        let sexp = parse(
            "(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) \
                    (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama)))",
        )
        .unwrap();
        assert_eq!(lisp().eval_vakya(&sexp).unwrap().len(), 3);
    }

    #[test]
    fn vakya_accepts_an_avyaya_sup() {
        let sexp = parse("(vAkya (:sup (:avyaya iti)) (:sup (:prAtipadika rAma) puM praTamA eka))")
            .unwrap();
        let combos = lisp().eval_vakya(&sexp).unwrap();
        assert_eq!(combos.len(), 1);
        assert_eq!(combos[0].len(), 2);
    }

    #[test]
    fn vakya_uses_every_form_of_a_pada() {
        // `yakft` has two forms in the tftIyA, so the sentence has two forms too.
        let mut forms = derived_forms(
            "(vAkya (:sup (:prAtipadika yakft) napuMsaka tftIyA eka) \
                    (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))",
        );
        forms.sort();
        assert_eq!(forms, vec!["yakftA Bavati", "yaknA Bavati"]);
    }

    #[test]
    fn vakya_shows_the_derivation_of_each_pada() {
        let r = lisp()
            .evaluate_str(
                "(vAkya (:sup (:prAtipadika rAma) puM praTamA eka) \
                        (:tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka)))",
            )
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        assert_eq!(ds.len(), 1);
        // One base per pada, in order: the subanta, then the tinanta.
        let bases: Vec<&str> = ds[0].bases.iter().map(|b| b.text.as_str()).collect();
        assert_eq!(bases, vec!["rAmas", "Bavati"]);
        assert!(ds[0].bases[0].steps.iter().any(|s| s.code == "4.1.2"));
        // The sentence's own steps are those that join the padas.
        assert!(ds[0].steps.iter().any(|s| s.code == "6.1.114"));
    }

    #[test]
    fn vakya_does_not_change_a_finished_pada() {
        // 7.3.102 must not run again on `vana + m` (the pada is already complete).
        assert_eq!(
            derived_forms(
                "(vAkya (:sup (:prAtipadika vana) napuMsaka praTamA eka) \
                        (:sup (:prAtipadika udaka) napuMsaka praTamA eka))"
            ),
            vec!["vanam udakam"]
        );
        // The vakya steps are only the sandhi steps: no angasya rule of a pada runs again.
        let r = lisp()
            .evaluate_str(
                "(vAkya (:sup (:prAtipadika vana) napuMsaka praTamA eka) \
                        (:sup (:prAtipadika udaka) napuMsaka praTamA eka))",
            )
            .unwrap();
        let SectionBody::Derivations(ds) = &r.blocks[0].sections[0].body else {
            panic!("expected derivations");
        };
        assert!(!ds[0].steps.iter().any(|s| s.code == "7.3.102"));
    }

    #[test]
    fn vakya_has_the_optional_lopa_of_shakalya() {
        // 6.1.78, then the optional 8.3.19: vane udakam -> vanay udakam -> vana udakam.
        let mut forms = derived_forms(
            "(vAkya (:sup (:prAtipadika vana) napuMsaka saptamI eka) \
                    (:sup (:prAtipadika udaka) napuMsaka praTamA eka))",
        );
        forms.sort();
        assert_eq!(forms, vec!["vana udakam", "vanayudakam"]);
    }

    #[test]
    fn vakya_has_no_shatva_across_a_pada_boundary() {
        // The `s` of `asmin` follows `a` in its own pada, so the `e` of `guRe` is not the nimitta
        // of 8.3.59. (After 6.1.109 drops the `a`, `e` is the sound before the `s`.)
        let forms = derived_forms(
            "(vAkya (:sup (:prAtipadika guRa) puM saptamI eka) \
                    (:sup (:prAtipadika idam) puM saptamI eka))",
        );
        assert_eq!(forms, vec!["guRe'smin"]);
    }

    #[test]
    fn vakya_has_purvarupa_of_e_and_o_before_a() {
        // 6.1.109: an avagraha replaces the `a`.
        let forms = derived_forms(
            "(vAkya (:sup (:prAtipadika hari) puM samboDanam eka) (:sup (:avyaya atra)))",
        );
        assert_eq!(forms, vec!["hare'tra"]);
        let forms = derived_forms(
            "(vAkya (:sup (:prAtipadika viSRu) puM samboDanam eka) (:sup (:avyaya atra)))",
        );
        assert_eq!(forms, vec!["viSRo'tra"]);
        let forms = derived_forms(
            "(vAkya (:sup (:kfdanta (:DAtu (quDA\\Y juhotyAdi) (upasarga ni)) ki) puM caturTI eka) \
                    (:sup (:samAsa tatpuruza (:sup (:avyaya naY)) \
                           (:sup (:kfdanta (:DAtu (i\\R adAdi) (upasarga vi)) ac) puM praTamA eka)) \
                          puM caturTI eka))",
        );
        assert_eq!(forms, vec!["niDaye'vyayAya"]);
    }

    #[test]
    fn vakya_rejects_bad_input() {
        let eval = |s: &str| lisp().eval_vakya(&parse(s).unwrap());
        // Too few padas.
        assert!(eval("(vAkya (:sup (:prAtipadika rAma) puM praTamA eka))").is_err());
        // Padas must be lists with a known head.
        assert!(eval("(vAkya rAma gacCati)").is_err());
        assert!(eval("(vAkya (:kft x) (:sup (:prAtipadika rAma) puM praTamA eka))").is_err());
        // A `:sup` pada needs every slot.
        assert!(eval(
            "(vAkya (:sup (:prAtipadika rAma) puM) (:sup (:prAtipadika rAma) puM praTamA eka))"
        )
        .is_err());
    }

    #[test]
    fn dhatu_option_artha() {
        let sorted = |s: &str| {
            let mut forms = derived_forms(s);
            forms.sort();
            forms
        };
        assert_eq!(
            sorted("(kft (:DAtu (YiBI\\ juhotyAdi) (sanAdi Ric) (arTa hetuBaye)) kta)"),
            vec!["BApita", "BIzita"]
        );
        assert_eq!(
            sorted("(kft (:DAtu (YiBI\\ juhotyAdi) (sanAdi Ric)) kta)"),
            vec!["BAyita"]
        );
        // The Rust name is an alias.
        let a = dhatu("(:DAtu (YiBI\\ juhotyAdi) (arTa hetuBaye))").expect("ok");
        let b = dhatu("(:DAtu (YiBI\\ juhotyAdi) (arTa Hetubhaya))").expect("ok");
        assert_eq!(a, b);
        // The option takes exactly one known value, and a nAmaDAtu cannot have it.
        assert!(dhatu("(:DAtu (YiBI\\ juhotyAdi) (arTa))").is_err());
        assert!(dhatu("(:DAtu (YiBI\\ juhotyAdi) (arTa bogus))").is_err());
        assert!(lisp()
            .eval_namadhatu(&parse("(:nAmaDAtu (:prAtipadika putra) (arTa hetuBaye))").unwrap())
            .is_err());
    }

    #[ignore]
    #[test]
    fn evaluate_test_expression() {
        let mut forms =
            derived_forms("(tadDita (:prAtipadika (krt (:DAtu (zU tudAdi) (upasarga ud)) kvip)) kan (arTa unmanAH)) ");
        forms.sort();
        assert_eq!(forms, vec!["utsuka"]);
    }

    #[test]
    fn a_nistha_in_the_upapada_gets_na_from_8_2_42() {
        // The dhatu of the upapada (Cid + kta) is not the last dhatu of the prakriya. The `ta` of
        // its kta still becomes `na`: avacCinna + BU -> avacCinnaBU.
        let forms = derived_forms(
            r"(kft (:DAtu (BU BvAdi)) kvip
                (upapada (:sup (:kft (:DAtu (Ci\di~^r ruDAdi) (upasarga ava)) kta)
                               napuMsaka praTamA eka)))",
        );
        assert_eq!(forms, vec!["avacCinnaBU"]);
    }

    #[test]
    #[allow(non_snake_case)]
    fn a_strI_after_iyasun_shows_the_exception_to_1_2_48() {
        let steps = pada_steps(
            r"(samAsa bahuvrIhi
                (:sup (:prAtipadika bahu) strI praTamA bahu)
                (:sup (:strI (:tadDita (:prAtipadika praSasya) Iyasu~n)) strI praTamA bahu))",
            &["1.2.48", "1.2.48.1"],
        );
        assert_eq!(steps.len(), 2);
        for (text, steps) in steps {
            let codes: Vec<_> = steps.iter().map(|s| s.0.as_str()).collect();
            assert_eq!(codes, vec!["1.2.48.1"], "{text}");
        }
    }

    #[test]
    #[allow(non_snake_case)]
    fn a_strI_at_the_end_of_a_bahuvrihi_is_shortened_by_1_2_48() {
        // Without `kap` the wAp is shortened (bahukumAra). With `kap`, the samasa ends in `ka`, and
        // 1.2.48 does not apply (bahukumArAka).
        let forms = derived_forms(
            r"(samAsa bahuvrIhi
                (:sup (:prAtipadika bahu) strI praTamA bahu)
                (:sup (:strI (:prAtipadika nara)) strI praTamA bahu))",
        );
        assert_eq!(forms, vec!["bahunarAka", "bahunara"]);
    }

    #[test]
    fn a_krdanta_upapada_is_not_the_dhatu_of_6_1_45() {
        // `ko` (ku + vic) is the upapada of `kovida`. Its `o` is not a dhatu's `ec`, so 6.1.45
        // does not make it `kA`.
        let forms = derived_forms(
            r"(kft (:DAtu (vida~ adAdi)) ka
                (upapada (:sup (:kft (:DAtu (ku\N BvAdi)) vic) puM dvitIyA eka)))",
        );
        assert_eq!(forms, vec!["kovida"]);
    }

    #[test]
    fn a_krdanta_upapada_does_not_hide_the_dhatu_of_the_krdanta() {
        // The dhatu after the upapada is still found: `ko` + `zWA` gives `kosTa`.
        let forms = derived_forms(
            r"(kft (:DAtu (zWA\ BvAdi)) ka
                (upapada (:sup (:kft (:DAtu (ku\N BvAdi)) vic) puM saptamI eka)))",
        );
        assert_eq!(forms, vec!["kosTa"]);
    }

    #[test]
    fn a_rini_krdanta_of_3_2_78_has_the_vigraha_of_habit() {
        // uzRaBojin: `uzRam Boktum SIlam asya`, not the laT of the dhatu.
        let steps = lisp()
            .derive_vigraha_steps(
                &parse(r"(kft (:DAtu (Bu\ja~ ruDAdi)) Rini~ (upapada (:sup (:prAtipadika uzRa) napuMsaka dvitIyA eka)))")
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].samasa, vec!["uzRaBojin"]);
        assert_eq!(steps[0].vigrahas, vec!["uzRam Boktum SIlam asya"]);

        // A dhatu with an upasarga keeps it in the tumun.
        let steps = lisp()
            .derive_vigraha_steps(
                &parse(r"(kft (:DAtu (Ci\di~^r ruDAdi) (upasarga ava)) Rini~ (upapada (:sup (:prAtipadika kAzWa) napuMsaka dvitIyA eka)))")
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(steps[0].vigrahas, vec!["kAzWam avacCettum SIlam asya"]);
    }

    #[test]
    fn any_taddhita_gives_a_section_for_each_pratyaya_that_derives() {
        let sections = |input: &str| {
            let result = lisp().evaluate_str(input).expect("ok");
            assert!(result.warnings.is_empty(), "{:?}", result.warnings);
            assert_eq!(result.blocks.len(), 1);
            result.blocks[0]
                .sections
                .iter()
                .map(|s| {
                    let mut texts: Vec<String> = match &s.body {
                        SectionBody::Derivations(d) => d.iter().map(|d| d.text.clone()).collect(),
                        SectionBody::Table(_) => panic!("a table"),
                    };
                    texts.dedup();
                    (s.heading.clone().expect("heading"), texts.join(" "))
                })
                .collect::<Vec<_>>()
        };
        let expected = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            sections("(tadDita (:prAtipadika BUta) * (arTa tasya-vikAraH))"),
            expected(&[("aY", "BOta"), ("aR", "BOta")])
        );
        let go = sections("(tadDita (:prAtipadika go) * (arTa tasya-vikAraH))");
        assert_eq!(
            go,
            expected(&[
                ("aY", "gAva"),
                ("aR", "gAva"),
                ("mayaw", "gomaya"),
                ("yat", "gavya")
            ])
        );
        // Each section has what a request for its pratyaya gives.
        for (pratyaya, text) in go {
            let single = format!("(tadDita (:prAtipadika go) {pratyaya} (arTa tasya-vikAraH))");
            assert_eq!(derived_forms(&single), vec![text], "{}", pratyaya);
        }
        // A base that is itself a taddhitanta, and one section.
        assert_eq!(
            sections("(tadDita (:tadDita (:prAtipadika upagu) aR) * (arTa tasya-apatyam))"),
            expected(&[("iY", "Opagavi")])
        );
    }

    #[test]
    fn any_taddhita_over_a_samasa_has_one_vigraha_step() {
        let input = "(tadDita (:samAsa tatpuruza (:sup (:prAtipadika rAjan) puM zazWI eka) \
            (:sup (:prAtipadika puruza) puM praTamA eka)) * (arTa tasya-BAvaH))";
        let steps = lisp()
            .derive_vigraha_steps(&parse(input).expect("ok"))
            .expect("ok");
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].vigrahas, vec!["rAjYaH puruzaH"]);
    }

    #[test]
    fn any_taddhita_needs_an_artha_and_is_not_nested() {
        let error = |input: &str| lisp().evaluate_str(input).expect_err(input);
        assert_eq!(
            error("(tadDita (:prAtipadika go) *)"),
            "`*` needs an `(arTa ...)`"
        );
        let any = "(:prAtipadika go) * (arTa tasya-vikAraH)";
        for input in [
            format!("(tadDita (:tadDita {any}) tva)"),
            format!("(sup (:tadDita {any}) puM)"),
            format!(
                "(kft (:DAtu (BU BvAdi)) kta (upapada (:sup (:tadDita {any}) puM praTamA eka)))"
            ),
            format!("(tadDita (:prAtipadika (tadDita {any})) tva)"),
        ] {
            assert_eq!(error(&input), nested_any_taddhita_error(), "{}", input);
        }
    }

    #[test]
    fn the_artha_of_4_1_113_is_labelled_by_it_and_works_with_any_taddhita() {
        let input = "(tadDita (:nyAp narmadA) * (arTa tasya-apatyam-tannAmika))";
        let result = lisp().evaluate_str(input).expect("ok");
        let sections = &result.blocks[0].sections;
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].heading.as_deref(), Some("aR"));
        let SectionBody::Derivations(derivations) = &sections[0].body else {
            panic!("a table");
        };
        assert_eq!(derivations[0].text, "nArmada");
        assert!(derivations[0].steps.iter().any(|s| s.code == "4.1.113"));

        let sutra = ("tasya-apatyam-tannAmika".to_string(), "4.1.113".to_string());
        assert!(completions().taddhita_artha_sutras.contains(&sutra));
    }

    #[test]
    fn the_arthas_of_5_1_42_and_5_1_43_with_any_taddhita() {
        // Each stem has one pratyaya in the sense, and its history has the rules listed.
        for (artha, stem, pratyaya, text, rules) in [
            (
                "tasya-ISvaraH",
                "sarvaBUmi",
                "aR",
                "sArvaBOma",
                &["5.1.42", "7.3.20"][..],
            ),
            ("tasya-ISvaraH", "pfTivI", "aY", "pArTiva", &["5.1.42"][..]),
            (
                "tatra-viditaH",
                "sarvaBUmi",
                "aR",
                "sArvaBOma",
                &["5.1.43", "7.3.20"][..],
            ),
            ("tatra-viditaH", "pfTivI", "aY", "pArTiva", &["5.1.43"][..]),
            ("tatra-viditaH", "loka", "WaY", "lOkika", &["5.1.44"][..]),
            (
                "tatra-viditaH",
                "sarvaloka",
                "WaY",
                "sArvalOkika",
                &["5.1.44", "7.3.20"][..],
            ),
        ] {
            let input = format!("(tadDita (:prAtipadika {stem}) * (arTa {artha}))");
            let result = lisp().evaluate_str(&input).expect("ok");
            let sections = &result.blocks[0].sections;
            assert_eq!(sections.len(), 1, "{}", input);
            assert_eq!(sections[0].heading.as_deref(), Some(pratyaya), "{}", input);
            let SectionBody::Derivations(derivations) = &sections[0].body else {
                panic!("a table");
            };
            assert_eq!(derivations[0].text, text, "{}", input);
            for rule in rules {
                assert!(
                    derivations[0].steps.iter().any(|s| s.code == *rule),
                    "{} {}",
                    input,
                    rule
                );
            }
        }
    }

    #[test]
    fn bahuc_is_not_added_in_any_artha() {
        let forms = derived_forms("(tadDita (:prAtipadika pawu) bahuc)");
        assert_eq!(forms, vec!["bahupawu"]);
        let result = lisp()
            .evaluate_str("(tadDita (:prAtipadika pawu) bahuc (arTa tasya-vikAraH))")
            .expect("ok");
        assert!(result.blocks.is_empty());
    }

    #[test]
    fn any_taddhita_does_not_panic_for_any_artha() {
        // A panic would stop the WASM instance of the web app.
        for stem in [
            "a", "BUta", "go", "rAjan", "pums", "ap", "div", "vidvas", "strI", "sarva",
        ] {
            for artha in TaddhitaArtha::iter() {
                let label = crate::vyakarana_lisp_artha::taddhita_artha_label(artha);
                let input = format!("(tadDita (:prAtipadika {stem}) * (arTa {label}))");
                assert!(lisp().evaluate_str(&input).is_ok(), "{}", input);
            }
        }
    }

    #[test]
    fn a_kal_krdanta_of_3_3_126_says_with_or_without_difficulty() {
        let vigrahas = |input: &str| {
            let steps = lisp()
                .derive_vigraha_steps(&parse(input).expect("ok"))
                .expect("ok");
            assert_eq!(steps.len(), 1, "{}", input);
            steps[0].vigrahas.clone()
        };
        let kf = |upapada: &str| format!(r"(kft (:DAtu (qukf\Y tanAdi)) Kal (upapada {upapada}))");
        for (upapada, expected) in [
            ("dus", "kfcCraM kartum"),
            ("dur", "kfcCraM kartum"),
            ("Izat", "akfcCraM kartum"),
            ("su", "akfcCraM kartum"),
        ] {
            // As an avyaya and as plain text.
            assert_eq!(
                vigrahas(&kf(&format!("(:avyaya {upapada})"))),
                vec![expected]
            );
            assert_eq!(vigrahas(&kf(upapada)), vec![expected]);
        }

        // The upasarga is kept in the tumun, and the word ends in `m` before a vowel.
        assert_eq!(
            vigrahas(r"(kft (:DAtu (BU BvAdi) (upasarga anu)) Kal (upapada (:avyaya su)))"),
            vec!["akfcCram anuBavitum"]
        );
        assert_eq!(
            vigrahas(r"(kft (:DAtu (eDa~\ BvAdi)) Kal (upapada (:avyaya Izat)))"),
            vec!["akfcCram eDitum"]
        );
        // Each form of the tumun has its own vigraha.
        assert_eq!(
            vigrahas(r"(kft (:DAtu (tF BvAdi)) Kal (upapada (:avyaya dus)))"),
            vec!["kfcCraM tarItum", "kfcCraM taritum"]
        );
        // Through a `sup`, in a prayoga other than kartari.
        assert_eq!(
            vigrahas(
                r"(sup (:kft (:DAtu (qukf\Y tanAdi)) Kal (upapada (:avyaya dur)) (prayoga karmaRi)) puM praTamA eka)"
            ),
            vec!["kfcCraM kartum"]
        );
        // Another upapada keeps the vigraha of the tinanta.
        assert_eq!(
            vigrahas(&kf("kumBa")),
            vec!["kumBaH karoti", "kumBaH kurute"]
        );
    }

    #[test]
    fn an_upapada_krdanta_with_su_has_the_avyaya_suzthu_in_its_vigraha() {
        let vigrahas = |input: &str| {
            let steps = lisp()
                .derive_vigraha_steps(&parse(input).expect("ok"))
                .expect("ok");
            assert_eq!(steps.len(), 1, "{}", input);
            (steps[0].samasa.clone(), steps[0].vigrahas.clone())
        };
        // As an avyaya and as plain text.
        for upapada in ["(:avyaya su)", "su"] {
            let (samasa, vigraha) = vigrahas(&format!(
                r"(kft (:DAtu (qukf\Y tanAdi)) kvip (upapada {upapada}))"
            ));
            assert_eq!(samasa, vec!["sukft"]);
            assert_eq!(vigraha, vec!["suzWu karoti", "suzWu kurute"]);
        }
        // Kal keeps its own vigraha (3.3.126).
        let (_, vigraha) = vigrahas(r"(kft (:DAtu (qukf\Y tanAdi)) Kal (upapada (:avyaya su)))");
        assert_eq!(vigraha, vec!["akfcCraM kartum"]);
    }

    #[test]
    fn a_rini_krdanta_of_another_rule_keeps_the_vigraha_of_the_tinanta() {
        // kumAraGAtin comes from 3.2.51, which is not about habit.
        let steps = lisp()
            .derive_vigraha_steps(
                &parse(r"(kft (:DAtu (ha\na~ adAdi)) Rini~ (upapada (:sup (:prAtipadika kumAra) puM dvitIyA eka)))")
                    .unwrap(),
            )
            .unwrap();
        assert_eq!(steps[0].vigrahas, vec!["kumAram hanti"]);
    }

    #[test]
    fn the_a_of_as_is_dropped_only_once_before_a_sarvadhatuka_nit() {
        // sat + su -> sant + su -> san. The 6.4.111 that comes after 7.1.70 must not delete the `s`.
        let forms = derived_forms(r"(sup (:kft (:DAtu (asa~ adAdi)) Satf~) puM praTamA eka)");
        assert_eq!(forms, vec!["san"]);
    }

    #[test]
    fn a_dhatu_written_as_is_is_not_corrected_from_the_dhatupatha() {
        // `aSU~` alone is taken to be `aSU~\`, which is Atmanepada.
        let corrected = derived_forms("(tiN (:DAtu (aSU~ svAdi)) (la~w kartari praTama eka))");
        assert_eq!(corrected, vec!["aSnute"]);

        let as_written = lisp()
            .evaluate_str("(tiN (:DAtu (aSU~ svAdi) (vyatyAsa)) (la~w kartari praTama eka))")
            .unwrap();
        // The dhatu is in the dhatupatha only as `aSU~\`, so there is a warning.
        assert_eq!(as_written.warnings.len(), 1, "{:?}", as_written.warnings);
        assert!(as_written.warnings[0].contains("aSU~ svAdi"));
        let forms =
            derived_forms("(tiN (:DAtu (aSU~ svAdi) (vyatyAsa)) (la~w kartari praTama eka))");
        assert_eq!(forms, vec!["aSnoti"]);

        // With the exact upadesha there is nothing to warn about.
        let exact = lisp()
            .evaluate_str("(tiN (:DAtu (aSU~\\ svAdi) (vyatyAsa)) (la~w kartari praTama eka))")
            .unwrap();
        assert!(exact.warnings.is_empty(), "{:?}", exact.warnings);
        assert!(lisp()
            .evaluate_str("(tiN (:DAtu (BU BvAdi) (vyatyAsa true)) (la~w kartari))")
            .is_ok());
    }

    #[test]
    fn shilpa_gates_zvun_of_3_1_145_and_kvun_of_2_33() {
        let forms = |e: &str| {
            let mut f = derived_forms(e);
            f.sort();
            f.dedup();
            f
        };
        // No artha: allowed.
        assert_eq!(
            forms(r"(kft (:DAtu (ra\nja~^ BvAdi)) zvun)"),
            vec!["rajaka"]
        );
        assert_eq!(
            forms(r"(kft (:DAtu (ra\nja~^ BvAdi)) kvun)"),
            vec!["rajaka"]
        );
        // Silpam: allowed.
        assert_eq!(
            forms(r"(kft (:DAtu (ra\nja~^ BvAdi)) zvun (arTa Silpam))"),
            vec!["rajaka"]
        );
        assert_eq!(
            forms(r"(kft (:DAtu (ra\nja~^ BvAdi)) kvun (arTa Silpam))"),
            vec!["rajaka"]
        );
        // saMjYA: allowed for the unadi (2.33 says Silpi and saMjYA), not for 3.1.145.
        assert_eq!(
            forms(r"(kft (:DAtu (ra\nja~^ BvAdi)) kvun (arTa saMjYA))"),
            vec!["rajaka"]
        );
        assert!(forms(r"(kft (:DAtu (ra\nja~^ BvAdi)) zvun (arTa saMjYA))").is_empty());
        // Any other artha: nothing.
        assert!(forms(r"(kft (:DAtu (ra\nja~^ BvAdi)) zvun (arTa BAva))").is_empty());
        assert!(forms(r"(kft (:DAtu (ra\nja~^ BvAdi)) kvun (arTa BAva))").is_empty());
    }

    #[test]
    fn avyayibhava_shortens_its_final_vowel_by_1_2_47() {
        let forms = |e: &str| {
            let mut f = derived_forms(e);
            f.sort();
            f.dedup();
            f
        };
        assert_eq!(
            forms("(samAsa avyayIBAva (:avyaya aDi) (:sup (:nyAp nadI) strI saptamI eka))"),
            vec!["aDinadi"]
        );
        assert_eq!(
            forms("(samAsa avyayIBAva (:avyaya upa) (:sup (:nyAp kumArI) strI dvitIyA eka))"),
            vec!["upakumAri"]
        );
    }

    #[test]
    fn taddhita_on_an_avyayibhava_with_adhi_takes_than_by_4_3_60_2() {
        let forms = |pada: &str, option: &str, rest: &str| {
            let mut f = derived_forms(&format!(
                "(tadDita (:samAsa avyayIBAva {} (:avyaya aDi) \
                 (:sup (:prAtipadika {}) puM saptamI eka)) {})",
                option, pada, rest
            ));
            f.sort();
            f.dedup();
            f
        };
        let marked = "(anuSatikAdi true)";
        assert_eq!(forms("Atman", "", "WaY"), vec!["ADyAtmika"]);
        assert_eq!(forms("Atman", marked, "WaY"), vec!["ADyAtmika"]);
        assert_eq!(forms("deva", marked, "WaY"), vec!["ADidEvika"]);
        // Only in the sense of `tatra bhavaH`.
        assert_eq!(
            forms("Atman", "", "WaY (arTa tatra-BavaH)"),
            vec!["ADyAtmika"]
        );
        assert!(forms("Atman", "", "WaY (arTa tata-Agata)").is_empty());
        // The base has no sup of its own inside the taddhitanta (2.4.71).
        assert_eq!(forms("Atman", "", "aR"), vec!["ADyAtma"]);
    }

    #[test]
    fn taddhita_on_an_avyayibhava_with_no_matching_rule_derives_nothing() {
        let forms = derived_forms(
            "(tadDita (:samAsa avyayIBAva (:avyaya upa) \
             (:sup (:prAtipadika kfzRa) puM zazWI eka)) WaY)",
        );
        assert!(forms.is_empty());
    }

    #[test]
    fn samana_takes_than_by_4_3_60_1() {
        let forms = |base: &str, rest: &str| {
            let mut f = derived_forms(&format!("(tadDita {} {})", base, rest));
            f.sort();
            f.dedup();
            f
        };
        let word = "(:prAtipadika samAna)";
        let compound = "(:samAsa karmaDAraya (:sup (:prAtipadika samAna) puM praTamA eka) \
                        (:sup (:prAtipadika grAma) puM praTamA eka))";
        for (base, expected) in [(word, "sAmAnika"), (compound, "sAmAnagrAmika")] {
            assert_eq!(forms(base, "WaY"), vec![expected]);
            assert_eq!(forms(base, "WaY (arTa tatra-BavaH)"), vec![expected]);
            assert!(forms(base, "WaY (arTa tata-Agata)").is_empty());
        }
    }

    #[test]
    fn history_marks_the_sutra_that_added_a_taddhita_in_an_artha() {
        // The marked steps of every derivation, as `code:artha`.
        let marked = |input: &str| -> Vec<String> {
            let r = lisp().evaluate_str(input).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        for d in ds {
                            ret.extend(d.steps.iter().filter_map(|s| {
                                let a = s.taddhita_artha.as_ref()?;
                                Some(format!("{}:{}", s.code, a))
                            }));
                        }
                    }
                }
            }
            ret.sort();
            ret.dedup();
            ret
        };
        assert_eq!(
            marked("(tadDita (:prAtipadika upagu) aR (arTa tasya-apatyam))"),
            vec!["4.1.92:tasya-apatyam"]
        );
        // With no `arTa`, the rule's own sense is named.
        assert_eq!(
            marked("(tadDita (:prAtipadika upagu) aR)"),
            vec!["4.1.92:tasya-apatyam"]
        );
        // A varttika is marked too.
        assert_eq!(
            marked("(tadDita (:prAtipadika samAna) WaY)"),
            vec!["4.3.60.1:tatra-BavaH"]
        );
        // The mark stays with its step when the taddhitanta is the base of a longer word.
        assert_eq!(
            marked("(sup (:tadDitAnta (:prAtipadika upagu) aR) puM praTamA eka)"),
            vec!["4.1.92:tasya-apatyam"]
        );
    }

    #[test]
    fn a_compound_is_a_sarvanama_only_through_its_final_member() {
        let check = |input: String, expected: &[&str]| {
            let mut f = derived_forms(&input);
            f.sort();
            f.dedup();
            assert_eq!(f, expected, "{}", input);
        };
        let pada = |word: &str, vibhakti: &str| {
            format!("(:sup (:prAtipadika {}) puM {} eka)", word, vibhakti)
        };
        let samasa = |kind: &str, a: &str, b: &str, end: &str| {
            format!("(sup (:samAsa {} {} {}) puM {})", kind, a, b, end)
        };
        let sarva = pada("sarva", "praTamA");
        let parama = pada("parama", "praTamA");

        // A sarvanama that is not the final member.
        check(
            r"(sup (:kft (:DAtu (ga\mx~ BvAdi)) kta
                (upapada (:sup (:prAtipadika sarva) puM dvitIyA eka))) puM zazWI bahu)"
                .to_string(),
            &["sarvagatAnAm"],
        );
        let sarvasya = pada("sarva", "zazWI");
        let deva = pada("deva", "praTamA");
        check(
            samasa("tatpuruza", &sarvasya, &deva, "zazWI bahu"),
            &["sarvadevAnAm"],
        );
        // A sarvanama that is the final member.
        check(
            samasa("karmaDAraya", &parama, &sarva, "zazWI bahu"),
            &["paramasarvezAm"],
        );
        check(
            samasa("karmaDAraya", &parama, &sarva, "caturTI eka"),
            &["paramasarvasmE"],
        );

        // 1.1.31 and 1.1.32: a dvandva.
        let katara = pada("katara", "praTamA");
        let katama = pada("katama", "praTamA");
        let dvandva = |end: &str| samasa("dvandva", &katara, &katama, end);
        check(dvandva("zazWI bahu"), &["katarakatamAnAm"]);
        check(dvandva("caturTI eka"), &["katarakatamAya"]);
        check(dvandva("praTamA bahu"), &["katarakatamAH", "katarakatame"]);

        // A stri pratyaya, `akac`, `qatara` and `qatama` keep the samjna.
        check(
            "(sup (:prAtipadika sarva) strI zazWI bahu)".into(),
            &["sarvAsAm"],
        );
        let akac = |end: &str| format!("(sup (:tadDitAnta (:prAtipadika sarva) akac) puM {})", end);
        check(akac("zazWI bahu"), &["sarvakezAm"]);
        check(akac("caturTI eka"), &["sarvakasmE"]);
        check(akac("praTamA bahu"), &["sarvake"]);
        let qatara =
            |end: &str| format!("(sup (:tadDitAnta (:prAtipadika kim) qatarac) puM {})", end);
        check(qatara("zazWI bahu"), &["katarezAm"]);
        check(qatara("caturTI eka"), &["katarasmE"]);
        let qatama = "(sup (:tadDitAnta (:prAtipadika yad) qatamac) puM caturTI eka)";
        check(qatama.into(), &["yatamasmE"]);
    }

    #[test]
    fn a_2_1_31_samasa_is_not_a_sarvanama_by_1_1_30() {
        let check = |input: String, expected: &[&str]| {
            let mut f = derived_forms(&input);
            f.sort();
            f.dedup();
            assert_eq!(f, expected, "{}", input);
        };
        let samasa = |first: &str, vibhakti: &str, last: &str, end: &str| {
            format!(
                "(sup (:samAsa tatpuruza (:sup (:prAtipadika {}) puM {} eka) \
                 (:sup (:prAtipadika {}) puM praTamA eka)) puM {})",
                first, vibhakti, last, end
            )
        };
        for first in ["mAsa", "saMvatsara", "dvyaha", "tryaha"] {
            let with = |end: &str| samasa(first, "tftIyA", "pUrva", end);
            let form = |ending: &str| format!("{}pUrv{}", first, ending);
            check(with("caturTI eka"), &[&form("Aya")]);
            check(with("paYcamI eka"), &[&form("Ad"), &form("At")]);
            check(with("saptamI eka"), &[&form("e")]);
            check(with("praTamA bahu"), &[&form("AH")]);
            check(with("zazWI bahu"), &[&form("ARAm")]);
        }
        check(
            samasa("mAsa", "tftIyA", "sama", "caturTI eka"),
            &["mAsasamAya"],
        );
        // A samasa of another case is unchanged.
        check(
            samasa("mAsa", "zazWI", "pUrva", "caturTI eka"),
            &["mAsapUrvasmE"],
        );
        // So are the words on their own.
        for (word, expected) in [("pUrva", "pUrvasmE"), ("sama", "samasmE")] {
            check(
                format!("(sup (:prAtipadika {}) puM caturTI eka)", word),
                &[expected],
            );
        }
    }

    #[test]
    fn a_gati_option_is_a_gati_only_through_a_rule() {
        let forms = |dhatu: &str, gati: &str| {
            let mut f = derived_forms(&format!("(kft (:DAtu ({}) {}) ktvA)", dhatu, gati));
            f.sort();
            f.dedup();
            f
        };
        let kr = r"qukf\Y tanAdi";
        assert_eq!(forms(kr, "(gati UrI)"), vec!["UrIkftya"]);
        assert_eq!(forms(kr, "(gati sajUs)"), vec!["sajUHkftya"]);
        assert_eq!(forms(kr, "(gati cvi Sukla)"), vec!["SuklIkftya"]);
        assert_eq!(forms("BU BvAdi", "(gati cvi Sukla)"), vec!["SuklIBUya"]);
        assert_eq!(forms(kr, "(gati qAc duHKa)"), vec!["duHKAkftya"]);
        assert_eq!(forms(kr, "(gati UrI) (upasarga pra)"), vec!["UrIprakftya"]);

        // No rule makes these a gati.
        for gati in ["(gati abc)", "(gati pra)"] {
            assert!(forms(kr, gati).is_empty(), "{}", gati);
        }
        assert!(forms(r"ga\mx~ BvAdi", "(gati qAc duHKa)").is_empty());
        assert!(forms(r"ga\mx~ BvAdi", "(gati cvi Sukla)").is_empty());
        for input in ["(gati sajUs UrI)", "(gati qAc)", "(gati cvi)"] {
            let e = format!("(kft (:DAtu ({}) {}) ktvA)", kr, input);
            assert!(lisp().evaluate_str(&e).is_err(), "{}", input);
        }
        // `qAc` needs the dhatu of a gati, so the taddhita on its own derives nothing.
        assert!(derived_forms("(tadDita (:prAtipadika duHKa) qAc)").is_empty());

        // The history shows how the gati was formed.
        let r = lisp()
            .evaluate_str(&format!("(kft (:DAtu ({}) (gati qAc duHKa)) ktvA)", kr))
            .unwrap();
        let mut codes = Vec::new();
        for block in &r.blocks {
            for section in &block.sections {
                if let SectionBody::Derivations(ds) = &section.body {
                    for d in ds {
                        codes.extend(d.steps.iter().map(|s| s.code.clone()));
                    }
                }
            }
        }
        for code in ["5.4.64", "6.4.143", "1.4.61", "7.1.37"] {
            assert!(codes.iter().any(|c| c == code), "{}", code);
        }
    }

    #[test]
    fn qac_is_labelled_by_the_sutra_that_names_its_word() {
        // The forms of a `qAc` gati, and the 5.4 sutras in their histories.
        let derive = |dhatu: &str, word: &str| -> (Vec<String>, Vec<String>) {
            let e = format!("(kft (:DAtu ({}) (gati qAc {})) ktvA)", dhatu, word);
            let r = lisp().evaluate_str(&e).unwrap();
            let (mut forms, mut codes) = (Vec::new(), Vec::new());
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        for d in ds {
                            forms.push(d.text.clone());
                            codes.extend(
                                d.steps
                                    .iter()
                                    .map(|s| s.code.clone())
                                    .filter(|c| c.starts_with("5.4.")),
                            );
                        }
                    }
                }
            }
            forms.sort();
            forms.dedup();
            codes.sort();
            codes.dedup();
            (forms, codes)
        };
        let kr = r"qukf\Y tanAdi";
        for (word, code) in [
            ("dvitIya", "5.4.58"),
            ("tftIya", "5.4.58"),
            ("Samba", "5.4.58"),
            ("bIja", "5.4.58"),
            ("dviguRa", "5.4.59"),
            ("samaya", "5.4.60"),
            ("sapatra", "5.4.61"),
            ("nizpatra", "5.4.61"),
            ("nizkula", "5.4.62"),
            ("suKa", "5.4.63"),
            ("priya", "5.4.63"),
            ("duHKa", "5.4.64"),
            ("SUla", "5.4.65"),
            ("satya", "5.4.66"),
            ("madra", "5.4.67"),
            ("Badra", "5.4.67.1"),
        ] {
            let stem = word.strip_suffix('a').unwrap_or(word);
            let (forms, codes) = derive(kr, word);
            assert_eq!(forms, vec![format!("{}Akftya", stem)], "{}", word);
            assert_eq!(codes, vec![code], "{}", word);
        }
        // These rules are only for `kf`, and these words do not meet 5.4.57.
        for dhatu in ["BU BvAdi", r"asa~ adAdi"] {
            for word in ["suKa", "Badra"] {
                let (forms, _) = derive(dhatu, word);
                assert!(forms.is_empty(), "{} {}", dhatu, word);
            }
        }
    }

    #[test]
    fn qac_of_5_4_57_doubles_a_word_that_ends_in_t() {
        let forms = |dhatu: &str, word: &str| {
            let e = format!("(kft (:DAtu ({}) (gati qAc {})) ktvA)", dhatu, word);
            let mut f = derived_forms(&e);
            f.sort();
            f.dedup();
            f
        };
        let kr = r"qukf\Y tanAdi";
        for (word, stem) in [
            ("pawat", "pawapawA"),
            ("Karat", "KaraKarA"),
            // A word that begins with a vowel has vowel sandhi between the halves.
            ("anat", "anAnA"),
            ("iwat", "iwewA"),
        ] {
            assert_eq!(forms(kr, word), vec![format!("{}kftya", stem)], "{}", word);
            assert_eq!(
                forms("BU BvAdi", word),
                vec![format!("{}BUya", stem)],
                "{}",
                word
            );
        }
        assert_eq!(
            derived_forms(
                r"(tiN (:DAtu (asa~ adAdi) (gati qAc pawat)) (viDili~N kartari Prathama eka))"
            ),
            vec!["pawapawAsyAt", "pawapawAsyAd"]
        );

        // One vowel (`gat`), or no final `t`.
        for word in ["gat", "kfzRa", "guRa", "pawad", "pawapawA"] {
            for dhatu in [kr, "BU BvAdi"] {
                assert!(forms(dhatu, word).is_empty(), "{} {}", dhatu, word);
            }
        }
        // No other dhatu.
        assert!(forms(r"ga\mx~ BvAdi", "pawat").is_empty());

        // The word is doubled just after `qAc` is added, and the halves are joined after 6.4.143.
        let r = lisp()
            .evaluate_str(&format!("(kft (:DAtu ({}) (gati qAc pawat)) ktvA)", kr))
            .unwrap();
        let mut codes = Vec::new();
        for block in &r.blocks {
            for section in &block.sections {
                if let SectionBody::Derivations(ds) = &section.body {
                    for d in ds {
                        codes.extend(d.steps.iter().map(|s| s.code.clone()));
                    }
                }
            }
        }
        let order: Vec<usize> = [
            "5.4.57", "8.1.12.1", "8.1.2", "1.3.7", "6.4.143", "6.1.100", "1.4.61",
        ]
        .iter()
        .map(|x| codes.iter().position(|c| c == x).expect(x))
        .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{:?}", codes);
    }

    #[test]
    fn antar_as_a_gati_has_one_history_with_1_4_65() {
        // Each derivation as its text and the 1.4.65 and 1.4.80 steps of its history.
        let derive = |e: &str| -> Vec<(String, Vec<String>)> {
            let r = lisp().evaluate_str(e).unwrap();
            let mut ret = Vec::new();
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        for d in ds {
                            let codes = d
                                .steps
                                .iter()
                                .map(|s| s.code.clone())
                                .filter(|c| c == "1.4.65" || c == "1.4.80")
                                .collect();
                            ret.push((d.text.clone(), codes));
                        }
                    }
                }
            }
            ret.sort();
            ret
        };
        let both = vec!["1.4.65".to_string(), "1.4.80".to_string()];
        let one = |text: &str| (text.to_string(), both.clone());
        assert_eq!(
            derive(r"(kft (:DAtu (ya\ma~ BvAdi) (sanAdi Ric) (gati antar)) Rini)"),
            vec![one("antaryAmin")]
        );
        assert_eq!(
            derive(r"(kft (:DAtu (ha\na~ adAdi) (gati antar)) ktvA)"),
            vec![one("antarhatya")]
        );
        assert_eq!(
            derive(
                r"(tiN (:DAtu (ya\ma~ BvAdi) (sanAdi Ric) (gati antar)) (la~w kartari praTama eka))"
            ),
            vec![one("antaryamayate"), one("antaryamayati")]
        );
    }

    #[test]
    fn each_taddhita_artha_but_svarthe_has_a_sutra_that_exists() {
        let codes: std::collections::HashSet<&str> = [
            include_str!("../data/sutrapatha.tsv"),
            include_str!("../data/varttikas.tsv"),
        ]
        .iter()
        .flat_map(|data| data.lines().filter_map(|l| l.split('\t').next()))
        .collect();
        for artha in TaddhitaArtha::iter() {
            match artha.sutra() {
                // A range, such as `4.2.67-4.2.70`, names its first and last rule.
                Some(sutra) => {
                    for code in sutra.split('-') {
                        assert!(codes.contains(code), "{:?} {}", artha, code);
                    }
                }
                None => assert_eq!(artha, TaddhitaArtha::Svarthe),
            }
        }
        let sutras = completions().taddhita_artha_sutras;
        assert_eq!(sutras.len(), TaddhitaArtha::iter().count() - 1);
        for (label, sutra) in [
            ("tena-tulyam", "5.1.115"),
            ("tasmE-hitam", "5.1.5"),
            ("tad-vahati", "4.4.76"),
            ("kutsite", "5.3.74"),
            ("gacCati", "5.1.74"),
            ("aBigamanam-arhati", "5.1.74.1"),
            ("saMBavati-Aharati-pacati", "5.1.52"),
            ("caturarTika", "4.2.67-4.2.70"),
        ] {
            let expected = (label.to_string(), sutra.to_string());
            assert!(sutras.contains(&expected), "{}", label);
        }
    }

    #[test]
    fn vati_is_labelled_by_the_sutra_of_its_artha() {
        // The forms of `rAjan` + `vati`, and the 5.1 sutras in their histories.
        let derive = |option: &str| -> (Vec<String>, Vec<String>) {
            let e = format!("(tadDita (:prAtipadika rAjan) vati {})", option);
            let r = lisp().evaluate_str(&e).unwrap();
            let (mut forms, mut codes) = (Vec::new(), Vec::new());
            for block in &r.blocks {
                for section in &block.sections {
                    if let SectionBody::Derivations(ds) = &section.body {
                        for d in ds {
                            forms.push(d.text.clone());
                            codes.extend(
                                d.steps
                                    .iter()
                                    .map(|s| s.code.clone())
                                    .filter(|c| c.starts_with("5.1.")),
                            );
                        }
                    }
                }
            }
            forms.sort();
            forms.dedup();
            codes.sort();
            codes.dedup();
            (forms, codes)
        };
        for (artha, code) in [
            ("tena-tulyam", "5.1.115"),
            ("tatra-iva", "5.1.116"),
            ("tasya-iva", "5.1.116"),
            ("tad-arham", "5.1.117"),
        ] {
            let (forms, codes) = derive(&format!("(arTa {})", artha));
            assert_eq!(forms, vec!["rAjavat"], "{}", artha);
            assert_eq!(codes, vec![code], "{}", artha);
        }
        let (forms, codes) = derive("");
        assert_eq!(forms, vec!["rAjavat"]);
        assert_eq!(codes, vec!["5.1.115"]);
        assert!(derive("(arTa tad-arhati)").0.is_empty());
    }

    #[test]
    fn the_qac_word_completions_each_derive_with_kf() {
        let words = completions().qac_kr_words;
        assert_eq!(words.len(), 26);
        for (word, sutra) in &words {
            let e = format!(r"(kft (:DAtu (qukf\Y tanAdi) (gati qAc {})) ktvA)", word);
            assert!(!derived_forms(&e).is_empty(), "{} {}", word, sutra);
        }
    }

    #[test]
    fn the_gati_pada_completions_are_antar_and_the_uryadi_words() {
        let padas = completions().gati_padas;
        assert_eq!(padas[0], ("antar".to_string(), "1.4.65".to_string()));
        assert!(padas.contains(&("UrI".to_string(), "1.4.61".to_string())));
        // Each one derives as a gati.
        for (word, _) in &padas {
            let e = format!(r"(kft (:DAtu (qukf\Y tanAdi) (gati {})) ktvA)", word);
            assert!(!derived_forms(&e).is_empty(), "{}", word);
        }
    }
}

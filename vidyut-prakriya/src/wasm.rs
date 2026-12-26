/*!
WebAssembly bindings for vidyut-prakriya.

Since vidyut-prakriya is lightweight and has few dependencies, we can create WebAssembly bindings
for it quite easily. In development, we recommend using these bindings through the `make debugger`
command, which will also start a small Python webserver.

The main struct of interest is `Vidyut`, which wraps all of vidyut-prakriya's high-level APIs.

Although these bindings are usable and reliable, we want to improve their ergonomics so that
JavaScript callers can use them more idiomatically.

Useful links:
- Rust and WebAssembly book: <https://rustwasm.github.io/docs/book/introduction.html>
- wasm-pack book: <https://rustwasm.github.io/docs/wasm-pack/>
- wasm-bindgen book: <https://rustwasm.github.io/wasm-bindgen/introduction.html>
*/
use crate::args::*;
use crate::core::Error;
use crate::core::Rule;
use crate::core::{history_samjnas, Prakriya, Step, StepTerm, TermSamjnas};
use serde::{Deserialize, Serialize};
extern crate console_error_panic_hook;

use crate::vyakarana_lisp_codec as codec;
use crate::vyakarana_lisp_wrap as lisp;
use crate::Dhatupatha;
use crate::Vyakarana;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    /// Exposes `console.error` in case we need to log anything to the JS console.
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn error(s: &str);
}

/// A rule that was applied in the derivation.
///
/// We use this data to look up the rule's text in the frontend.
#[allow(non_snake_case)]
#[derive(Serialize)]
pub struct WebRule {
    /// The source of this rule (sutrapatha, varttika, etc.)
    source: String,
    /// The (numeric) code that was applied for this step of the derivation.
    code: String,
}

/// A single term in the derivation history.
#[allow(non_snake_case)]
#[derive(Serialize)]
pub struct WebStepTerm {
    /// The text in the term.
    text: String,
    /// Whether or not this term was changed from the previous step.
    wasChanged: bool,
    /// How to join the term to a neighbour: `previous` (an Aadesha, or an Agama after its host) or
    /// `next` (an Agama before its host). Left out if the term joins nothing.
    #[serde(skip_serializing_if = "String::is_empty")]
    joins: String,
    /// Whether the term is an Agama. Left out if false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    isAgama: bool,
    /// The samjnas and it-markers of the term, in SLP1. Left out if empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    samjnas: Vec<&'static str>,
    /// The names in `samjnas` that this step added.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    addedSamjnas: Vec<&'static str>,
    /// The names that the term lost in this step.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    removedSamjnas: Vec<&'static str>,
    /// If this step elided the term, the text that it had before.
    #[serde(skip_serializing_if = "Option::is_none")]
    elidedText: Option<String>,
}

/// An elided term of a step, with its place among the terms of `result`.
#[allow(non_snake_case)]
#[derive(Serialize)]
pub struct WebElidedTerm {
    /// The number of terms in `result` that come before this one.
    position: usize,
    samjnas: Vec<&'static str>,
    addedSamjnas: Vec<&'static str>,
    removedSamjnas: Vec<&'static str>,
    /// If this step elided the term, the text that it had before.
    #[serde(skip_serializing_if = "Option::is_none")]
    elidedText: Option<String>,
}

impl WebStepTerm {
    fn new(x: &StepTerm, s: TermSamjnas) -> Self {
        Self {
            text: x.text().to_string(),
            wasChanged: x.was_changed(),
            joins: x.joins().to_string(),
            isAgama: x.is_agama(),
            samjnas: s.samjnas,
            addedSamjnas: s.added,
            removedSamjnas: s.removed,
            elidedText: s.elided_text,
        }
    }
}

/// A lightweight `Step` that exposes fewer private fields than the native `Step` struct.
#[allow(non_snake_case)]
#[derive(Serialize)]
pub struct WebStep {
    /// The rule that created this step.
    rule: WebRule,
    /// The result of applying the given rule.
    result: Vec<WebStepTerm>,
    /// The elided terms that gained a samjna and are not in `result`. Only the Lisp evaluator uses
    /// this, since other histories keep their empty terms in `result`. Left out if empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    elided: Vec<WebElidedTerm>,
    /// Whether any term of the result was changed, including one that the rule elided.
    anyChanged: bool,
    /// Whether this step applied an optional rule that the derivation accepted.
    isChoice: bool,
    /// Whether this step is the first after a fragment that was derived on its own (a krdanta, a
    /// taddhitanta or a samasa). A display can show a break before it.
    fragmentStart: bool,
    /// If this step is the first after a samasa that was derived on its own, the text of that
    /// samasa.
    finishedBase: Option<String>,
    /// If this step added a taddhita by a sutra or varttika that applies in a particular sense, the label of
    /// that sense.
    taddhitaArtha: Option<String>,
}

/// A lightweight `Prakriya` that exposes fewer private fields than the native `Prakriya` struct.
#[derive(Serialize)]
pub struct WebPrakriya {
    /// The final text produced by this prakriya.
    text: String,
    /// The lingas (`puM`, `strI`, `napuMsaka`) that the derivation assigned to `text`. Left out
    /// if there are none, which means that the linga is not known.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    lingas: Vec<String>,
    /// The list of steps that was applied to produce `text`.
    history: Vec<WebStep>,
}

impl Rule {
    /// The text this rule comes from.
    fn source(&self) -> &str {
        use Rule::*;
        match self {
            Ashtadhyayi(_) => "ashtadhyayi",
            Varttika(_) => "varttika",
            Dhatupatha(_) => "dhatupatha",
            Kashika(_) => "kashika",
            Linganushasana(_) => "linganushasanam",
            Kaumudi(_) => "kaumudi",
            Unadipatha(_) => "unadi",
            Phit(_) => "phit",
            Anyatra(_) => "anyatra",
        }
    }
}

/// Converts the native `Step` array to a format that wasm_bindgen can serialize.
fn to_web_history(history: &[Step]) -> Vec<WebStep> {
    history
        .iter()
        .zip(history_samjnas(history))
        .map(|(step, samjnas)| WebStep {
            rule: WebRule {
                source: step.rule().source().to_string(),
                code: step.rule().code().to_string(),
            },
            result: step
                .result()
                .iter()
                .zip(samjnas)
                .map(|(t, s)| WebStepTerm::new(t, s))
                .collect(),
            elided: Vec::new(),
            anyChanged: step.any_changed(),
            isChoice: false,
            fragmentStart: false,
            finishedBase: None,
            taddhitaArtha: None,
        })
        .collect()
}

/// Converts the native `Prakriya` struct to a format that wasm_bindgen can serialize.
fn to_web_prakriyas(prakriyas: &[Prakriya]) -> Vec<WebPrakriya> {
    prakriyas
        .iter()
        .map(|p| WebPrakriya {
            text: p.text(),
            lingas: p.lingas().iter().map(|x| x.as_str().to_string()).collect(),
            history: to_web_history(p.history()),
        })
        .collect()
}

/// A table of forms.
#[allow(non_snake_case)]
#[derive(Serialize)]
pub struct WebTable {
    /// The label of each row.
    rowLabels: Vec<String>,
    /// The label of each column.
    colLabels: Vec<String>,
    /// `cells[row][col]` is the distinct forms in that cell.
    cells: Vec<Vec<Vec<String>>>,
    /// `derivations[row][col][k]` is the derivation of `cells[row][col][k]`.
    derivations: Vec<Vec<Vec<WebDerivation>>>,
}

/// A derived form with its history and, the derivations of its bases.
#[derive(Serialize)]
pub struct WebDerivation {
    /// The final text.
    text: String,
    /// The steps that produced `text`, in the same format as `WebPrakriya::history`.
    history: Vec<WebStep>,
    /// The derivations of the stems that this derivation is built on, in the order that they enter
    /// the word.
    bases: Vec<WebDerivation>,
    /// The dhatus that this derivation starts from, with their arthas.
    dhatus: Vec<WebDhatu>,
}

/// A dhatu that a derivation starts from.
#[derive(Serialize)]
pub struct WebDhatu {
    /// The dhatu's aupadeshika form.
    upadesha: String,
    /// The dhatu's artha in the dhatupatha, or an empty string if it has none.
    artha: String,
}

/// The result of `encodeLisp` or `decodeLisp`.
#[derive(Serialize)]
pub struct WebCodecResult {
    /// The result, if there is no error.
    value: Option<String>,
    /// The reason that there is no result.
    error: Option<String>,
}

impl WebCodecResult {
    fn new(result: std::result::Result<String, codec::CodecError>) -> Self {
        match result {
            Ok(value) => Self {
                value: Some(value),
                error: None,
            },
            Err(e) => Self {
                value: None,
                error: Some(e.to_string()),
            },
        }
    }
}

/// One section of a block: either a table or a list of derivations.
#[derive(Serialize)]
pub struct WebSection {
    /// A heading (such as the pada), if the block has more than one section.
    heading: Option<String>,
    /// Either `"table"` or `"derivations"`.
    kind: &'static str,
    /// Set if `kind` is `"table"`.
    table: Option<WebTable>,
    /// Set if `kind` is `"derivations"`.
    derivations: Vec<WebDerivation>,
}

/// The output for one base.
#[derive(Serialize)]
pub struct WebBlock {
    /// A title, if there is more than one block.
    title: Option<String>,
    /// The sections of this block.
    sections: Vec<WebSection>,
}

/// The values that a Lisp expression accepts in its enum-valued slots. See
/// `vyakarana_lisp_wrap::completions`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebCompletions {
    krts: Vec<String>,
    taddhitas: Vec<String>,
    lakaras: Vec<String>,
    prayogas: Vec<String>,
    purushas: Vec<String>,
    vacanas: Vec<String>,
    vibhaktis: Vec<String>,
    lingas: Vec<String>,
    ganas: Vec<String>,
    antarganas: Vec<String>,
    sanadis: Vec<String>,
    nama_sanadis: Vec<String>,
    samasa_types: Vec<String>,
    krt_arthas: Vec<String>,
    taddhita_arthas: Vec<String>,
    dhatu_arthas: Vec<String>,
    stri_arthas: Vec<String>,
    samasa_arthas: Vec<String>,
    gati_padas: Vec<WebWordSutra>,
    qac_kr_words: Vec<WebWordSutra>,
    taddhita_artha_sutras: Vec<WebWordSutra>,
}

/// The antargana that the dhatupatha gives to one of its dhatus.
#[derive(Serialize)]
pub struct WebDhatuAntargana {
    /// The code of the entry in the dhatupatha, such as `06.0136`.
    code: String,
    /// The name of the `Antargana` variant, such as `Kutadi`.
    name: String,
    /// The label that a Lisp expression uses, such as `kuwAdi`.
    label: String,
}

/// A word that an expression takes, with the sutra that names it.
#[derive(Serialize)]
pub struct WebWordSutra {
    /// The word, such as `antar`.
    word: String,
    /// The sutra that names it.
    sutra: String,
}

/// The result of evaluating a Lisp expression.
#[derive(Serialize)]
pub struct WebEvaluation {
    /// An error message, if the expression could not be evaluated.
    error: Option<String>,
    /// Warnings, such as "no forms were derived".
    warnings: Vec<String>,
    /// The output.
    blocks: Vec<WebBlock>,
    /// The vigraha-vakya of a samasa, one step for the samasa and one for each samasa in it. It is
    /// empty for any other expression.
    vigraha: Vec<WebVigrahaStep>,
}

/// One level of the vigraha-vakya of a samasa.
#[derive(Serialize)]
pub struct WebVigrahaStep {
    /// The forms of the samasa that this step breaks down.
    samasa: Vec<String>,
    /// The vigraha-vakyas of the samasa.
    vigrahas: Vec<String>,
    /// The linga of the samasa (`puM`, `strI` or `napuMsaka`), or an empty string if it is not
    /// known.
    linga: String,
}

impl WebEvaluation {
    fn from_error(error: String) -> Self {
        Self {
            error: Some(error),
            warnings: Vec::new(),
            blocks: Vec::new(),
            vigraha: Vec::new(),
        }
    }
}

fn to_web_derivation(d: &lisp::Derivation) -> WebDerivation {
    WebDerivation {
        text: d.text.clone(),
        history: d
            .steps
            .iter()
            .map(|step| WebStep {
                rule: WebRule {
                    source: step.source.clone(),
                    code: step.code.clone(),
                },
                result: step
                    .terms
                    .iter()
                    .zip(&step.changed)
                    .zip(&step.joins)
                    .zip(&step.agama)
                    .zip(&step.samjnas)
                    .map(|((((text, changed), aadesha), agama), s)| WebStepTerm {
                        text: text.clone(),
                        wasChanged: *changed,
                        joins: aadesha.clone(),
                        isAgama: *agama,
                        samjnas: s.samjnas.clone(),
                        addedSamjnas: s.added.clone(),
                        removedSamjnas: s.removed.clone(),
                        elidedText: s.elided_text.clone(),
                    })
                    .collect(),
                elided: step
                    .elided
                    .iter()
                    .map(|e| WebElidedTerm {
                        position: e.position,
                        samjnas: e.samjnas.samjnas.clone(),
                        addedSamjnas: e.samjnas.added.clone(),
                        removedSamjnas: e.samjnas.removed.clone(),
                        elidedText: e.samjnas.elided_text.clone(),
                    })
                    .collect(),
                anyChanged: step.any_changed,
                isChoice: step.is_choice,
                fragmentStart: step.fragment_start,
                finishedBase: step.finished_base.clone(),
                taddhitaArtha: step.taddhita_artha.clone(),
            })
            .collect(),
        bases: d.bases.iter().map(to_web_derivation).collect(),
        dhatus: d
            .dhatus
            .iter()
            .map(|x| WebDhatu {
                upadesha: x.upadesha.clone(),
                artha: x.artha.clone(),
            })
            .collect(),
    }
}

fn to_web_evaluation(e: lisp::Evaluation) -> WebEvaluation {
    let blocks = e
        .blocks
        .iter()
        .map(|block| WebBlock {
            title: block.title.clone(),
            sections: block
                .sections
                .iter()
                .map(|section| match &section.body {
                    lisp::SectionBody::Table(t) => WebSection {
                        heading: section.heading.clone(),
                        kind: "table",
                        table: Some(WebTable {
                            rowLabels: t.row_labels.clone(),
                            colLabels: t.col_labels.clone(),
                            cells: t.cells.clone(),
                            derivations: t
                                .derivations
                                .iter()
                                .map(|row| {
                                    row.iter()
                                        .map(|cell| cell.iter().map(to_web_derivation).collect())
                                        .collect()
                                })
                                .collect(),
                        }),
                        derivations: Vec::new(),
                    },
                    lisp::SectionBody::Derivations(ds) => WebSection {
                        heading: section.heading.clone(),
                        kind: "derivations",
                        table: None,
                        derivations: ds.iter().map(to_web_derivation).collect(),
                    },
                })
                .collect(),
        })
        .collect();
    let vigraha = e
        .vigraha
        .into_iter()
        .map(|step| WebVigrahaStep {
            samasa: step.samasa,
            vigrahas: step.vigrahas,
            linga: step
                .linga
                .map(|x| x.as_str().to_string())
                .unwrap_or_default(),
        })
        .collect();
    WebEvaluation {
        error: None,
        warnings: e.warnings,
        blocks,
        vigraha,
    }
}

// For now, mula-dhatus only.
#[derive(Serialize, Deserialize)]
struct DhatuArgs {
    #[serde(skip_serializing_if = "Option::is_none")]
    aupadeshika: Option<String>,
    gana: Option<Gana>,
    antargana: Option<Antargana>,
    sanadi: Vec<Sanadi>,
    prefixes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pratipadika: Option<Box<PratipadikaArgs>>,
    /// For nama-dhatus only: the *sanadi pratyaya* that follows the pratipadika directly (e.g.
    /// `kyac`, `kyaN`, `kAmyac`, `Ric`). If `None`, the rules in 3.1 choose it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    nama_sanadi: Option<Sanadi>,
}

#[derive(Serialize, Deserialize)]
struct KrdantaArgs {
    dhatu: DhatuArgs,
    krt: Option<BaseKrt>,
    unadi: Option<Unadi>,
    lakara: Option<Lakara>,
    prayoga: Option<Prayoga>,
    #[serde(skip_serializing_if = "Option::is_none")]
    upapada: Option<UpapadadArgs>,
}

#[derive(Serialize, Deserialize)]
struct UpapadadArgs {
    stem: Option<String>,
    linga: Option<Linga>,
    vibhakti: Option<Vibhakti>,
    vacana: Option<Vacana>,
}

// rust-wasm does not support enums, so fake enum-like behavior through a struct with optional
// fields.
//
// The API expects that exactly one field is set. Otherwise, the API will throw an error.
#[derive(Serialize, Deserialize)]
struct PratipadikaArgs {
    basic: Option<String>,
    nyap: Option<String>,
    krdanta: Option<KrdantaArgs>,
    taddhitanta: Option<TaddhitantaArgsInner>,
}

#[derive(Serialize, Deserialize)]
struct TaddhitantaArgsInner {
    stem: String,
    taddhita: Taddhita,
}

#[derive(Serialize, Deserialize)]
struct SubantaArgs {
    pratipadika: PratipadikaArgs,
    linga: Linga,
    vibhakti: Vibhakti,
    vacana: Vacana,
}

#[derive(Serialize, Deserialize)]
struct TinantaArgs {
    dhatu: DhatuArgs,
    lakara: Lakara,
    prayoga: Prayoga,
    purusha: Purusha,
    vacana: Vacana,
    skip_at_agama: bool,
    pada: Option<DhatuPada>,
}

#[derive(Serialize, Deserialize)]
struct TaddhitantaArgs {
    pratipadika: PratipadikaArgs,
    taddhita: Taddhita,
}

/// Shorthand for result type
pub type Result<T> = std::result::Result<T, Error>;

impl DhatuArgs {
    fn into_rust(self) -> Result<Dhatu> {
        let mut dhatu: Dhatu;
        if let Some(aupadeshika) = self.aupadeshika {
            let aupadeshika_slp = Slp1String::from(aupadeshika)?;
            let Some(gana) = self.gana else {
                error("[vidyut] Missing gana");
                return Err(Error::missing_required_field("gana"));
            };
            dhatu = match self.antargana {
                Some(antargana) => Dhatu::mula_with_antargana(aupadeshika_slp, gana, antargana),
                None => Dhatu::mula(aupadeshika_slp, gana),
            }
        } else if let Some(pratipadikaargs) = self.pratipadika {
            let pratipadika = match *pratipadikaargs {
                PratipadikaArgs {
                    basic: Some(basic),
                    nyap: None,
                    krdanta: None,
                    taddhitanta: None,
                } => Pratipadika::basic(Slp1String::from(basic)?),
                PratipadikaArgs {
                    basic: None,
                    nyap: Some(nyap),
                    krdanta: None,
                    taddhitanta: None,
                } => Pratipadika::nyap(Slp1String::from(nyap).expect("ok")),
                PratipadikaArgs {
                    basic: None,
                    nyap: None,
                    krdanta: Some(krt),
                    taddhitanta: None,
                } => Pratipadika::Krdanta(Box::new(krt.into_rust()?)),
                _ => {
                    error("[vidyut] Error: invalid pratipadika for nama-dhatu");
                    return Err(Error::missing_required_field(
                        "pratipadika (exactly one of basic, nyap, krdanta)",
                    ));
                }
            };

            dhatu = Dhatu::nama(pratipadika, self.nama_sanadi);
        } else {
            error("[vidyut] Error: pratipadika or aupadeshika required");
            return Err(Error::missing_required_field(
                "pratipadika or aupadeshika required",
            ));
        }
        dhatu = dhatu
            .with_prefixes(&self.prefixes)
            .with_sanadi(&self.sanadi);

        Ok(dhatu)
    }
}

impl KrdantaArgs {
    fn into_rust(self) -> Result<Krdanta> {
        let dhatu: Dhatu = self.dhatu.into_rust()?;
        let mut builder = Krdanta::builder().dhatu(dhatu);

        if let Some(unadi) = self.unadi {
            builder = builder.krt(unadi);
        } else if let Some(krt) = self.krt {
            builder = builder.krt(krt);
        }
        if let Some(la) = self.lakara {
            builder = builder.lakara(la);
        }
        if let Some(prayoga) = self.prayoga {
            builder = builder.prayoga(prayoga);
        }
        if let Some(upapada) = self.upapada {
            if let Some(stem_val) = upapada.stem {
                let (Some(linga), Some(vibhakti), Some(vacana)) =
                    (upapada.linga, upapada.vibhakti, upapada.vacana)
                else {
                    error("[vidyut] Missing upapada linga, vibhakti or vacana");
                    return Err(Error::missing_required_field("upapada"));
                };
                let pratipadika = Pratipadika::basic(Slp1String::from(stem_val)?);

                let subanta = Subanta::new(pratipadika, linga, vibhakti, vacana);
                builder = builder.upapada(subanta);
            }
        }
        builder.build()
    }
}

impl SubantaArgs {
    fn into_rust(self) -> Result<Subanta> {
        let pratipadika = match self.pratipadika {
            PratipadikaArgs {
                basic: Some(basic),
                nyap: None,
                krdanta: None,
                taddhitanta: None,
            } => Pratipadika::basic(Slp1String::from(basic)?),
            PratipadikaArgs {
                basic: None,
                nyap: Some(nyap),
                krdanta: None,
                taddhitanta: None,
            } => Pratipadika::nyap(Slp1String::from(nyap).expect("ok")),
            PratipadikaArgs {
                basic: None,
                nyap: None,
                krdanta: Some(krt),
                taddhitanta: None,
            } => Pratipadika::Krdanta(Box::new(krt.into_rust()?)),
            PratipadikaArgs {
                basic: None,
                nyap: None,
                krdanta: None,
                taddhitanta: Some(tad),
            } => {
                let base = Pratipadika::basic(Slp1String::from(tad.stem).expect("ok"));
                Pratipadika::Taddhitanta(Box::new(Taddhitanta::new(base, tad.taddhita)))
            }
            // TODO: improve error handling, remove placeholder
            _ => Pratipadika::basic(Slp1String::from("doza").expect("ok")),
        };
        Subanta::builder()
            .pratipadika(pratipadika)
            .linga(self.linga)
            .vacana(self.vacana)
            .vibhakti(self.vibhakti)
            .build()
    }
}

impl TinantaArgs {
    fn into_rust(self) -> Result<Tinanta> {
        let mut args = Tinanta::builder()
            .dhatu(self.dhatu.into_rust()?)
            .lakara(self.lakara)
            .prayoga(self.prayoga)
            .purusha(self.purusha)
            .vacana(self.vacana)
            .skip_at_agama(self.skip_at_agama);
        if let Some(pada) = self.pada {
            args = args.pada(pada);
        }
        args.build()
    }
}

impl TaddhitantaArgs {
    fn into_rust(self) -> Result<Taddhitanta> {
        let pratipadika = match self.pratipadika {
            PratipadikaArgs {
                basic: Some(basic),
                nyap: None,
                krdanta: None,
                taddhitanta: None,
            } => Pratipadika::basic(Slp1String::from(basic)?),
            PratipadikaArgs {
                basic: None,
                nyap: Some(nyap),
                krdanta: None,
                taddhitanta: None,
            } => Pratipadika::nyap(Slp1String::from(nyap).expect("ok")),
            PratipadikaArgs {
                basic: None,
                nyap: None,
                krdanta: Some(krt),
                taddhitanta: None,
            } => Pratipadika::Krdanta(Box::new(krt.into_rust()?)),
            _ => Pratipadika::basic(Slp1String::from("doza").expect("ok")),
        };
        Ok(Taddhitanta::new(pratipadika, self.taddhita))
    }
}

/// WebAssembly API for vidyut-prakriya.
///
/// Within reason, we have tried to mimic a native JavaScript API. At some point, we wish to
/// support optional arguments, perhaps by using `Reflect`.
#[wasm_bindgen]
pub struct Vidyut {
    /// The dhatupatha used to resolve dhatus in Lisp expressions. See `loadDhatupatha`.
    dhatupatha: RefCell<Option<Dhatupatha>>,
}

#[wasm_bindgen]
impl Vidyut {
    /// Creates a new API manager.
    ///
    /// This constructor is not called `new` because `new` is a reserved word in JavaScript.
    pub fn init() -> Self {
        // Logs panics to the console. Without this, panics are logged as "RuntimeError:
        // Unreachable executed", which is not useful.
        console_error_panic_hook::set_once();

        Self {
            dhatupatha: RefCell::new(None),
        }
    }

    /// Loads the dhatupatha (the text of `dhatupatha.tsv`) that `evaluateLisp` uses to resolve a
    /// dhatu whose svara markers were left out. Returns false if the text is not valid.
    #[allow(non_snake_case)]
    pub fn loadDhatupatha(&self, tsv: &str) -> bool {
        match Dhatupatha::from_text(tsv) {
            Ok(d) => {
                *self.dhatupatha.borrow_mut() = Some(d);
                true
            }
            Err(_) => false,
        }
    }

    /// Returns the antargana of each dhatu in the loaded dhatupatha that has one, as a list of
    /// `{ code, name, label }`. The list is empty if no dhatupatha is loaded.
    #[allow(non_snake_case)]
    pub fn dhatuAntarganas(&self) -> JsValue {
        let borrowed = self.dhatupatha.borrow();
        let list: Vec<WebDhatuAntargana> = match borrowed.as_ref() {
            Some(d) => d
                .iter()
                .filter_map(|e| {
                    let a = e.dhatu().antargana()?;
                    Some(WebDhatuAntargana {
                        code: e.code().to_string(),
                        name: format!("{:?}", a),
                        label: a.as_str().to_string(),
                    })
                })
                .collect(),
            None => Vec::new(),
        };
        serde_wasm_bindgen::to_value(&list).expect("wasm")
    }

    /// Returns the values that an expression accepts in its enum-valued slots (krts, taddhitas,
    /// lakaras, ...), so that an editor can suggest them.
    #[allow(non_snake_case)]
    pub fn lispCompletions(&self) -> JsValue {
        let c = lisp::completions();
        let web = WebCompletions {
            krts: c.krts,
            taddhitas: c.taddhitas,
            lakaras: c.lakaras,
            prayogas: c.prayogas,
            purushas: c.purushas,
            vacanas: c.vacanas,
            vibhaktis: c.vibhaktis,
            lingas: c.lingas,
            ganas: c.ganas,
            antarganas: c.antarganas,
            sanadis: c.sanadis,
            nama_sanadis: c.nama_sanadis,
            samasa_types: c.samasa_types,
            krt_arthas: c.krt_arthas,
            taddhita_arthas: c.taddhita_arthas,
            dhatu_arthas: c.dhatu_arthas,
            stri_arthas: c.stri_arthas,
            samasa_arthas: c.samasa_arthas,
            gati_padas: c
                .gati_padas
                .into_iter()
                .map(|(word, sutra)| WebWordSutra { word, sutra })
                .collect(),
            taddhita_artha_sutras: c
                .taddhita_artha_sutras
                .into_iter()
                .map(|(word, sutra)| WebWordSutra { word, sutra })
                .collect(),
            qac_kr_words: c
                .qac_kr_words
                .into_iter()
                .map(|(word, sutra)| WebWordSutra { word, sutra })
                .collect(),
        };
        serde_wasm_bindgen::to_value(&web).expect("wasm")
    }

    /// Evaluates a Lisp-style expression (see `vyakarana_lisp_wrap`) and returns a
    /// `WebEvaluation`. Errors are returned in the `error` field.
    #[allow(non_snake_case)]
    pub fn evaluateLisp(&self, input: &str) -> JsValue {
        let v = Vyakarana::new();
        let borrowed = self.dhatupatha.borrow();
        let empty;
        let dhatupatha = match borrowed.as_ref() {
            Some(d) => d,
            None => {
                empty = Dhatupatha::from_text("code\tdhatu\tartha").expect("valid header");
                &empty
            }
        };
        let evaluator = lisp::LispEvaluator::new(&v, dhatupatha);
        let result = match evaluator.evaluate_str(input) {
            Ok(e) => to_web_evaluation(e),
            Err(e) => WebEvaluation::from_error(e),
        };
        serde_wasm_bindgen::to_value(&result).expect("wasm")
    }

    /// Encodes a Lisp expression (SLP1) as a short, tamper-evident string. Returns
    /// `{ value, error }`: `value` is the string, or null if the expression cannot be encoded.
    #[allow(non_snake_case)]
    pub fn encodeLisp(&self, expression: &str) -> JsValue {
        let result = WebCodecResult::new(codec::encode_expression(expression));
        serde_wasm_bindgen::to_value(&result).expect("wasm")
    }

    /// Decodes a string made by `encodeLisp` into the canonical Lisp expression (SLP1). Returns
    /// `{ value, error }`: `value` is the expression, or null (and `error` is set) if the string
    /// is not valid or was changed.
    #[allow(non_snake_case)]
    pub fn decodeLisp(&self, encoded: &str) -> JsValue {
        let result = WebCodecResult::new(codec::decode_expression(encoded));
        serde_wasm_bindgen::to_value(&result).expect("wasm")
    }

    /// Wrapper for `Vyakarana::derive_krdantas`.
    #[allow(non_snake_case)]
    pub fn deriveKrdantas(&self, val: JsValue) -> JsValue {
        let js_args: KrdantaArgs = serde_wasm_bindgen::from_value(val).expect("invalid arguments");

        match js_args.into_rust() {
            Ok(args) => {
                let v = Vyakarana::new();
                let mut prakriyas = v.derive_krdantas(&args);
                prakriyas.sort_by_key(|p| p.text());
                prakriyas.dedup_by_key(|p| p.text());

                let web_prakriyas = to_web_prakriyas(&prakriyas);
                serde_wasm_bindgen::to_value(&web_prakriyas).expect("wasm")
            }
            Err(_) => {
                error("[vidyut] Derivation error");
                serde_wasm_bindgen::to_value(&Vec::<WebPrakriya>::new()).expect("wasm")
            }
        }
    }

    /// Returns the names (`puM`, `strI`, `napuMsaka`) of the lingas in which the krdanta of `val`
    /// (`KrdantaArgs`) is shown as a subanta. See `Krt::krdanta_lingas`.
    #[allow(non_snake_case)]
    pub fn krdantaLingas(&self, val: JsValue) -> JsValue {
        let js_args: KrdantaArgs = serde_wasm_bindgen::from_value(val).expect("invalid arguments");
        let lingas: Vec<String> = match js_args.into_rust() {
            Ok(krdanta) => krdanta
                .krt()
                .krdanta_lingas()
                .iter()
                .map(|x| x.as_str().to_string())
                .collect(),
            Err(_) => Vec::new(),
        };
        serde_wasm_bindgen::to_value(&lingas).expect("wasm")
    }

    /// Returns the expression `(sup (:kft ...) LINGA)` for the krdanta of `val` (`KrdantaArgs`),
    /// or `null` if it cannot be written. `linga` is `puM`, `strI` or `napuMsaka`.
    #[allow(non_snake_case)]
    pub fn krdantaSubantaLisp(&self, val: JsValue, linga: &str) -> JsValue {
        let js_args: KrdantaArgs = serde_wasm_bindgen::from_value(val).expect("invalid arguments");
        let Ok(krdanta) = js_args.into_rust() else {
            return JsValue::NULL;
        };
        let Some(linga) = [Linga::Pum, Linga::Stri, Linga::Napumsaka]
            .into_iter()
            .find(|x| x.as_str() == linga)
        else {
            return JsValue::NULL;
        };
        match lisp::subanta_lisp(&krdanta, linga) {
            Some(text) => JsValue::from_str(&text),
            None => JsValue::NULL,
        }
    }

    /// Wrapper for `Vyakarana::derive_dhatus`.
    #[allow(non_snake_case)]
    pub fn deriveDhatus(&self, val: JsValue) -> JsValue {
        let v = Vyakarana::new();
        let js_args: DhatuArgs = serde_wasm_bindgen::from_value(val).expect("invalid arguments");

        match js_args.into_rust() {
            Ok(args) => {
                let prakriyas = v.derive_dhatus(&args);
                let web_prakriyas = to_web_prakriyas(&prakriyas);
                serde_wasm_bindgen::to_value(&web_prakriyas).expect("wasm")
            }
            Err(_) => {
                error("[vidyut] Derivation error");
                serde_wasm_bindgen::to_value(&Vec::<WebPrakriya>::new()).expect("wasm")
            }
        }
    }

    /// Wrapper for `Vyakarana::derive_subantas`.
    #[allow(non_snake_case)]
    pub fn deriveSubantas(&self, val: JsValue) -> JsValue {
        let v = Vyakarana::new();
        let js_args: SubantaArgs = serde_wasm_bindgen::from_value(val).expect("invalid arguments");

        match js_args.into_rust() {
            Ok(args) => {
                let prakriyas = v.derive_subantas(&args);
                let web_prakriyas = to_web_prakriyas(&prakriyas);
                serde_wasm_bindgen::to_value(&web_prakriyas).expect("wasm")
            }
            Err(_) => {
                error("[vidyut] Derivation error");
                serde_wasm_bindgen::to_value(&Vec::<WebPrakriya>::new()).expect("wasm")
            }
        }
    }

    /// Wrapper for `Vyakarana::derive_tinantas`.
    ///
    /// TODO: how might we reduce the number of arguments here?
    #[allow(non_snake_case)]
    pub fn deriveTinantas(&self, val: JsValue) -> JsValue {
        let v = Vyakarana::new();
        let js_args: TinantaArgs = serde_wasm_bindgen::from_value(val).expect("invalid arguments");

        match js_args.into_rust() {
            Ok(args) => {
                let prakriyas = v.derive_tinantas(&args);
                let web_prakriyas = to_web_prakriyas(&prakriyas);
                serde_wasm_bindgen::to_value(&web_prakriyas).expect("wasm")
            }
            Err(_) => {
                error("[vidyut] Derivation error");
                serde_wasm_bindgen::to_value(&Vec::<WebPrakriya>::new()).expect("wasm")
            }
        }
    }

    /// Wrapper for `Vyakarana::derive_taddhitantas`.
    #[allow(non_snake_case)]
    pub fn deriveTaddhitantas(&self, val: JsValue) -> JsValue {
        let v = Vyakarana::new();
        let js_args: TaddhitantaArgs =
            serde_wasm_bindgen::from_value(val).expect("invalid arguments");

        match js_args.into_rust() {
            Ok(args) => {
                let prakriyas = v.derive_taddhitantas(&args);
                let web_prakriyas = to_web_prakriyas(&prakriyas);
                serde_wasm_bindgen::to_value(&web_prakriyas).expect("wasm")
            }
            Err(_) => {
                error("[vidyut] Derivation error");
                serde_wasm_bindgen::to_value(&Vec::<WebPrakriya>::new()).expect("wasm")
            }
        }
    }

    /// Wrapper for `Vyakarana::derive_stryantas`.
    #[allow(non_snake_case)]
    pub fn deriveStryantas(&self, val: JsValue) -> JsValue {
        let v = Vyakarana::new();
        let js_args: PratipadikaArgs = match serde_wasm_bindgen::from_value(val) {
            Ok(args) => args,
            Err(e) => {
                error(&format!("[vidyut] deriveStryantas parse error: {:?}", e));
                return serde_wasm_bindgen::to_value(&Vec::<WebPrakriya>::new()).expect("wasm");
            }
        };

        let pratipadika = match js_args {
            PratipadikaArgs {
                basic: Some(basic),
                nyap: None,
                krdanta: None,
                taddhitanta: None,
            } => Pratipadika::basic(Slp1String::from(basic).expect("ok")),
            PratipadikaArgs {
                basic: None,
                nyap: None,
                krdanta: Some(krt),
                taddhitanta: None,
            } => match krt.into_rust() {
                Ok(k) => Pratipadika::Krdanta(Box::new(k)),
                Err(e) => {
                    error(&format!("[vidyut] Krdanta conversion error: {:?}", e));
                    return serde_wasm_bindgen::to_value(&Vec::<WebPrakriya>::new()).expect("wasm");
                }
            },
            _ => {
                error("[vidyut] Invalid pratipadika args for stryantas");
                return serde_wasm_bindgen::to_value(&Vec::<WebPrakriya>::new()).expect("wasm");
            }
        };

        let prakriyas = v.derive_stryantas(&pratipadika);
        let web_prakriyas = to_web_prakriyas(&prakriyas);
        serde_wasm_bindgen::to_value(&web_prakriyas).expect("wasm")
    }
}

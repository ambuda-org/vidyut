//! Lisp-style expressions: evaluation, completions and the short encoded form.
use crate::prakriya::args::PyLinga;
use crate::prakriya::{data, py_repr_string, PySource};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use vidyut_prakriya::vyakarana_lisp_codec as codec;
use vidyut_prakriya::vyakarana_lisp_wrap as lisp;
use vidyut_prakriya::Vyakarana;

/// One term of a `DerivationStep`.
#[pyclass(name = "DerivationTerm", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyDerivationTerm {
    /// The text of this term in SLP1.
    text: String,
    /// Whether this term was changed from the previous step.
    was_changed: bool,
    /// How a display can join this term to a neighbour: `previous`, `next` or empty.
    joins: String,
    /// Whether this term is an agama.
    is_agama: bool,
    /// The samjnas of this term, as SLP1 names.
    samjnas: Vec<String>,
    /// The names in `samjnas` that this step added.
    added_samjnas: Vec<String>,
    /// The names that this term lost in this step.
    removed_samjnas: Vec<String>,
}

#[pymethods]
impl PyDerivationTerm {
    fn __repr__(&self) -> String {
        format!("DerivationTerm(text={})", py_repr_string(&self.text))
    }
}

/// A term that a step elided, or an elided term that a step gave a samjna.
#[pyclass(name = "ElidedTerm", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyElidedTerm {
    /// The number of terms in the step's `result` that come before this one.
    position: usize,
    /// The text that the term had before this step elided it, or `None` if it was already elided.
    text: Option<String>,
    /// The samjnas of this term, as SLP1 names.
    samjnas: Vec<String>,
    /// The names in `samjnas` that this step added.
    added_samjnas: Vec<String>,
    /// The names that this term lost in this step.
    removed_samjnas: Vec<String>,
}

#[pymethods]
impl PyElidedTerm {
    fn __repr__(&self) -> String {
        format!("ElidedTerm(position={})", self.position)
    }
}

/// One step of a `Derivation`.
#[pyclass(name = "DerivationStep", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyDerivationStep {
    /// The text that the rule comes from.
    source: PySource,
    /// The code of the rule, such as `6.1.77`. Blank for a debug annotation.
    code: String,
    /// The non-empty terms of the result.
    result: Vec<PyDerivationTerm>,
    /// The elided terms that this step elided or gave a samjna.
    elided: Vec<PyElidedTerm>,
    /// Whether any term, including an elided one, was changed from the previous step.
    any_changed: bool,
    /// Whether this step applied an optional rule that the derivation accepted.
    is_choice: bool,
    /// Whether this step is a debug annotation rather than a rule.
    is_debug: bool,
    /// Whether this step is the first after a part of the word that was derived on its own.
    fragment_start: bool,
    /// If this step is the first after a samasa that was derived on its own, the text of that
    /// samasa.
    finished_base: Option<String>,
    /// If this step added a taddhita that applies in a particular sense, the label of that sense.
    taddhita_artha: Option<String>,
}

#[pymethods]
impl PyDerivationStep {
    fn __repr__(&self) -> String {
        let terms: Vec<_> = self.result.iter().map(|t| t.text.as_str()).collect();
        format!(
            "DerivationStep(source={}, code={}, result={})",
            self.source.__repr__(),
            py_repr_string(&self.code),
            py_repr_string(&terms.join(" + "))
        )
    }
}

/// A dhatu that a derivation uses.
#[pyclass(name = "DhatuInfo", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyDhatuInfo {
    /// The dhatu's aupadeshika form.
    upadesha: String,
    /// The meanings of the dhatu in the dhatupatha, separated by slashes. Empty if the
    /// dhatupatha does not list the dhatu.
    artha: String,
}

#[pymethods]
impl PyDhatuInfo {
    fn __repr__(&self) -> String {
        format!(
            "DhatuInfo(upadesha={}, artha={})",
            py_repr_string(&self.upadesha),
            py_repr_string(&self.artha)
        )
    }
}

/// A derived form and its history.
#[pyclass(name = "Derivation", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyDerivation {
    /// The final text in SLP1.
    text: String,
    /// The steps of this derivation.
    history: Vec<PyDerivationStep>,
    /// The derivations of the stems that this derivation is built on.
    bases: Vec<PyDerivation>,
    /// The dhatus that this derivation starts from. A dhatu that one of `bases` already lists is
    /// not listed again.
    dhatus: Vec<PyDhatuInfo>,
}

#[pymethods]
impl PyDerivation {
    fn __repr__(&self) -> String {
        format!("Derivation(text={})", py_repr_string(&self.text))
    }
}

/// A table of forms: one row per row label and one column per column label.
#[pyclass(name = "Table", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyTable {
    /// The label of each row.
    row_labels: Vec<String>,
    /// The label of each column.
    col_labels: Vec<String>,
    /// `cells[row][col]` is the distinct forms in that cell.
    cells: Vec<Vec<Vec<String>>>,
    /// `derivations[row][col][k]` is the derivation of `cells[row][col][k]`.
    derivations: Vec<Vec<Vec<PyDerivation>>>,
}

#[pymethods]
impl PyTable {
    fn __repr__(&self) -> String {
        format!(
            "Table(rows={}, cols={})",
            self.row_labels.len(),
            self.col_labels.len()
        )
    }
}

/// A section of a `Block`. It has either a table or a list of derivations.
#[pyclass(name = "Section", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PySection {
    /// A heading, or `None`.
    heading: Option<String>,
    /// The table of forms, or `None` if this section lists derivations.
    table: Option<PyTable>,
    /// The derivations. Empty if this section is a table.
    derivations: Vec<PyDerivation>,
}

#[pymethods]
impl PySection {
    fn __repr__(&self) -> String {
        match &self.table {
            Some(t) => format!("Section(table={})", t.__repr__()),
            None => format!("Section(derivations={})", self.derivations.len()),
        }
    }
}

/// The output for one base (a pratipadika or dhatu).
#[pyclass(name = "Block", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyBlock {
    /// A title, set only if there is more than one block.
    title: Option<String>,
    /// The sections, in order.
    sections: Vec<PySection>,
}

#[pymethods]
impl PyBlock {
    fn __repr__(&self) -> String {
        format!("Block(sections={})", self.sections.len())
    }
}

/// A step in the vigraha-vakya of a samasa.
#[pyclass(name = "VigrahaStep", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyVigrahaStep {
    /// The forms of the samasa that this step breaks down.
    samasa: Vec<String>,
    /// Its vigraha-vakyas.
    vigrahas: Vec<String>,
    /// The linga, if the samasa has one.
    linga: Option<PyLinga>,
}

#[pymethods]
impl PyVigrahaStep {
    fn __repr__(&self) -> String {
        format!(
            "VigrahaStep(samasa={})",
            py_repr_string(&self.samasa.join("/"))
        )
    }
}

/// The result of `Vyakarana.evaluate`.
#[pyclass(name = "Evaluation", module = "prakriya", get_all, eq)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PyEvaluation {
    /// Warnings, such as for an expression that has no forms.
    warnings: Vec<String>,
    /// The output, in order.
    blocks: Vec<PyBlock>,
    /// The vigraha-vakya of a samasa. Empty for any other expression.
    vigraha: Vec<PyVigrahaStep>,
}

#[pymethods]
impl PyEvaluation {
    fn __repr__(&self) -> String {
        format!("Evaluation(blocks={})", self.blocks.len())
    }
}

fn to_strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

fn to_source(source: &str) -> PySource {
    match source {
        "ashtadhyayi" => PySource::Ashtadhyayi,
        "dhatupatha" => PySource::Dhatupatha,
        "kashika" => PySource::Kashika,
        "kaumudi" => PySource::Kaumudi,
        "linganushasanam" => PySource::Linganushasana,
        "phit" => PySource::Phit,
        "unadi" => PySource::Unadipatha,
        "varttika" => PySource::Varttika,
        _ => PySource::Anyatra,
    }
}

fn to_py_step(step: &lisp::Step) -> PyDerivationStep {
    let result = (0..step.terms.len())
        .map(|i| {
            let samjnas = &step.samjnas[i];
            PyDerivationTerm {
                text: step.terms[i].clone(),
                was_changed: step.changed[i],
                joins: step.joins[i].clone(),
                is_agama: step.agama[i],
                samjnas: to_strings(&samjnas.samjnas),
                added_samjnas: to_strings(&samjnas.added),
                removed_samjnas: to_strings(&samjnas.removed),
            }
        })
        .collect();
    let elided = step
        .elided
        .iter()
        .map(|e| PyElidedTerm {
            position: e.position,
            text: e.samjnas.elided_text.clone(),
            samjnas: to_strings(&e.samjnas.samjnas),
            added_samjnas: to_strings(&e.samjnas.added),
            removed_samjnas: to_strings(&e.samjnas.removed),
        })
        .collect();
    PyDerivationStep {
        source: to_source(&step.source),
        code: step.code.clone(),
        result,
        elided,
        any_changed: step.any_changed,
        is_choice: step.is_choice,
        is_debug: step.is_debug,
        fragment_start: step.fragment_start,
        finished_base: step.finished_base.clone(),
        taddhita_artha: step.taddhita_artha.clone(),
    }
}

fn to_py_derivation(d: &lisp::Derivation) -> PyDerivation {
    PyDerivation {
        text: d.text.clone(),
        history: d.steps.iter().map(to_py_step).collect(),
        bases: d.bases.iter().map(to_py_derivation).collect(),
        dhatus: d
            .dhatus
            .iter()
            .map(|x| PyDhatuInfo {
                upadesha: x.upadesha.clone(),
                artha: x.artha.clone(),
            })
            .collect(),
    }
}

fn to_py_section(section: &lisp::Section) -> PySection {
    let (table, derivations) = match &section.body {
        lisp::SectionBody::Table(t) => {
            let table = PyTable {
                row_labels: t.row_labels.clone(),
                col_labels: t.col_labels.clone(),
                cells: t.cells.clone(),
                derivations: t
                    .derivations
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|cell| cell.iter().map(to_py_derivation).collect())
                            .collect()
                    })
                    .collect(),
            };
            (Some(table), Vec::new())
        }
        lisp::SectionBody::Derivations(ds) => (None, ds.iter().map(to_py_derivation).collect()),
    };
    PySection {
        heading: section.heading.clone(),
        table,
        derivations,
    }
}

/// Evaluates `expression` with the bundled dhatupatha.
pub fn evaluate(v: &Vyakarana, expression: &str) -> PyResult<PyEvaluation> {
    let evaluator = lisp::LispEvaluator::new(v, data::dhatupatha());
    let result = evaluator
        .evaluate_str(expression)
        .map_err(PyValueError::new_err)?;

    Ok(PyEvaluation {
        warnings: result.warnings,
        blocks: result
            .blocks
            .iter()
            .map(|block| PyBlock {
                title: block.title.clone(),
                sections: block.sections.iter().map(to_py_section).collect(),
            })
            .collect(),
        vigraha: result
            .vigraha
            .into_iter()
            .map(|step| PyVigrahaStep {
                samasa: step.samasa,
                vigrahas: step.vigrahas,
                linga: step.linga.map(|x| x.into()),
            })
            .collect(),
    })
}

/// The values that an expression accepts in its enum-valued slots. All values are in SLP1.
#[pyclass(name = "Completions", module = "prakriya", get_all)]
pub struct PyCompletions {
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
    /// The sanadi-pratyayas that a `:nAmaDAtu` takes directly.
    nama_sanadis: Vec<String>,
    samasa_types: Vec<String>,
    krt_arthas: Vec<String>,
    taddhita_arthas: Vec<String>,
    dhatu_arthas: Vec<String>,
    stri_arthas: Vec<String>,
    samasa_arthas: Vec<String>,
    /// The words that `(gati WORD)` takes, each with the rule that makes it a gati.
    gati_padas: Vec<(String, String)>,
    /// The words that `(gati qAc WORD)` takes, each with its rule.
    qac_kr_words: Vec<(String, String)>,
    /// Labels of `taddhita_arthas`, each with the rule that introduces the meaning.
    taddhita_artha_sutras: Vec<(String, String)>,
}

/// Returns the values that the expression grammar accepts, for editors that suggest them.
#[pyfunction]
pub fn completions() -> PyCompletions {
    let c = lisp::completions();
    PyCompletions {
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
        gati_padas: c.gati_padas,
        qac_kr_words: c.qac_kr_words,
        taddhita_artha_sutras: c.taddhita_artha_sutras,
    }
}

/// Encodes an SLP1 expression as a short, tamper-evident string.
///
/// Raises `ValueError` if the expression cannot be encoded.
#[pyfunction]
pub fn encode_expression(expression: &str) -> PyResult<String> {
    codec::encode_expression(expression).map_err(|e| PyValueError::new_err(e.to_string()))
}

/// Decodes a string made by `encode_expression` into the canonical SLP1 expression.
///
/// Raises `ValueError` if the string is not valid or was changed.
#[pyfunction]
pub fn decode_expression(encoded: &str) -> PyResult<String> {
    codec::decode_expression(encoded).map_err(|e| PyValueError::new_err(e.to_string()))
}

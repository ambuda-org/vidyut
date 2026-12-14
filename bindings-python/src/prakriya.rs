use crate::kosha::entries::{PyDhatuEntry, PyPadaEntry, PyPratipadikaEntry};
use crate::macro_utils::py_only_enum;
use pyo3::exceptions::{PyFileNotFoundError, PyValueError};
use pyo3::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;
use vidyut_prakriya::args::{Pratipadika, Subanta, Tinanta};
use vidyut_prakriya::{Dhatupatha, Vyakarana};
use vidyut_prakriya::{Prakriya, Step};

pub mod args;
pub mod data;
pub mod expression;
pub mod morph;
use args::*;
use expression::PyEvaluation;

/// Renders a string Pythonically.
fn py_repr_string(text: &str) -> String {
    if text.contains('\'') {
        format!("{:?}", text)
    } else {
        format!("'{}'", text)
    }
}

/// Renders a boolean Pythonically.
fn py_repr_bool(val: bool) -> &'static str {
    if val {
        "True"
    } else {
        "False"
    }
}

/// Defines the source of some rule.
#[pyclass(name = "Source", eq, ord, frozen, hash)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PySource {
    Ashtadhyayi,
    Dhatupatha,
    Kashika,
    Kaumudi,
    Linganushasana,
    Phit,
    Unadipatha,
    Varttika,
    Anyatra,
}
py_only_enum!(
    PySource,
    Source,
    {
        Ashtadhyayi => "azwADyAyI",
        Dhatupatha => "DAtupAWaH",
        Kashika => "kASikA",
        Kaumudi => "kOmudI",
        Linganushasana => "liNgAnuSAsanam",
        Phit => "PiwsUtrARi",
        Unadipatha => "uRAdipAWaH",
        Varttika => "vArttikAH",
        Anyatra => "anyatra"
    }
);

/// A sutra from the Ashtadhyayi or a related text.
///
/// Example::
///
///     s = Sutra(source=Source.Ashtadhyayi, code='1.1.1', text='vfdDirAdEc')
#[pyclass(name = "Sutra", get_all, eq, ord)]
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct PySutra {
    /// The source text that this sutra comes from.
    source: PySource,
    /// The code that represents this sutra.
    code: String,
    /// The text of this sutra. All sutra text is in the SLP1 encoding scheme.
    text: String,
}

#[pymethods]
impl PySutra {
    #[new]
    fn new(source: PySource, code: String, text: String) -> Self {
        Self { source, code, text }
    }

    fn __repr__(&self) -> String {
        format!(
            "Sutra(source={}, code={}, text={})",
            self.source.__repr__(),
            py_repr_string(&self.code),
            py_repr_string(&self.text)
        )
    }
}

#[pyclass(name = "Term", eq, get_all, ord)]
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct PyTerm {
    /// The text of this term in SLP1 transliteration.
    text: String,
    /// Whether or not this term was changed.
    was_changed: bool,
}

#[pymethods]
impl PyTerm {
    #[new]
    #[pyo3(signature = (text, was_changed = false))]
    fn new(text: String, was_changed: bool) -> Self {
        Self { text, was_changed }
    }

    fn __repr__(&self) -> String {
        format!(
            "Term({}, was_changed={})",
            py_repr_string(&self.text),
            py_repr_bool(self.was_changed),
        )
    }
}

/// A step in the derivation.
#[pyclass(name = "Step", eq, get_all, ord)]
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct PyStep {
    /// The source of the rule that was applied. This is almost always `Source.Ashtadhyayi`, but
    /// some derivations may use rules from other sources (e.g. the Dhatupatha).
    pub source: PySource,
    /// The ID of the rule that was applied, e.g. "3.1.68". Most rules are from the Ashtadhyayi,
    /// but a small number of rules are from other sources. See the `source` attribute to learn
    /// where a rule has come from.
    pub code: String,
    /// The terms produced by this result.
    pub result: Vec<PyTerm>,
}

#[pymethods]
impl PyStep {
    #[new]
    fn new(source: PySource, code: String, result: Vec<PyTerm>) -> Self {
        Self {
            source,
            code,
            result,
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Step(source={}, code={}, result=[{}])",
            self.source.__repr__(),
            py_repr_string(&self.code),
            self.result
                .iter()
                .map(|x| x.__repr__())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// A derivation.
#[pyclass(name = "Prakriya", get_all)]
pub struct PyPrakriya {
    /// The final output of the derivation.
    ///
    /// `text` is an SLP1 string.
    pub text: String,
    /// All of the steps that were applied during the derivation.
    pub history: Vec<PyStep>,
}

fn to_py_history(history: &[Step]) -> Vec<PyStep> {
    use vidyut_prakriya::Rule;

    history
        .iter()
        .map(|x| {
            let (source, code) = match x.rule() {
                Rule::Ashtadhyayi(s) => (PySource::Ashtadhyayi, s),
                Rule::Dhatupatha(s) => (PySource::Dhatupatha, s),
                Rule::Kashika(s) => (PySource::Kashika, s),
                Rule::Kaumudi(s) => (PySource::Kaumudi, s),
                Rule::Linganushasana(s) => (PySource::Linganushasana, s),
                Rule::Phit(s) => (PySource::Phit, s),
                Rule::Unadipatha(s) => (PySource::Unadipatha, s),
                Rule::Varttika(s) => (PySource::Varttika, s),
                Rule::Anyatra(s) => (PySource::Anyatra, s),
            };

            PyStep {
                source,
                code: code.to_string(),
                result: x
                    .result()
                    .iter()
                    .map(|t| PyTerm {
                        text: t.text().to_string(),
                        was_changed: t.was_changed(),
                    })
                    .collect(),
            }
        })
        .collect()
}

fn to_py_prakriyas(prakriyas: Vec<Prakriya>) -> Vec<PyPrakriya> {
    prakriyas
        .into_iter()
        .map(|p| PyPrakriya {
            text: p.text(),
            history: to_py_history(p.history()),
        })
        .collect()
}

/// An entry in the Dhatupatha.
#[pyclass(name = "DhatupathaEntry", eq, ord)]
#[derive(Eq, Ord, PartialEq, PartialOrd)]
pub struct PyDhatupathaEntry {
    /// The numeric code associated with this dhatu.
    ///
    /// If you are using the linguistic data that comes with Vidyut, this code is consistent with
    /// the codes used by ashtadhyayi.com.
    #[pyo3(get)]
    code: String,
    /// The dhatu itself.
    #[pyo3(get)]
    dhatu: PyDhatu,
    /// The meaning of this dhatu.
    #[pyo3(get)]
    artha: String,
}

#[pymethods]
impl PyDhatupathaEntry {
    #[new]
    fn new(code: String, dhatu: PyDhatu, artha: String) -> Self {
        Self { code, dhatu, artha }
    }

    fn __repr__(&self) -> String {
        format!(
            "Entry(code={}, dhatu={}, artha={})",
            py_repr_string(&self.code),
            self.dhatu.__repr__(),
            py_repr_string(&self.artha)
        )
    }
}

/// The files that `load_sutras` reads, with the source of the rules in each.
const SUTRA_FILES: [(PySource, &str); 8] = [
    (PySource::Ashtadhyayi, "sutrapatha.tsv"),
    (PySource::Dhatupatha, "dhatupatha-ganasutras.tsv"),
    (PySource::Kashika, "kashika.tsv"),
    (PySource::Kaumudi, "kaumudi.tsv"),
    (PySource::Linganushasana, "linganushasanam.tsv"),
    (PySource::Phit, "phit-sutras.tsv"),
    (PySource::Unadipatha, "unadipatha.tsv"),
    (PySource::Varttika, "varttikas.tsv"),
];

/// Parses a two-column TSV of rules, which has a header row.
fn parse_sutras(source: PySource, filename: &str, text: &str) -> PyResult<Vec<PySutra>> {
    text.lines()
        .skip(1)
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            match fields[..] {
                [code, text] => Ok(PySutra::new(source, code.to_string(), text.to_string())),
                _ => Err(PyValueError::new_err(format!(
                    "Could not parse `{}`",
                    filename
                ))),
            }
        })
        .collect()
}

/// Returns the text of the rule `code` from `source`, or `None` if it is not known.
///
/// `source` and `code` are those of a `Step` or `DerivationStep`. The text is in SLP1.
#[pyfunction]
pub fn rule_text(source: PySource, code: &str) -> Option<String> {
    static RULES: OnceLock<HashMap<(PySource, String), String>> = OnceLock::new();

    // Some rules of other sources carry their text in the code, after a comma.
    if source == PySource::Anyatra {
        return code.split(',').nth(1).map(str::to_string);
    }
    let rules = RULES.get_or_init(|| {
        SUTRA_FILES
            .iter()
            .flat_map(|(source, filename)| {
                let text = data::bundled(filename).expect("bundled");
                parse_sutras(*source, filename, text).expect("the bundled rules are valid")
            })
            .map(|s| ((s.source, s.code), s.text))
            .collect()
    });
    // A unadi code can have a suffix after a colon.
    let code = match source {
        PySource::Unadipatha => code.split(':').next().unwrap_or(code),
        _ => code,
    };
    rules.get(&(source, code.to_string())).cloned()
}

/// Provides an interface to various data files.
///
/// By default, this uses the data files that are compiled into the package.
#[pyclass(name = "Data")]
pub struct PyData(Option<PathBuf>);

impl PyData {
    /// Returns the text of `filename`, either from our directory or from the bundled files.
    fn read(&self, filename: &str) -> PyResult<String> {
        match &self.0 {
            Some(dir) => {
                let path = dir.join(filename);
                std::fs::read_to_string(&path).map_err(|e| {
                    // Keep the kind, which decides the Python exception, and name the file.
                    let message = format!("Could not read '{}': {}", path.display(), e);
                    std::io::Error::new(e.kind(), message).into()
                })
            }
            None => Ok(data::bundled(filename).expect("bundled").to_string()),
        }
    }
}

#[pymethods]
impl PyData {
    /// Create a new interface to the data files.
    ///
    /// If `path` is `None`, use the data files that are compiled into the package. Otherwise,
    /// `path` is a directory that contains `dhatupatha.tsv` and the rule files.
    ///
    /// `dhatupatha.tsv` is a 3-column TSV with columns `code`, `dhatu`, and `artha`.
    ///
    /// - `code` should be a number in the format "X.Y", such as "01.0001".
    ///
    /// - `dhatu` should be the dhatu`s aupadeshika form transliterated as SLP1.
    ///   Svaras and nasal vowels must be indicated explictly.
    ///
    /// - `artha` is an arbitrary string.
    ///
    /// Exceptions:
    ///
    /// - :exc:`FileNotFoundError` if `path` does not exist.
    #[new]
    #[pyo3(signature = (path=None))]
    pub fn new(path: Option<PathBuf>) -> PyResult<Self> {
        if let Some(path) = &path {
            if !path.exists() {
                let message = format!("No such file: '{}'", path.display());
                return Err(PyFileNotFoundError::new_err(message));
            }
        }
        Ok(Self(path))
    }

    /// Return all entries defined in the Dhatupatha.
    ///
    /// Exceptions:
    ///
    /// - :exc:`ValueError` if the function cannot parse the input file.
    pub fn load_dhatu_entries(&self) -> PyResult<Vec<PyDhatupathaEntry>> {
        let parsed;
        let dhatupatha = match &self.0 {
            Some(dir) => {
                let path = dir.join("dhatupatha.tsv");
                parsed = Dhatupatha::from_path(&path).map_err(|e| {
                    PyValueError::new_err(format!(
                        "Could not parse file '{}'. Error was: `{}`",
                        path.display(),
                        e
                    ))
                })?;
                &parsed
            }
            None => data::dhatupatha(),
        };

        Ok(dhatupatha
            .iter()
            .map(|entry| PyDhatupathaEntry {
                code: entry.code().to_string(),
                dhatu: entry.dhatu().clone().into(),
                artha: entry.artha().to_string(),
            })
            .collect())
    }

    /// Return all sutras used as rules.
    ///
    /// Sutras come from various sources, including:
    ///
    /// - the gana-sutras in the Dhatupatha
    /// - the Ashtadhyayi
    /// - the Unadipatha
    /// - various varttikas
    pub fn load_sutras(&self) -> PyResult<Vec<PySutra>> {
        let mut sutras = Vec::new();
        for (source, filename) in &SUTRA_FILES {
            sutras.extend(parse_sutras(*source, filename, &self.read(filename)?)?);
        }
        Ok(sutras)
    }
}

#[derive(FromPyObject)]
pub enum Derivable {
    Dhatu(PyDhatu),
    Pratipadika(PyPratipadika),
    Pada(PyPada),
    DhatuEntry(PyDhatuEntry),
    PratipadikaEntry(PyPratipadikaEntry),
    PadaEntry(PyPadaEntry),
}

/// An interface to the rules of the Ashtadhyayi.
///
/// Options:
///
/// - `log_steps` (default: ``True``) -- If set, log each step in the prakriya. Disable this if you
///   want extra speed.
/// - `is_chandasi` (default: ``False``) -- If set, use rules tagged with *chandasi*, *mantre*,
///   etc.
/// - `use_svaras` (default: ``False``) -- If set, use rules that add svaras to the output.
/// - `nlp_mode` (default: ``False``) -- If set, preserve the final `s`/`r` of words. This behavior
///   is useful for certain applications in natural language processing.
#[pyclass(name = "Vyakarana")]
#[derive(Default)]
pub struct PyVyakarana(Vyakarana);

impl PyVyakarana {
    fn derive_dhatus(&self, dhatu: &PyDhatu) -> Vec<PyPrakriya> {
        let args = dhatu.as_ref();
        let results = self.0.derive_dhatus(args);
        to_py_prakriyas(results)
    }

    /// Return all pratipadikas that can be derived from the given arguments.
    ///
    /// This function is meant mainly for krdantas and taddhitantas. If a pratipadika cannot be
    /// derived, the function returns an empty list.
    fn derive_pratipadikas(&self, pratipadika: &PyPratipadika) -> Vec<PyPrakriya> {
        let args = pratipadika.as_ref();
        match args {
            Pratipadika::Basic(_b) => {
                let results = self.0.derive_pratipadikas(args);
                to_py_prakriyas(results)
            }
            Pratipadika::Krdanta(k) => {
                let results = self.0.derive_krdantas(k);
                to_py_prakriyas(results)
            }
            Pratipadika::Taddhitanta(t) => {
                let results = self.0.derive_taddhitantas(t);
                to_py_prakriyas(results)
            }
            Pratipadika::Stryanta(s) => {
                let results = self.0.derive_stryantas(s.as_ref().clone());
                to_py_prakriyas(results)
            }
            _ => Vec::new(),
        }
    }

    /// Return all padas that can be derived from the given arguments.
    fn derive_padas(&self, pada: PyPada) -> Vec<PyPrakriya> {
        match pada {
            PyPada::Subanta {
                pratipadika,
                linga,
                vibhakti,
                vacana,
            } => {
                let args = if let (Some(li), Some(vi), Some(va)) = (linga, vibhakti, vacana) {
                    Subanta::new(pratipadika.as_ref(), li.into(), vi.into(), va.into())
                } else {
                    Subanta::avyaya(pratipadika.as_ref())
                };
                let results = self.0.derive_subantas(&args);
                to_py_prakriyas(results)
            }
            PyPada::Tinanta {
                dhatu,
                prayoga,
                lakara,
                purusha,
                vacana,
                dhatu_pada,
                skip_at_agama,
            } => {
                let mut tin_args = Tinanta::builder()
                    .dhatu(dhatu.as_rust().clone())
                    .prayoga(prayoga.into())
                    .purusha(purusha.into())
                    .vacana(vacana.into())
                    .lakara(lakara.into())
                    .skip_at_agama(skip_at_agama);

                if let Some(pada) = dhatu_pada {
                    tin_args = tin_args.pada(pada.into());
                }

                let tin_args = tin_args.build().expect("should have all required fields");

                let results = self.0.derive_tinantas(&tin_args);
                to_py_prakriyas(results)
            }
        }
    }
}

#[pymethods]
impl PyVyakarana {
    /// Create an interface to the system.
    ///
    /// Options:
    /// - `log_steps` (default: `True`) -- If set, log each step in the prakriya. Disable this if
    ///     you want extra speed.
    /// - `is_chandasi` (default: `False`) -- If set, use rules tagged with *chandasi*, *mantre*,
    ///     etc.
    /// - `use_svaras` (default: `False`) -- If set, use rules that add svaras to the output.
    /// - `nlp_mode` (default: `False`) -- If set, preserve the final `s`/`r` of words. This
    ///     behavior is useful for certain applications in natural language processing.
    #[new]
    #[pyo3(signature = (*, log_steps=true, is_chandasi=false, use_svaras=false, nlp_mode=false))]
    pub fn new(log_steps: bool, is_chandasi: bool, use_svaras: bool, nlp_mode: bool) -> Self {
        Self(
            Vyakarana::builder()
                .log_steps(log_steps)
                .is_chandasi(is_chandasi)
                .use_svaras(use_svaras)
                .nlp_mode(nlp_mode)
                .build(),
        )
    }

    fn __repr__(&self) -> String {
        #[allow(unused)]
        fn repr_py_bool(v: bool) -> &'static str {
            if v {
                "True"
            } else {
                "False"
            }
        }
        format!("Vyakarana()")
    }

    /// Return all prakriyas that can be derived from the input arguments.
    ///
    /// `args` must be one of the following types:
    ///
    /// - :class:`~vidyut.prakriya.Dhatu`
    /// - :class:`~vidyut.prakriya.Pratipadika`
    /// - :class:`~vidyut.prakriya.Pada`
    /// - :class:`~vidyut.kosha.DhatuEntry`
    /// - :class:`~vidyut.kosha.PratipadikaEntry`
    /// - :class:`~vidyut.kosha.PadaEntry`
    ///
    /// Exceptions:
    ///
    /// - :exc:`TypeError` if `args` is not one of the types above.
    ///
    /// Results are returned as a list of :class:`~vidyut.prakriya.Prakriya` objects.
    pub fn derive(&self, args: Derivable) -> PyResult<Vec<PyPrakriya>> {
        let ret = match args {
            Derivable::Dhatu(d) => self.derive_dhatus(&d),
            Derivable::Pratipadika(p) => self.derive_pratipadikas(&p),
            Derivable::Pada(p) => self.derive_padas(p),
            Derivable::DhatuEntry(d) => self.derive_dhatus(&d.to_prakriya_args()),
            Derivable::PratipadikaEntry(p) => self.derive_pratipadikas(&p.to_prakriya_args()?),
            Derivable::PadaEntry(p) => self.derive_padas(p.to_prakriya_args()?),
        };
        Ok(ret)
    }

    /// Evaluate an SLP1 expression, such as ``(tiN (:DAtu (BU BvAdi)) (la~w kartari))``.
    ///
    /// Expressions can describe compounds, sentences and chains of derivations that `derive`
    /// cannot. A dhatu can be written without its svaras, since it is looked up in the bundled
    /// dhatupatha.
    ///
    /// Exceptions:
    ///
    /// - :exc:`ValueError` if the expression is not valid.
    pub fn evaluate(&self, expression: &str) -> PyResult<PyEvaluation> {
        expression::evaluate(&self.0, expression)
    }
}

/*!
Manages the derivation state.

Users interested in understanding this module should start by reading the comments on the
`Prakriya` struct, which manages a derivation from start to finish.
*/
use crate::args::{Agama as A, Artha, Linga, TaddhitaArtha};
use crate::core::{PrakriyaTag, PrakriyaTag as PT, Tag, Term, TermView};
use crate::sounds::Set;
use enumset::{enum_set, EnumSet};

/// A simple string label for some rule in the grammar.
pub type Code = &'static str;

/// A rule decision.
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Decision {
    /// Indicates that a rule was accepted during the derivation.
    Accept,
    /// Indicates that a rule was declined during the derivation.
    Decline,
}

/// A rule applied in the *prakriyā*.
///
/// Most of a derivation's rules come directly from the Ashtadhyayi. But, some derivations use
/// rules from other sources. We use this model to clearly define where different rules come from.
#[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub enum Rule {
    /// A sutra from the Ashtadhyayi.
    ///
    /// Format: `<adhyaya>.<pada>.<sutra>`
    Ashtadhyayi(&'static str),
    /// A varttika on the Ashtadhyayi.
    ///
    /// Format: `<adhyaya>.<pada>.<sutra>.<varttika>`
    Varttika(&'static str),
    /// A sutra from the Dhatupatha.
    ///
    /// Format: `<gana>.<sutra>`
    Dhatupatha(&'static str),
    /// A sutra from the Unadipatha.
    ///
    /// Format: `<gana>.<sutra>`
    Unadipatha(&'static str),
    /// A sutra from the Paniniya-Linganushasanam.
    ///
    /// Format: `<sutra>`
    Linganushasana(&'static str),
    /// A sutra from the Phit Sutras.
    ///
    /// Format: `<gana>.<sutra>`
    Phit(&'static str),
    /// A comment in the Kashika-vrtti on a specific sutra.
    ///
    /// Format: `<adhyaya>.<pada>.<sutra>`
    Kashika(&'static str),
    /// A quotation from the Vaiyakarana-siddhanta-kaumudi.
    ///
    /// Format: `<sutra>`
    Kaumudi(&'static str),
    /// An escape link to other references,
    ///
    /// Format: `<description _no_commas>, <link>`
    Anyatra(&'static str),
}

impl Rule {
    /// The string representation of this rule.
    ///
    /// # Example
    ///
    /// ```
    /// # use vidyut_prakriya::*;
    /// let rule = Rule::Ashtadhyayi("1.1.1");
    /// assert_eq!(rule.code(), "1.1.1");
    /// ```
    pub fn code(&self) -> &'static str {
        match self {
            Self::Ashtadhyayi(x) => x,
            Self::Varttika(x) => x,
            Self::Dhatupatha(x) => x,
            Self::Unadipatha(x) => x,
            Self::Linganushasana(x) => x,
            Self::Phit(x) => x,
            Self::Kashika(x) => x,
            Self::Kaumudi(x) => x,
            Self::Anyatra(x) => x,
        }
    }

    /// Returns the name of the rule source in SLP1.
    ///
    /// # Example
    ///
    /// ```
    /// # use vidyut_prakriya::*;
    /// let rule = Rule::Ashtadhyayi("1.1.1");
    /// assert_eq!(rule.source_name(), "azwADyAyI");
    /// ```
    pub fn source_name(&self) -> &'static str {
        match self {
            Self::Ashtadhyayi(_) => "azwADyAyI",
            Self::Dhatupatha(_) => "DAtupAWaH",
            Self::Kashika(_) => "kASikA",
            Self::Kaumudi(_) => "kOmudI",
            Self::Linganushasana(_) => "liNgAnuSAsanam",
            Self::Phit(_) => "PiwsUtrARi",
            Self::Unadipatha(_) => "uRAdipAWaH",
            Self::Varttika(_) => "vArttikAH",
            Self::Anyatra(_) => "anyatra",
        }
    }
}

// Since Ashtadhyayi rules are by far the most common, assume by default that static strings refer
// to rules in the Ashtadhyayi.
impl From<&'static str> for Rule {
    fn from(id: &'static str) -> Rule {
        Rule::Ashtadhyayi(id)
    }
}

/// Represents a step of the derivation.
///
/// A `Step` records both which rule was applied and the result of applying that rule. As of now,
/// we record a result as a simple `String`. In the future, we hope to convert `Step` into a richer
/// structure with more information about the specific change. For example, we might explicitly
/// indicate which term in the result was changed, which kind of rule was replied, and whether this
/// rule was optional.
#[derive(Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub struct Step {
    rule: Rule,
    result: Vec<StepTerm>,
    taddhita_artha: Option<TaddhitaArtha>,
    /// The pada tags (`Atmanepada`, `Parasmaipada`) that the prakriya has after this step.
    pada: EnumSet<PrakriyaTag>,
    /// Whether this step changed `pada`.
    pada_changed: bool,
}

impl Step {
    /// The rule that produced the current step.
    pub fn rule(&self) -> Rule {
        self.rule
    }

    /// If this step added a taddhita by a sutra or varttika that applies in a particular sense,
    /// that sense.
    pub fn taddhita_artha(&self) -> Option<TaddhitaArtha> {
        self.taddhita_artha
    }

    /// The result of applying `rule`.
    pub fn result(&self) -> &[StepTerm] {
        &self.result
    }

    /// Whether this step decided the pada of the prakriya (it added `Atmanepada` or
    /// `Parasmaipada`). Such a rule, such as 1.3.68 or 1.3.78, changes no term, so a display that
    /// shows only the steps that change a term should also show this step.
    pub fn pada_changed(&self) -> bool {
        self.pada_changed
    }

    /// Whether this step changed any term or decided the pada of the prakriya.
    pub fn any_changed(&self) -> bool {
        self.pada_changed || self.result.iter().any(|t| t.was_changed())
    }
}

/// One of the terms in the derivation.
#[derive(Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub struct StepTerm {
    text: String,
    // NOTE: keep `tags` private.
    tags: EnumSet<Tag>,
    was_changed: bool,
    joins: &'static str,
    is_agama: bool,
}

impl StepTerm {
    /// The current text of this term.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the term was changed in the current step.
    pub fn was_changed(&self) -> bool {
        self.was_changed
    }

    /// How a display can join this term to a neighbour: `"previous"` for an Aadesha (`iya~N`,
    /// `uva~N`, ...) or an Agama that follows its host, `"next"` for a wit Agama (such as `iw`)
    /// that precedes its host, and `""` for any other term.
    pub fn joins(&self) -> &'static str {
        self.joins
    }

    /// Whether the term is an Agama. A display can mark an Agama off from its host.
    pub fn is_agama(&self) -> bool {
        self.is_agama
    }
}

/// The samjnas and it-markers of one term of a step, as SLP1 names.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TermSamjnas {
    /// The names that the term has.
    pub samjnas: Vec<&'static str>,
    /// The names in `samjnas` that this step added.
    pub added: Vec<&'static str>,
    /// The names that the term lost in this step.
    pub removed: Vec<&'static str>,
    /// If this step elided the term, the text that it had before.
    pub elided_text: Option<String>,
}

fn samjna_labels(tags: EnumSet<Tag>) -> Vec<&'static str> {
    tags.iter().filter_map(|t| t.samjna_label()).collect()
}

/// Returns, for each term of `cur`, the index of the term of `prev` that it comes from, or `None`
/// for a new term.
///
/// Steps do not record where their terms come from, so this is a best guess: it pairs the terms in
/// order, so that the pairs are as alike as possible.
fn match_terms(prev: &[StepTerm], cur: &[StepTerm]) -> Vec<Option<usize>> {
    // How alike two terms are. Any two terms may pair, since a substitution can change both the
    // text and the tags.
    let likeness = |a: &StepTerm, b: &StepTerm| -> usize {
        let common = (a.tags & b.tags).len();
        let all = (a.tags | b.tags).len().max(1);
        let same_text = if a.text == b.text { 100 } else { 0 };
        1 + same_text + 100 * common / all
    };

    let (n, m) = (prev.len(), cur.len());
    // best[i][j] is the best total for `prev[i..]` and `cur[j..]`.
    let mut best = vec![vec![0; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let pair = likeness(&prev[i], &cur[j]) + best[i + 1][j + 1];
            best[i][j] = pair.max(best[i + 1][j]).max(best[i][j + 1]);
        }
    }

    let mut ret = vec![None; m];
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if best[i][j] == likeness(&prev[i], &cur[j]) + best[i + 1][j + 1] {
            ret[j] = Some(i);
            i += 1;
            j += 1;
        } else if best[i][j] == best[i + 1][j] {
            i += 1;
        } else {
            j += 1;
        }
    }
    ret
}

/// Returns the samjnas of each term of each step of `history`, with the changes from the previous
/// step. Debug steps have none.
pub(crate) fn history_samjnas(history: &[Step]) -> Vec<Vec<TermSamjnas>> {
    let mut prev: &[StepTerm] = &[];
    history
        .iter()
        .map(|step| {
            if step.rule == Rule::Ashtadhyayi("    ") {
                return vec![TermSamjnas::default(); step.result.len()];
            }
            let ret = step
                .result
                .iter()
                .zip(match_terms(prev, &step.result))
                .map(|(term, i_prev)| {
                    let old = i_prev.map_or(EnumSet::new(), |i| prev[i].tags);
                    let elided_text = i_prev
                        .map(|i| &prev[i].text)
                        .filter(|text| term.text.is_empty() && !text.is_empty())
                        .cloned();
                    TermSamjnas {
                        elided_text,
                        samjnas: samjna_labels(term.tags),
                        added: samjna_labels(term.tags - old),
                        removed: samjna_labels(old - term.tags),
                    }
                })
                .collect();
            prev = &step.result;
            ret
        })
        .collect()
}

/// Records whether an optional rule was accepted or declined.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuleChoice {
    /// Rule Ashtadhyayi, vartika or other ...
    pub rule: Rule,
    /// Decision : Accept or Decline the above rule
    pub decision: Decision,
}

impl RuleChoice {
    /// The rule for which we made a decision.
    pub fn rule(&self) -> Rule {
        self.rule
    }

    /// The decision made.
    pub fn decision(&self) -> Decision {
        self.decision
    }
}

/// Configuration options that affect how a `Prakriya` behaves during the derivation.
#[derive(Clone, Default, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) struct Config {
    pub rule_choices: Vec<RuleChoice>,
    pub log_steps: bool,
    pub is_chandasi: bool,
    pub use_svaras: bool,
    pub nlp_mode: bool,
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }
}

#[derive(Clone, Copy, Default, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(crate) enum Stage {
    #[default]
    DhatuPrep,
    Pada,
    Vakya,
    Error,
}

/// Models a Paninian derivation.
///
/// A derivation has two main parts: a *state* that describes what terms are present in the
/// derivation and a *history* that records which rules the derivation has used so far.
///
///
/// # State
///
/// `Prakriya` manages the derivation state with a `Vec<Term>` that explicitly models all parts of
/// the derivation. Each `Term` is essentially a string that has been annotated with rich metadata.
/// `Prakriya` also contains important metadata that applies across the entire derivation (as
/// opposed to a specific term), such as whether the derivation as a whole expresses a certain
/// meaning condition.
///
/// `Term` has an unstable API and is not ready to be exposed publicly. For details on what `Term`
/// contains, see the crate-internal `term` module.
///
///
/// # History
///
/// `Prakriya` manages the history state with a `Vec<Step>` that record which rules have been
/// applied and with which results. In addition, it manages a `Vec<RuleChoice>` that records which
/// optional rules the derivation has encountered and which choices the derivation has made for
/// those rules.
///
/// `Prakriya` also records various config options from the `Vyakarana` object that created it.
/// For example, we might want the derivation to use *chandasi* rules, or we might wish to block
/// such rules. Or, we might want to skip history logging so that we can generate words more
/// quickly.
#[derive(Clone, Default, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Prakriya {
    terms: Vec<Term>,
    pub(crate) stage: Stage,
    tags: EnumSet<PrakriyaTag>,
    history: Vec<Step>,
    artha: Option<Artha>,
    pub(crate) config: Config,
    pub(crate) rule_choices: Vec<RuleChoice>,
    /// Whether any term in this prakriya belongs to a finished base (see `absorb`).
    has_siddha: bool,
    /// Set when `run` or `run_at` declined to apply a rule because it would have changed a
    /// settled pair. `optionally` reads and clears this flag.
    was_vetoed: bool,
    /// Whether rules may currently change settled pairs. See `allowing_settled_changes`.
    settled_exempt: bool,
    /// The indexes in `history` where a base that was derived in isolation ends (see
    /// `mark_base_end`).
    base_ends: Vec<usize>,
    /// The indexes in `history` where a fragment that was derived on its own (a krdanta or a
    /// taddhitanta) starts or ends (see `mark_fragment_break`).
    fragment_ends: Vec<usize>,
    /// The indexes in `terms` of the last term of each pada of a vakya (see `mark_pada_end`).
    pada_ends: Vec<usize>,
    /// The indexes in `terms` of the terms whose initial `a` was dropped (see `mark_avagraha`).
    avagraha_at: Vec<usize>,
    /// The indexes in `terms` of the terms that a vowel sandhi changed together with the term
    /// before them (see `mark_joined`).
    joined_at: Vec<usize>,
    /// The prakriyas of the padas of a vakya, each derived on its own (see `add_pada_prakriya`).
    pada_prakriyas: Vec<Prakriya>,
}

/// Public API
/// ==========
impl Prakriya {
    /// Returns a string representation of the current derivation state. If the derivation is
    /// complete, `text()` will thus represent the derivation's final output.
    pub fn text(&self) -> String {
        let mut ret = String::from("");
        if self.config.use_svaras {
            for t in &self.terms {
                ret.push_str(&t.text_with_svaras().replace('\\', ""));
            }
        } else {
            for t in &self.terms {
                ret.push_str(&t.text);
            }
        }
        ret
    }

    /// Returns the lingas that the derivation has assigned to its output, in the order puM, strI,
    /// napuMsaka. The result is empty if no rule has set a linga, which means that the linga is
    /// not known (as for most uṇādi words).
    pub fn lingas(&self) -> Vec<Linga> {
        [
            (PT::Pum, Linga::Pum),
            (PT::Stri, Linga::Stri),
            (PT::Napumsaka, Linga::Napumsaka),
        ]
        .into_iter()
        .filter(|(tag, _)| self.tags.contains(*tag))
        .map(|(_, linga)| linga)
        .collect()
    }

    /// Returns all the optional rules that were encountered during the derivation and whether
    /// they were accepted or rejected.
    pub fn rule_choices(&self) -> &[RuleChoice] {
        &self.rule_choices
    }

    /// Returns all the rules that were applied during the derivation and the output of each
    /// step. If history logging has been disabled on `Vyakarana`, then `history()` will return
    /// an empty `Vec`.
    pub fn history(&self) -> &[Step] {
        &self.history
    }

    /// (unstable) Returns the indexes in `history()` where a base that was derived in isolation
    /// ends. The steps before such an index derive the base, and the steps after it use the base.
    pub fn base_ends(&self) -> &[usize] {
        &self.base_ends
    }

    /// (unstable) Returns the indexes in `history()` where a fragment that was derived on its own
    /// (a krdanta or a taddhitanta) starts or ends. The step at such an index starts something
    /// new, so a caller can show a break before it.
    pub fn fragment_ends(&self) -> &[usize] {
        &self.fragment_ends
    }

    /// (experimental) Returns the semantic condition (artha) under which this derivation was
    /// created.
    pub fn artha(&self) -> Option<Artha> {
        self.artha
    }
}

/// Private API
/// ===========
///
/// `Prakriya` has a rich API that we have designed under two main constraints:
///
/// 1. We want a concise way to model the thousands of rules in the Ashtadhyayi and its related
///    texts. This API helps not only with our ability to implement rules quickly but also with readability.
///
/// 2. We want a compositional API that lets us model various combinations of optionality, scope
///    (i.e. over a term or over a prakriya), and complexity (i.e. a single rule or a block of
///    rules).
///
/// The main method for mutating the derivation is `run`, which applies an arbitrary change to the
/// prakriya then record the change in the derivation history. We also provide `run_at` as a
/// conveninece method to change just one term. We manage optional rules with an `optionally`
/// method that works as follows:
///
/// ```rust,ignore
/// # use vidyut_prakriya::{Prakriya, PrakriyaTag};
/// // Mark that `prakriya` contains a dhatu that should accept an atmanepada-pratyaya.
/// prakriya.optionally("1.2.3", |rule, p| {
///     p.run(rule, |p| p.add_tag(PrakriyaTag::Atmanepada));
/// })
/// ```
///
/// For convenience, we have also defined `optional_run` and `optional_run_at`.
impl Prakriya {
    // Constructors
    // ------------

    /// Creates an empty prakriya.
    pub(crate) fn new() -> Self {
        Prakriya {
            terms: Vec::new(),
            stage: Stage::Pada,
            tags: EnumSet::new(),
            history: Vec::new(),
            artha: None,
            config: Config::new(),
            rule_choices: Vec::new(),
            has_siddha: false,
            was_vetoed: false,
            settled_exempt: false,
            base_ends: Vec::new(),
            fragment_ends: Vec::new(),
            pada_ends: Vec::new(),
            avagraha_at: Vec::new(),
            joined_at: Vec::new(),
            pada_prakriyas: Vec::new(),
        }
    }

    /// Creates an empty prakriya with the given config options.
    pub(crate) fn with_config(config: Config) -> Self {
        let mut p = Prakriya::new();
        p.config = config;
        p
    }

    // Accessors
    // ---------

    /// Returns the number of terms in the prakriya.
    pub(crate) fn len(&self) -> usize {
        self.terms.len()
    }

    /// Returns all terms.
    pub(crate) fn terms(&self) -> &[Term] {
        &self.terms
    }

    /// Returns all terms mutably.
    pub(crate) fn terms_mut(&mut self) -> &mut Vec<Term> {
        &mut self.terms
    }

    /// Returns a reference to the `Term` at the given index or `None` if the index is out of
    /// bounds.
    pub(crate) fn get(&self, i: usize) -> Option<&Term> {
        self.terms.get(i)
    }

    /// Returns a mutable reference to the `Term` at the given index or `None` if the index is out
    /// of bounds.
    pub(crate) fn get_mut(&mut self, i: usize) -> Option<&mut Term> {
        self.terms.get_mut(i)
    }

    /// Returns the term at index `i` if it matches the condition in `filter` or `None` if the term
    /// does not exist or fails the condition.
    pub(crate) fn get_if(&self, i: usize, filter: impl Fn(&Term) -> bool) -> Option<&Term> {
        if let Some(t) = self.get(i) {
            if filter(t) {
                return Some(t);
            }
        }
        None
    }

    pub(crate) fn sound_set(&self) -> Set {
        let mut ret = Set::new();
        for t in self.terms() {
            for c in t.chars() {
                ret.add(c);
            }
        }
        ret
    }

    // Views
    // -----

    pub(crate) fn view(&self, start: usize, end: usize) -> Option<TermView> {
        TermView::new(self.terms(), start, end)
    }

    /// Creates a pada view whose last index is `i_end`.
    pub(crate) fn pada(&self, i_end: usize) -> Option<TermView> {
        let t = self.get(i_end)?;
        if t.is_pada() {
            TermView::new(self.terms(), 0, i_end)
        } else {
            None
        }
    }

    /// Creates a nyApu/pratipadika view whose last index is `i_end`.
    ///
    /// The pratipadika-samjna technically does not include the nyApu-pratyayas. But, most rules
    /// that deal with pratipadikas also want access to terms ending in nyAp-pratyayas per rule
    /// 4.1.2 (NyAp-prAtipadikAt). So, this method returns both pratipadikas and nyApu-antas.
    pub(crate) fn nyapu_pratipadika(&self, i_end: usize) -> Option<TermView> {
        let t = self.get(i_end)?;
        // Also include dhatus with Bha tag (e.g. `han` in kvip-krdanta declension).
        if t.is_pratipadika_or_nyapu() || (t.is_dhatu() && t.has_tag(Tag::Bha)) {
            TermView::new(self.terms(), 0, i_end)
        } else {
            None
        }
    }

    /// Creates a pratyaya view whose first index is `i_start`.
    ///
    /// (This is a legacy API.)
    pub(crate) fn pratyaya(&self, i_start: usize) -> Option<TermView> {
        TermView::with_start(self.terms(), i_start)
    }

    // Properties
    // ----------

    pub(crate) fn is_karmadharaya(&self) -> bool {
        self.has_tag(PT::Karmadharaya)
    }

    /// Returns whether the given prakriya express bhAve/karmani prayoga.
    pub(crate) fn is_bhave_or_karmani(&self) -> bool {
        self.has_tag_in(&[PT::Bhave, PT::Karmani])
    }

    /// Returns whether the term at the given index can be called "pada".
    ///
    /// A term X can be called `pada` iff:
    /// - X has the pada-samjna;
    /// - there is a term Y with the pada-samjna such that X comes before Y and all terms between X
    ///   and Y are empty.
    ///
    /// Exception: a nama-dhatu base (e.g. `muRq` in `muRqa + Ric`) is followed by an empty sup, but
    /// `Ric` still follows that sup, so the base does not end a pada. To find `Ric`, we look past
    /// any agamas that come before it (e.g. `pu~k`). We also count `Ric` when it is present but
    /// empty, since a later rule such as 6.4.51 may have deleted it; otherwise the base would
    /// wrongly become a pada after that point (e.g. `p` in `tvA + p + Ric` would undergo 8.2.39).
    /// Other empty terms are ignored.
    ///
    /// This exception applies to `Ric` only: `kyac`, `kyaN` and `kAmyac` attach to a subanta, so
    /// their base is a pada.
    pub(crate) fn is_pada(&self, i: usize) -> bool {
        if let Some(t) = self.get(i) {
            if t.is_pada() {
                true
            } else {
                for (k, t) in self.terms[i + 1..].iter().enumerate() {
                    if t.is_empty() {
                        if t.is_pada() {
                            // Only the empty terms so far. Skip empty terms and agamas, then
                            // check what follows.
                            let nic_follows = self.terms[i + 1 + k + 1..]
                                .iter()
                                .find(|t| !t.is_agama() && (!t.is_empty() || t.is_nic()))
                                .is_some_and(|t| t.is_nic());
                            if !nic_follows {
                                return true;
                            }
                            // A Nic follows this pada marker, so keep looking for a later pada
                            // marker (the pada of a krdanta built on a Nic, such as `gardaB`).
                        }
                    } else {
                        return false;
                    }
                }
                false
            }
        } else {
            false
        }
    }

    // Index lookup
    // ------------

    /// Returns the index of the first `Term` that matches the predicate function `f` or `None` if
    /// no such term exists.
    pub(crate) fn find_first_where(&self, f: impl Fn(&Term) -> bool) -> Option<usize> {
        for (i, t) in self.terms.iter().enumerate() {
            if f(t) {
                return Some(i);
            }
        }
        None
    }

    /// Returns the index of the first `Term` that has the given tag or `None` if no such term
    /// exists.
    pub(crate) fn find_first_with_tag(&self, tag: Tag) -> Option<usize> {
        self.find_first_where(|t| t.has_tag(tag))
    }

    pub(crate) fn find_prev_where(
        &self,
        index: usize,
        filter: impl Fn(&Term) -> bool,
    ) -> Option<usize> {
        for i in (0..index).rev() {
            let t = &self.terms[i];
            if filter(t) {
                return Some(i);
            }
        }
        None
    }

    pub(crate) fn find_next_where(
        &self,
        index: usize,
        filter: impl Fn(&Term) -> bool,
    ) -> Option<usize> {
        for i in (index + 1)..self.terms.len() {
            let t = &self.terms[i];
            if filter(t) {
                return Some(i);
            }
        }
        None
    }

    /// Finds the index of the pratyaya that follows the anga at the given `index`.
    pub(crate) fn find_next_anga_pratyaya(&self, index: usize) -> Option<TermView> {
        for i in (index + 1)..self.terms.len() {
            let t = &self.terms[i];
            if t.is_pratyaya() {
                if !t.is_lupta() {
                    let i_start = if self.has(i - 1, |t| t.is_agama() && t.has_tag(Tag::wit)) {
                        i - 1
                    } else {
                        i
                    };

                    return TermView::new(self.terms(), i_start, i);
                }
            } else if !t.is_agama() {
                break;
            }
        }
        None
    }

    pub(crate) fn prev_not_empty(&self, index: usize) -> Option<usize> {
        self.find_prev_where(index, |t| !t.is_empty())
    }

    pub(crate) fn next_not_empty(&self, index: usize) -> Option<usize> {
        self.find_next_where(index, |t| !t.is_empty())
    }

    pub(crate) fn find_last_where(&self, func: impl Fn(&Term) -> bool) -> Option<usize> {
        for (i, t) in self.terms.iter().enumerate().rev() {
            if func(t) {
                return Some(i);
            }
        }
        None
    }

    /// Returns the index of the dhatu that this prakriya derives.
    ///
    /// A krdanta can have an upapada that is itself a krdanta, such as `ko` in `kovida`. The
    /// upapada is derived in this prakriya, and its dhatu keeps the `Dhatu` tag. But it ends at its
    /// own `Sup` term, and the dhatu we derive starts after that term. (A `Sup` that has no dhatu
    /// before it, or that is lupta, belongs to the base of a nama-dhatu and is not such a term.)
    pub(crate) fn find_dhatu(&self) -> Option<usize> {
        let i_last = self.find_last_with_tag(Tag::Dhatu)?;
        let i_first = self.find_first_with_tag(Tag::Dhatu)?;
        let start = self.terms[..i_last]
            .iter()
            .rposition(|t| t.has_tag(Tag::Sup) && !t.is_lupta())
            .filter(|&i| i > i_first)
            .map_or(i_first, |i| i + 1);
        (start..=i_last).find(|&i| self.terms[i].has_tag(Tag::Dhatu))
    }

    /// Returns the index of the last `Term` that has the given tag or `None` if no such term
    /// exists.
    pub(crate) fn find_last_with_tag(&self, tag: Tag) -> Option<usize> {
        for (i, t) in self.terms.iter().enumerate().rev() {
            if t.has_tag(tag) {
                return Some(i);
            }
        }
        None
    }

    /// Sets the penultimate sound within the range `[start, end]` to the given value.
    pub(crate) fn set_upadha_within_range(&mut self, start: usize, end: usize, sub: char) {
        debug_assert!(start <= end);

        let mut cur = 0;
        let nth_rev = 1;
        for t in self.terms[start..=end].iter_mut().rev() {
            for (i_char, _) in t.text.bytes().enumerate().rev() {
                if cur == nth_rev {
                    let mut buf: [u8; 4] = [0; 4];
                    let sub_str: &str = sub.encode_utf8(&mut buf);
                    t.text.replace_range(i_char..=i_char, sub_str);
                    return;
                }
                cur += 1;
            }
        }
    }

    // Filters
    // -------

    /// Returns whether a term exists at `index` and matches the condition in `filter`.
    pub(crate) fn has(&self, index: usize, filter: impl Fn(&Term) -> bool) -> bool {
        if let Some(t) = self.get(index) {
            filter(t)
        } else {
            false
        }
    }

    /// Returns whether the prakriya has the given `tag`.
    pub(crate) fn has_tag(&self, tag: PrakriyaTag) -> bool {
        self.tags.contains(tag)
    }

    /// Returns whether the prakriya has any of the given `tags`.
    pub(crate) fn has_tag_in(&self, tags: &[PrakriyaTag]) -> bool {
        tags.iter().any(|t| self.tags.contains(*t))
    }

    /// Returns whether the prakriya contains a pratipadika with value `text` that ends at index `i`.
    ///
    /// A simple pratipadika exists in exactly one term, but a more complex pratipadika (krdanta,
    /// a taddhitanta, or a samasa) can extend over multiple terms. This method is a unified API
    /// that checks for either type of pratipadika.
    pub(crate) fn has_pratipadika(&self, index: usize, text: &str) -> bool {
        if index >= self.len() {
            return false;
        }

        // Strategy: iterate backward term by term until we have matched all chars in `text`. If
        // there is any mismatch, return false.
        let mut offset = text.len();
        for i in (0..=index).rev() {
            let t = &self.terms[i];
            let slice = &text[0..offset];
            if slice.ends_with(t.text.as_str()) {
                // No risk of overflow here because `t.text` is at least as long as `slice`.
                offset -= t.text.len();
                if offset == 0 {
                    return true;
                }
            } else {
                // No match.
                break;
            }
        }

        false
    }

    pub(crate) fn has_prev_non_empty(&self, index: usize, func: impl Fn(&Term) -> bool) -> bool {
        match self.prev_not_empty(index) {
            Some(i) => func(&self.terms[i]),
            None => false,
        }
    }

    pub(crate) fn has_next_non_empty(&self, index: usize, func: impl Fn(&Term) -> bool) -> bool {
        match self.next_not_empty(index) {
            Some(i) => func(&self.terms[i]),
            None => false,
        }
    }

    // Basic mutators
    // --------------

    /// Extends the history of the prakriya.
    pub(crate) fn history_extend(&mut self, prior: &[Step]) {
        self.history.extend(prior.iter().cloned());
    }
    /// Adds a tag to the prakriya.
    pub(crate) fn add_tag(&mut self, tag: PrakriyaTag) {
        self.tags.insert(tag);
    }

    /// Returns whether the prakriya has the given artha.
    pub(crate) fn has_artha(&self, artha: Artha) -> bool {
        self.artha == Some(artha)
    }

    /// Sets the artha corresponding to this prakriya.
    pub(crate) fn set_artha(&mut self, artha: Artha) {
        self.artha = Some(artha);
    }

    /// Removes the artha of this prakriya, so that any rule can apply.
    pub(crate) fn clear_artha(&mut self) {
        self.artha = None;
    }

    pub(crate) fn remove_tag(&mut self, tag: PrakriyaTag) {
        self.tags.remove(tag);
    }

    pub(crate) fn add_tags(&mut self, tags: &[PrakriyaTag]) {
        for t in tags {
            self.tags.insert(*t);
        }
    }

    pub(crate) fn set(&mut self, index: usize, operator: impl Fn(&mut Term)) {
        if let Some(t) = self.get_mut(index) {
            operator(t);
        }
    }

    pub(crate) fn insert(&mut self, i: usize, t: impl Into<Term>) {
        self.terms.insert(i, t.into());
        self.shift_term_indexes(i);
    }

    pub(crate) fn insert_after(&mut self, i: usize, t: impl Into<Term>) {
        self.insert(i + 1, t);
    }

    /// Inserts `t` at `i`, the first term of a pada of a vakya, as the last term of the pada
    /// before it. Use this for an augment that belongs to the preceding pada ("pUrvAnta"), such
    /// as the `kuk` of 8.3.28, so that the augment is not counted in the following pada.
    pub(crate) fn insert_ending_pada(&mut self, i: usize, t: impl Into<Term>) {
        self.insert(i, t);
        if let Some(end) = self.pada_ends.iter_mut().rev().find(|e| **e < i) {
            *end = i;
        }
    }

    /// Updates the term indexes that this prakriya stores after a term was inserted at `i`.
    fn shift_term_indexes(&mut self, i: usize) {
        for index in self
            .pada_ends
            .iter_mut()
            .chain(self.avagraha_at.iter_mut())
            .chain(self.joined_at.iter_mut())
        {
            if *index >= i {
                *index += 1;
            }
        }
    }

    /// Returns whether the term at `i_term` belongs to a pada of a vakya that was derived on its
    /// own (see `FlagInDerivedPada`).
    pub(crate) fn is_in_derived_pada(&self, i_term: usize) -> bool {
        self.stage == Stage::Vakya && self.has(i_term, |t| t.has_tag(Tag::FlagInDerivedPada))
    }

    /// Returns whether the sound at the term `i_term` is inside a pada of a vakya that was derived
    /// on its own: a sound that is not the last sound of the pada. `at_term_end` says whether the
    /// sound is the last one of its term.
    ///
    /// Such a pada is finished, so its own rules do not apply again in the vakya. Its edges can
    /// still change, as sandhi with the neighboring pada.
    pub(crate) fn is_inside_derived_pada(&self, i_term: usize, at_term_end: bool) -> bool {
        if self.stage != Stage::Vakya || !self.has(i_term, |t| t.has_tag(Tag::FlagInDerivedPada)) {
            return false;
        }
        if !at_term_end {
            return true;
        }
        match self.pada_ends.iter().copied().find(|&e| e >= i_term) {
            Some(end) => (i_term + 1..=end).any(|j| self.has(j, |t| !t.is_empty())),
            None => false,
        }
    }

    /// Creates an empty prakriya that can derive a base (kṛdanta, taddhitānta, ...) in isolation.
    ///
    /// The fork shares this prakriya's config, prakriya tags, artha, and decisions about optional
    /// rules, but it starts with no terms and no history. Pass the result to `absorb` when the
    /// base is complete.
    /// Like `fork_for_base`, but for a word that is not a part of this derivation yet: it starts
    /// with no tags and no artha of its own.
    pub(crate) fn fork_for_gati(&self) -> Prakriya {
        let mut p = self.fork_for_base();
        p.stage = Stage::default();
        p.tags = EnumSet::new();
        p.artha = None;
        p
    }

    pub(crate) fn fork_for_base(&self) -> Prakriya {
        Prakriya {
            terms: Vec::new(),
            stage: self.stage,
            tags: self.tags,
            history: Vec::new(),
            artha: self.artha,
            config: self.config.clone(),
            rule_choices: self.rule_choices.clone(),
            has_siddha: false,
            was_vetoed: false,
            settled_exempt: false,
            base_ends: Vec::new(),
            fragment_ends: Vec::new(),
            pada_ends: Vec::new(),
            avagraha_at: Vec::new(),
            joined_at: Vec::new(),
            pada_prakriyas: Vec::new(),
        }
    }

    /// Appends the terms and history of a finished base to this prakriya.
    ///
    /// The absorbed terms are marked `Siddha`, and they keep all of their other tags. If
    /// `adopt_choices` is set, this prakriya also takes over the base's artha and its decisions
    /// about optional rules. That is correct only if the base was created with `fork_for_base`,
    /// so its decisions extend this prakriya's own.
    /// Records that the steps so far derive a base, so that a caller can show them apart.
    pub(crate) fn mark_base_end(&mut self) {
        if !self.history.is_empty() {
            self.base_ends.push(self.history.len());
        }
    }

    /// Records that the terms so far end a pada of a vakya.
    pub(crate) fn mark_pada_end(&mut self) {
        if let Some(i) = self.terms.len().checked_sub(1) {
            if self.pada_ends.last() != Some(&i) {
                self.pada_ends.push(i);
            }
        }
    }

    /// Records the prakriya of a pada of a vakya that was derived on its own.
    pub(crate) fn add_pada_prakriya(&mut self, p: Prakriya) {
        self.pada_prakriyas.push(p);
    }

    /// (unstable) Returns the prakriyas of the padas of a vakya, each derived on its own, in
    /// order. A pada without a prakriya (a plain text or nipata pada) is not included.
    pub fn pada_prakriyas(&self) -> &[Prakriya] {
        &self.pada_prakriyas
    }

    /// Records that a vowel sandhi between the term at `i` and the term before it changed them
    /// together, so that a caller can write them without a separator.
    pub(crate) fn mark_joined(&mut self, i: usize) {
        if !self.joined_at.contains(&i) {
            self.joined_at.push(i);
        }
    }

    /// The indexes in `terms()` of the terms that a vowel sandhi changed together with the term
    /// before them.
    pub(crate) fn joined_at(&self) -> &[usize] {
        &self.joined_at
    }

    /// Records that the initial `a` of the term at `i` was dropped after `o` (6.1.113), which is
    /// written with an avagraha.
    pub(crate) fn mark_avagraha(&mut self, i: usize) {
        self.avagraha_at.push(i);
    }

    /// The indexes in `terms()` of the terms whose initial `a` was dropped after `o`.
    pub(crate) fn avagraha_at(&self) -> &[usize] {
        &self.avagraha_at
    }

    /// The indexes in `terms()` of the last term of each pada of a vakya.
    pub(crate) fn pada_ends(&self) -> &[usize] {
        &self.pada_ends
    }

    /// Records that the steps so far are complete, and the next one starts something new.
    pub(crate) fn mark_fragment_break(&mut self) {
        let n = self.history.len();
        // A mark at 0 is no break here, but it is one once this prakriya is absorbed into another
        // that already has steps.
        if self.fragment_ends.last() != Some(&n) {
            self.fragment_ends.push(n);
        }
    }

    /// The tags that say what type of samasa a prakriya is.
    const SAMASA_TYPE_TAGS: EnumSet<PrakriyaTag> = enum_set!(
        PrakriyaTag::Karmadharaya
            | PrakriyaTag::Avyayibhava
            | PrakriyaTag::Tatpurusha
            | PrakriyaTag::Bahuvrihi
            | PrakriyaTag::Dvandva
            | PrakriyaTag::Samahara
            | PrakriyaTag::Dvigu
            | PrakriyaTag::Kevala
    );

    /// Returns the samasa-type tags of this prakriya.
    pub(crate) fn samasa_type_tags(&self) -> EnumSet<PrakriyaTag> {
        self.tags & Self::SAMASA_TYPE_TAGS
    }

    /// Replaces the samasa-type tags of this prakriya with `tags`.
    ///
    /// A samasa that is a member of another samasa must not decide the outer samasa's type.
    pub(crate) fn set_samasa_type_tags(&mut self, tags: EnumSet<PrakriyaTag>) {
        self.tags = (self.tags & !Self::SAMASA_TYPE_TAGS) | tags;
    }

    pub(crate) fn absorb(&mut self, base: Prakriya, adopt_choices: bool) {
        if adopt_choices {
            self.rule_choices = base.rule_choices;
            self.artha = base.artha;
        }
        let offset = self.history.len();
        self.base_ends
            .extend(base.base_ends.iter().map(|i| i + offset));
        self.fragment_ends
            .extend(base.fragment_ends.iter().map(|i| i + offset));
        self.history.extend(base.history);
        // The type of a samasa is a fact about the whole word, so the derivation that completes
        // it must still see it (for example, 1.4.3.1 for `bahuSreyasI`).
        self.tags |= base.tags & Self::SAMASA_TYPE_TAGS;
        // A dvigu that is always neuter (4.1.21.2 saMKyApUrvaM rAtraM klIbam) keeps its gender.
        if base.tags.contains(PrakriyaTag::Dvigu) && base.tags.contains(PrakriyaTag::Napumsaka) {
            self.tags.insert(PrakriyaTag::Napumsaka);
        }
        for mut t in base.terms {
            // The base is finished, so the work of its anga is done. A pratyaya that is added to
            // the base marks it as an anga again (1.4.13).
            t.remove_tag(Tag::Anga);
            // Likewise, a term inside the base is no longer `Bha` for a pratyaya of the base.
            // Otherwise, the bhasya rules run on it again (`kar + an + Iya` would lose `an`).
            t.remove_tag(Tag::Bha);
            t.seal();
            self.terms.push(t);
            self.has_siddha = true;
        }
    }

    /// Returns whether `rule` is allowed to change the text of two adjacent terms that both
    /// belong to a finished base.
    ///
    /// A finished base has already had every rule applied to the pairs inside it, so applying
    /// such a rule again does not model a rule that the new pratyaya triggers. It would instead
    /// re-run an earlier part of the derivation on the output of a later part. For example, 7.3.86
    /// must not give `kur + v + at` guna just because `su~` was added after it.
    ///
    /// The exceptions are the rules that treat the whole base as one anga for a following
    /// pratyaya (the bhasya rules, taddhita vrddhi, and so on) and the rules of the tripadi.
    fn may_change_settled_pair(rule: Rule) -> bool {
        let code = match rule {
            Rule::Ashtadhyayi(c) | Rule::Varttika(c) => c,
            // Other texts annotate a sutra and are not applied in sequence.
            _ => return true,
        };
        let mut parts = code.split('.').map(|x| x.parse::<u32>().unwrap_or(0));
        let (a, p, s) = (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        );
        match (a, p) {
            // tripadi
            (8, _) => true,
            // aNgasya rules that add or replace the sound of an aNga for a following sup
            // (7.1.70 gives `ac` its num before `su~`)
            (7, 1) => true,
            // bhasya, and 6.4.93 (the optional lengthening of a mit dhatu before `ciR` or `Ramul`)
            (6, 4) => s >= 129 || s == 93,
            // samprasarana of `svap` before `Ric + caN` (6.1.18); the later pratyaya triggers it
            (6, 1) => s == 18,
            // tiras -> tiri before anc (6.3.94) holds only where the ending leaves the `a` of `anc`
            // in place, so the ending decides it
            (6, 3) => s == 94,
            // taddhita vrddhi
            (7, 2) => s == 117 || s == 118,
            // taddhita anga rules, and 7.3.44, which the strI-pratyaya (wAp) of a finished base
            // triggers (jawila + ka -> jawilikA)
            (7, 3) => s <= 31 || s == 44,
            _ => false,
        }
    }

    /// Seals `terms[start..end]` as the settled part of a dhatu's stem (see `Term::seal_stem`).
    pub(crate) fn seal_stem_range(&mut self, start: usize, end: usize) {
        for t in self.terms[start..end].iter_mut() {
            t.seal_stem();
        }
        self.has_siddha = true;
    }

    /// Runs `func` while rules may change pairs of terms that belong to a finished base.
    ///
    /// Use this for sandhi, which a base leaves to the derivation that completes the pada.
    pub(crate) fn allowing_settled_changes(&mut self, func: impl FnOnce(&mut Prakriya)) {
        let prev = self.settled_exempt;
        self.settled_exempt = true;
        func(self);
        self.settled_exempt = prev;
    }

    /// Returns whether the term at `i` and the next non-empty term both belong to a finished
    /// base and neither has changed since the base was finished.
    ///
    /// A term that a rule has changed since then is no longer settled. For example, 6.4.131 turns
    /// `vas` into `us` before `Sas`, and then 6.4.77 must be free to act on the `lU` before it.
    pub(crate) fn is_settled_pair(&self, i: usize) -> bool {
        if !self.terms[i].is_settled() {
            return false;
        }
        self.terms[i + 1..]
            .iter()
            .find(|t| !t.is_empty())
            .is_some_and(|t| t.is_settled())
    }

    /// Adds the given term to the end of the term list.
    pub(crate) fn push(&mut self, t: Term) {
        self.terms.push(t);
    }

    /// Adds the given term to the end of the term list.
    pub(crate) fn extend(&mut self, terms: &[Term]) {
        for t in terms {
            self.terms.push(t.clone());
        }
    }

    pub(crate) fn maybe_save_sthanivat(&mut self) {
        for i in 0..self.terms().len() {
            let t = self.get_mut(i).expect("ok");
            if t.is_dhatu() {
                t.maybe_save_sthanivat();
            }
        }
    }

    // Rule application
    // ----------------

    /// Runs `func` on the `Prakriya` then records `rule` in the derivation history.
    ///
    /// `rule` will be recorded regardless of whether `operator` caused any changes.
    ///
    /// Returns: `true`. We return a boolean value for consistency with functions like
    /// `run_optional`.
    pub(crate) fn run(&mut self, rule: impl Into<Rule>, func: impl Fn(&mut Prakriya)) -> bool {
        let rule = rule.into();
        if self.has_siddha && !self.settled_exempt && !Self::may_change_settled_pair(rule) {
            let before = self.terms.clone();
            func(self);
            let n = before.len();
            let touches_settled = self.terms.len() == n
                && (0..n).any(|i| before[i].text != self.terms[i].text && self.is_settled_pair(i));
            if touches_settled {
                self.terms = before;
                self.was_vetoed = true;
                return false;
            }
        } else {
            func(self);
        }
        self.step(rule);
        true
    }

    /// Runs `func` on the term at `index` then records `rule` in the derivation history.
    pub(crate) fn run_at(
        &mut self,
        rule: impl Into<Rule>,
        index: usize,
        func: impl Fn(&mut Term),
    ) -> bool {
        let rule = rule.into();
        if self.has_siddha
            && !self.settled_exempt
            && !Self::may_change_settled_pair(rule)
            && index < self.terms.len()
            && self.is_settled_pair(index)
        {
            let mut changed = self.terms[index].clone();
            func(&mut changed);
            if changed.text != self.terms[index].text {
                self.was_vetoed = true;
                return false;
            }
        }
        if let Some(term) = self.get_mut(index) {
            func(term);
            self.step(rule);
            true
        } else {
            false
        }
    }

    /// Adds `tag` to the term at `index` then records `rule` in the derivation history.
    ///
    /// In the future, we might use this method to annotate which rules are samjna rules.
    pub(crate) fn add_tag_at(&mut self, rule: impl Into<Rule>, index: usize, tag: Tag) {
        self.run_at(rule.into(), index, |t| t.add_tag(tag));
    }

    /// Runs `func` optionally and updates our decision history accordingly.
    ///
    /// Returns: whether the option was accepted.
    pub(crate) fn optionally(
        &mut self,
        rule: impl Into<Rule>,
        func: impl FnOnce(Rule, &mut Prakriya),
    ) -> bool {
        let rule = rule.into();
        let decision = self.decide(rule);
        match decision {
            Some(Decision::Accept) | None => {
                self.was_vetoed = false;
                func(rule, self);
                if self.was_vetoed {
                    // The rule did not apply, so there is no choice to record.
                    self.was_vetoed = false;
                    return false;
                }
                self.log_accepted(rule);
                true
            }
            Some(Decision::Decline) => {
                self.log_declined(rule);
                false
            }
        }
    }

    /// Optionally runs `func` on the `Prakriya`. If `func` was applied, records `rule` in the
    /// derivation history.
    ///
    /// Returns: whether `func` was applied. This return value is required for certain complex
    /// conditions (e.g. 6.4.116 & 117; "if this rule was not applied, ...").
    pub(crate) fn optional_run(
        &mut self,
        rule: impl Into<Rule>,
        func: impl Fn(&mut Prakriya),
    ) -> bool {
        self.optionally(rule, |rule, p| {
            p.run(rule, func);
        })
    }

    /// Optionally runs `func` on the term at `index`. If `func` was applied, records `rule` in the
    /// derivation history.
    ///
    /// Returns: whether `func` was applied.
    pub(crate) fn optional_run_at(
        &mut self,
        rule: impl Into<Rule>,
        index: usize,
        operator: impl Fn(&mut Term),
    ) -> bool {
        self.optionally(rule, |rule, p| {
            p.run_at(rule, index, operator);
        })
    }

    /// OPtionally adds `tag` to the term at `index` then records `rule` in the derivation history.
    ///
    /// Returns: whether `tag` was added.
    pub(crate) fn optional_add_tag_at(
        &mut self,
        rule: impl Into<Rule>,
        index: usize,
        tag: Tag,
    ) -> bool {
        let rule = rule.into();
        self.optionally(rule, |rule, p| {
            p.add_tag_at(rule, index, tag);
        })
    }

    /// How the term at `i` joins a neighbour in the current state (see `Term::joins`). A term joins
    /// only if both it and that neighbour have text: once a host is elided (such as `sic` by
    /// 8.2.28), its Agama must not be shown with whatever term now comes next.
    ///
    /// Dvitva can also put an abhyasa between an Agama and its host, such as the `pi` of
    /// aDyApipayizati, between `A` and its `pu~k`. So an Agama that is never an abhyasa's own
    /// (`iw`, `pu~k`, `yu~k`, `vu~k`) does not join one.
    fn joins_at(&self, i: usize) -> &'static str {
        let has_text = |j: Option<usize>| {
            j.and_then(|j| self.terms.get(j))
                .is_some_and(|t| !t.text.is_empty())
        };
        let joins = self.terms[i].joins();
        let neighbour = match joins {
            "next" => Some(i + 1),
            "previous" => i.checked_sub(1),
            _ => return "",
        };
        let term = &self.terms[i];
        let never_of_abhyasa =
            term.is_it_agama() || term.is(A::puk) || term.is(A::yuk) || term.is(A::vuk);
        let is_apart = never_of_abhyasa
            && neighbour
                .and_then(|j| self.terms.get(j))
                .is_some_and(|t| t.is_abhyasa());
        if has_text(Some(i)) && has_text(neighbour) && !is_apart {
            joins
        } else {
            ""
        }
    }

    /// Adds `rule` and the current derivation state to the derivation history.
    pub(crate) fn step(&mut self, rule: impl Into<Rule>) {
        if !self.config.log_steps {
            return;
        }

        // Compare to the previous step (ignoring debug steps) to see whether this one decided the
        // pada.
        let pada = self.tags & enum_set!(PT::Atmanepada | PT::Parasmaipada);
        let prev_pada = self
            .history
            .iter()
            .rfind(|st| st.rule != Rule::Ashtadhyayi("    "))
            .map(|st| st.pada)
            .unwrap_or_default();
        let pada_changed = pada != prev_pada;

        let mut result: Vec<StepTerm> = self
            .terms
            .iter()
            .enumerate()
            .map(|(i, t)| StepTerm {
                text: t.text_with_svaras(),
                tags: t.tags,
                was_changed: false,
                joins: self.joins_at(i),
                is_agama: t.is_agama(),
            })
            .collect();
        // Get the correct previous StepTerm in history by skipping "debug"
        // statements for determining "was_changed"
        if let Some(prev) = self
            .history
            .iter()
            .rfind(|st| st.rule != Rule::Ashtadhyayi("    "))
        {
            let prev = prev.result();
            let had_insertion = prev.len() < result.len();
            let mut any_changed = false;
            for i in 0..result.len() {
                if let (Some(t_cur), Some(t_prev)) = (result.get_mut(i), prev.get(i)) {
                    let was_changed = t_prev.text != t_cur.text || t_prev.tags != t_cur.tags;
                    t_cur.was_changed = was_changed;
                    any_changed |= was_changed;

                    if was_changed && had_insertion {
                        // Assume that when a term has been inserted, all other terms are the same.
                        // This assumption doesn't always hold, but it's good enough for now.
                        break;
                    }
                }
            }
            if had_insertion && !any_changed {
                // We inserted a new term, but all the terms we checked are still the same. So, the
                // changed term must be at the end.
                result.last_mut().expect("non-empty").was_changed = true;
            }
        } else {
            result.iter_mut().for_each(|x| x.was_changed = true);
        }

        self.history.push(Step {
            taddhita_artha: None,
            rule: rule.into(),
            result,
            pada,
            pada_changed,
        })
    }

    /// Records that the last step added a taddhita in the sense of `artha`.
    pub(crate) fn mark_taddhita_artha(&mut self, artha: TaddhitaArtha) {
        if let Some(step) = self.history.last_mut() {
            step.taddhita_artha = Some(artha);
        }
    }

    // Optional rules
    // --------------

    /// Returns whether this prakriya records the steps of its derivation.
    pub(crate) fn log_steps(&self) -> bool {
        self.config.log_steps
    }

    /// Returns whether the prakriya allows chAndasa rules.
    pub(crate) fn is_chandasi(&self) -> bool {
        self.config.is_chandasi
    }

    /// Returns whether the prakriya allows chAndasa rules.
    pub(crate) fn use_svaras(&self) -> bool {
        self.config.use_svaras
    }

    /// Returns whether this prakriya should use NLP mode.
    pub(crate) fn nlp_mode(&self) -> bool {
        self.config.nlp_mode
    }

    pub(crate) fn decide(&self, r: impl Into<Rule>) -> Option<Decision> {
        let r = r.into();
        for choice in &self.config.rule_choices {
            if choice.rule == r {
                return Some(choice.decision);
            }
        }

        None
    }

    pub(crate) fn log_accepted(&mut self, rule: impl Into<Rule>) {
        let rule = rule.into();
        if !self.rule_choices.iter().any(|rc| rc.rule == rule) {
            self.rule_choices.push(RuleChoice {
                rule,
                decision: Decision::Accept,
            });
        }
    }

    pub(crate) fn log_declined(&mut self, rule: impl Into<Rule>) {
        let rule = rule.into();
        if !self.rule_choices.iter().any(|rc| rc.rule == rule) {
            self.rule_choices.push(RuleChoice {
                rule,
                decision: Decision::Decline,
            });
        }
    }

    // Debugging code
    // --------------

    /// (debug) Writes the given string to the history.
    #[allow(unused)]
    #[cfg(debug_assertions)]
    pub(crate) fn debug(&mut self, text: impl AsRef<str>) {
        self.history.push(Step {
            taddhita_artha: None,
            rule: Rule::Ashtadhyayi("    "),
            result: vec![StepTerm {
                text: text.as_ref().to_string(),
                tags: EnumSet::new(),
                was_changed: false,
                joins: "",
                is_agama: false,
            }],
            pada: EnumSet::new(),
            pada_changed: false,
        });
    }

    #[allow(unused)]
    #[cfg(not(debug_assertions))]
    pub(crate) fn debug(&mut self, _text: impl AsRef<str>) {}

    /// (debug) Writes the current Prakriya state to the history.
    #[allow(unused)]
    #[cfg(debug_assertions)]
    pub(crate) fn dump(&mut self) {
        let n = self.terms().len();
        self.debug(format!("tags: {:?}", self.tags));
        self.debug(format!("{:#?}", self.terms()));
    }

    #[allow(unused)]
    #[cfg(not(debug_assertions))]
    pub(crate) fn dump(&mut self) {}

    /// Shows size estimates for the prakriya.
    #[allow(unused)]
    pub(crate) fn show_sizes(&self) {
        use std::mem::size_of;

        let base = size_of::<Prakriya>();
        println!("{}", self.text());
        println!("Base: {base}B");
        for t in &self.terms {
            let t_base = size_of::<Term>();
            let u_size = match &t.u {
                Some(u) => u.capacity(),
                None => 0,
            };
            let text_size = t.text.capacity();
            println!("- Term: base = {t_base}B, u = {u_size}B, text = {text_size}B");
        }
    }
}

#[cfg(test)]
mod samjna_tests {
    use super::*;

    fn term(text: &str, tags: &[Tag]) -> StepTerm {
        StepTerm {
            text: text.to_string(),
            tags: tags.iter().copied().collect(),
            was_changed: false,
            joins: "",
            is_agama: false,
        }
    }

    fn step(rule: &'static str, result: Vec<StepTerm>) -> Step {
        Step {
            rule: Rule::Ashtadhyayi(rule),
            result,
            taddhita_artha: None,
            pada: EnumSet::new(),
            pada_changed: false,
        }
    }

    #[test]
    fn match_terms_follows_a_term_past_an_insertion() {
        let prev = [term("BU", &[Tag::Dhatu]), term("ti", &[Tag::Tin])];
        let cur = [
            term("BU", &[Tag::Dhatu]),
            term("a", &[Tag::Pratyaya]),
            term("ti", &[Tag::Tin]),
        ];
        assert_eq!(match_terms(&prev, &cur), vec![Some(0), None, Some(1)]);
    }

    #[test]
    fn history_samjnas_reports_an_elision_once() {
        let history = [
            step("1", vec![term("DI", &[Tag::Dhatu]), term("v", &[Tag::Krt])]),
            step("2", vec![term("DI", &[Tag::Dhatu]), term("", &[Tag::Krt])]),
            step("3", vec![term("DI", &[Tag::Dhatu]), term("", &[Tag::Krt])]),
        ];
        let ret = history_samjnas(&history);
        assert_eq!(ret[0][1].elided_text, None);
        assert_eq!(ret[1][1].elided_text.as_deref(), Some("v"));
        assert_eq!(ret[2][1].elided_text, None);
    }

    #[test]
    fn history_samjnas_lists_added_and_removed_names() {
        let history = [
            step("1", vec![term("a", &[Tag::Anga, Tag::FlagGuna])]),
            // A debug step is not compared.
            step("    ", vec![term("debug", &[])]),
            step("2", vec![term("A", &[Tag::Pada])]),
        ];
        let ret = history_samjnas(&history);
        assert_eq!(ret[0][0].added, vec!["aNga"]);
        assert_eq!(ret[1], vec![TermSamjnas::default()]);
        assert_eq!(ret[2][0].samjnas, vec!["pada"]);
        assert_eq!(ret[2][0].added, vec!["pada"]);
        assert_eq!(ret[2][0].removed, vec!["aNga"]);
    }
}

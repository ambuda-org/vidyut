use crate::args::BaseKrt as K;
use crate::args::Linga;
use crate::args::Samasa;
use crate::args::SamasaType;
use crate::args::Stri;
use crate::args::Sup;
use crate::core::operators as op;
use crate::core::Rule::Varttika;
use crate::core::{Morph, Term, TermView};
use crate::core::{Prakriya, Rule};
use crate::core::{PrakriyaTag as PT, Tag as T};
use crate::ganapatha as gana;
use crate::it_samjna;
use crate::samjna;

// 2.1.3 samAsaH
// 2.1.4 saha supA

#[derive(Debug)]
struct SamasaPrakriya<'a> {
    p: &'a mut Prakriya,
    done: bool,
}

impl<'a> SamasaPrakriya<'a> {
    fn new(p: &'a mut Prakriya) -> Self {
        SamasaPrakriya { p, done: false }
    }
}

impl SamasaPrakriya<'_> {
    fn mark_as_type(&mut self, rule: Rule, samasa_tag: PT) {
        self.p.run(rule, |p| {
            p.add_tag(samasa_tag);
            p.terms_mut().last_mut().expect("ok").add_tag(T::Samasa);
        });
        self.done = true;
    }
    fn mark_avyayibhava(&mut self, rule: impl Into<Rule>) {
        self.mark_as_type(rule.into(), PT::Avyayibhava);
    }

    fn mark_tatpurusha(&mut self, rule: impl Into<Rule>) {
        self.mark_as_type(rule.into(), PT::Tatpurusha);
    }

    /// 1.1.30 *tRtIyAsamAse*: a sarvAdi word in a 2.1.31 samasa is not a sarvanAma
    /// (mAsapUrvAya).
    fn try_trtiya_samasa_sarvanama(&mut self) {
        if self.p.terms().iter().any(|t| t.has_tag(T::Sarvanama)) {
            self.p.run("1.1.30", |p| {
                for t in p.terms_mut() {
                    if t.has_tag(T::Sarvanama) {
                        t.remove_tag(T::Sarvanama);
                        t.add_tag(T::FlagTrtiyaSamasaSarvadi);
                    }
                }
            });
        }
    }

    fn mark_kevala(&mut self, rule: impl Into<Rule>) {
        self.mark_as_type(rule.into(), PT::Kevala);
    }

    fn mark_bahuvrihi(&mut self, rule: impl Into<Rule>) {
        self.mark_as_type(rule.into(), PT::Bahuvrihi);

        // 1.1.29 *na bahuvrIhO*: a sarvAdi word in a bahuvrIhi is not a sarvanAma.
        if self.p.terms().iter().any(|t| t.has_tag(T::Sarvanama)) {
            self.p.step("1.1.29");
            for t in self.p.terms_mut() {
                t.remove_tag(T::Sarvanama);
            }
        }
    }

    /// Marks a dvigu (2.1.52), a kind of tatpurusha (2.1.23).
    ///
    /// If `is_klibam` is true (a numeral before `rAtra`), the dvigu is always neuter (4.1.21.2).
    ///
    /// If `stri` is true, a samahara dvigu is a feminine word that ends in `NIp` by 4.1.21 (see
    /// `stritva`). Otherwise, it is neuter (2.4.17).
    fn mark_dvigu(&mut self, samahara: bool, stri: bool, nitya_stri: bool, is_klibam: bool) {
        if samahara {
            self.p.step("2.1.51");
        }
        self.p.run("2.1.52", |p| {
            p.add_tag(PT::Tatpurusha);
            p.add_tag(PT::Dvigu);
            p.terms_mut().last_mut().expect("ok").add_tag(T::Samasa);
        });
        if samahara {
            // 2.4.1 dvigurekavacanam (checked when the sup is added)
            self.p.run("2.4.1", |p| p.add_tag(PT::Samahara));
            if is_klibam {
                // handled below
            } else if nitya_stri {
                self.p.run(Varttika("4.1.21.1"), |p| {
                    p.add_tag(PT::Stri);
                    set_last_pada_linga(p, Linga::Stri);
                });
            } else if !stri {
                self.p.run("2.4.17", |p| {
                    p.add_tag(PT::Napumsaka);
                    set_last_pada_linga(p, Linga::Napumsaka);
                });
            }
        }
        if is_klibam {
            // navarAtram, paYcarAtram, ... Always neuter, even if a strI-pratyaya is asked for.
            self.p.run(Varttika("4.1.21.2"), |p| {
                p.remove_tag(PT::Stri);
                p.add_tag(PT::Napumsaka);
                set_last_pada_linga(p, Linga::Napumsaka);
            });
        }
        self.done = true;
    }

    fn mark_dvandva(&mut self, rule: impl Into<Rule>, args: &Samasa) {
        let is_samahara = args.is_samahara_dvandva();
        self.p.run(rule, |p| {
            p.add_tag(PT::Dvandva);
            if is_samahara {
                p.add_tag(PT::Samahara);
            }
            p.terms_mut().last_mut().expect("ok").add_tag(T::Samasa);
        });
        // 1.1.31 *dvandve ca*: a sarvAdi word in a dvandva is not a sarvanAma.
        if self.p.terms().iter().any(|t| t.has_tag(T::Sarvanama)) {
            self.p.run("1.1.31", |p| {
                for t in p.terms_mut() {
                    if t.has_tag(T::Sarvanama) {
                        t.remove_tag(T::Sarvanama);
                        t.add_tag(T::FlagDvandvaSarvadi);
                    }
                }
            });
        }
        self.done = true;
    }
}

impl Samasa {
    fn is_avyayibhava(&self) -> bool {
        self.samasa_type() == SamasaType::Avyayibhava
    }

    fn is_tatpurusha(&self) -> bool {
        matches!(
            self.samasa_type(),
            SamasaType::Tatpurusha | SamasaType::Karmadharaya
        )
    }

    fn is_karmadharaya(&self) -> bool {
        matches!(self.samasa_type(), SamasaType::Karmadharaya)
    }

    fn is_dvigu(&self) -> bool {
        matches!(
            self.samasa_type(),
            SamasaType::Dvigu | SamasaType::SamaharaDvigu
        )
    }

    fn is_samahara_dvigu(&self) -> bool {
        matches!(self.samasa_type(), SamasaType::SamaharaDvigu)
    }

    fn is_kevala(&self) -> bool {
        self.samasa_type() == SamasaType::Kevala
    }

    fn is_bahuvrihi(&self) -> bool {
        self.samasa_type() == SamasaType::Bahuvrihi
    }

    fn is_dvandva(&self) -> bool {
        matches!(
            self.samasa_type(),
            SamasaType::Dvandva | SamasaType::SamaharaDvandva
        )
    }

    fn is_samahara_dvandva(&self) -> bool {
        matches!(self.samasa_type(), SamasaType::SamaharaDvandva)
    }
}

impl<'a> TermView<'a> {
    /// Creates a view over a subanta starting at `i_start`.
    pub(crate) fn pratipadika_view(p: &'a Prakriya, i_start: usize) -> Option<Self> {
        let maybe_i_end = p.find_next_where(i_start, |t| t.is_sup() && !t.has_tag(T::Luk));

        match maybe_i_end {
            Some(i_end) => {
                if i_end == i_start {
                    None
                } else {
                    TermView::new(p.terms(), i_start, i_end - 1)
                }
            }
            None => {
                // Include everything up to the end of `terms`.
                TermView::new(p.terms(), i_start, p.terms().len() - 1)
            }
        }
    }

    fn sup(&self) -> Option<&Term> {
        self.terms().get(self.end() + 1)
    }

    fn is_avyaya(&self) -> bool {
        self.first().has_tag(T::Avyaya)
    }

    fn is_dvitiya(&self) -> bool {
        self.sup().expect("ok").has_tag(T::V2)
    }

    fn is_trtiya(&self) -> bool {
        self.sup().expect("ok").has_tag(T::V3)
    }

    fn is_caturthi(&self) -> bool {
        self.sup().expect("ok").has_tag(T::V4)
    }

    fn is_panchami(&self) -> bool {
        self.sup().expect("ok").has_tag(T::V5)
    }

    fn is_sasthi(&self) -> bool {
        self.sup().expect("ok").has_tag(T::V6)
    }

    fn is_saptami(&self) -> bool {
        self.sup().expect("ok").has_tag(T::V7)
    }

    fn is_krt(&self) -> bool {
        self.last().is_krt()
    }

    fn is_kta(&self) -> bool {
        self.last().is(K::kta)
    }
}

impl Prakriya {
    pub(crate) fn is_trtiya_tatpurusha(&self) -> bool {
        self.has_tag(PT::Tatpurusha) && self.find_first_with_tag(T::V3).is_some()
    }

    pub(crate) fn is_caturthi_tatpurusha(&self) -> bool {
        self.has_tag(PT::Tatpurusha) && self.find_first_with_tag(T::V4).is_some()
    }

    pub(crate) fn is_panchami_tatpurusha(&self) -> bool {
        self.has_tag(PT::Tatpurusha) && self.find_first_with_tag(T::V5).is_some()
    }

    pub(crate) fn is_sasthi_tatpurusha(&self) -> bool {
        self.has_tag(PT::Tatpurusha) && self.find_first_with_tag(T::V6).is_some()
    }

    pub(crate) fn is_saptami_tatpurusha(&self) -> bool {
        self.has_tag(PT::Tatpurusha) && self.find_first_with_tag(T::V7).is_some()
    }
}

/// Records the linga of the samasa on its last term. A sutra decided it, so it replaces the linga
/// that the last member had.
fn set_last_pada_linga(p: &mut Prakriya, linga: Linga) {
    if let Some(i) = p.find_last_where(|t| t.is_samasa()) {
        p.set(i, |t| t.set_pada_linga(linga));
    }
}

fn make_su_pratyaya() -> Term {
    let mut su = Term::from(Sup::su);
    su.set_text("");
    su.add_tags(&[T::Vibhakti, T::Pada, T::V1]);
    su
}

/// Words of the pAtrAdi gana (partial), which keep a samahara dvigu neuter (paYcapAtram).
///
/// TODO: the rest of the gana.
pub(crate) const PATRADI: &[&str] = &["pAtra", "yuga", "Buvana"];

/// The avyayas that the Kashika gives as the upapada of a krdanta in 7.1.37 (pArSvataHkftya,
/// nAnAkftya, dviDAkftya).
const AVYAYA_UPAPADAS: &[&str] = &["pArSvataH", "nAnA", "dviDA"];

/// Words with the sense of "exists" (*astyartha*) that can follow `naY` in a bahuvrihi (2.2.24.2).
// TODO: add the other astyartha words.
const ASTYARTHA: &[&str] = &["vidyamAna"];

/// Decides on the samasa type that best applies to `p`.
///
/// Returns: whether or not `p` contains a samasa.
fn decide_samasa_type(p: &mut Prakriya, args: &Samasa) -> Option<bool> {
    if args.is_tatpurusha() {
        // The purva-pada may be a gati by 1.4.61 - 1.4.79 (SuklIkftya, UrIkftya, ...). Those rules
        // are otherwise run only for a dhatu's own prefixes, so run them here. Upasargas already
        // have their samjna (1.4.58 - 1.4.60) from the dhatu.
        if let Some(v) = TermView::pratipadika_view(p, 0) {
            let i = v.end();
            if p.has(i, |t| !matches!(t.morph, Morph::Upasarga(_))) {
                samjna::try_nipata_rules(p, i);
            }
        }
    }

    let mut sp = SamasaPrakriya::new(p);

    let purva = TermView::pratipadika_view(sp.p, 0)?;
    let i_uttara_start = sp.p.find_next_where(purva.end(), |t| !t.is_sup())?;
    let uttara = TermView::pratipadika_view(sp.p, i_uttara_start)?;

    if args.is_avyayibhava() {
        if purva.has_text("yaTA") {
            // TODO: avyaya
            sp.mark_avyayibhava("2.1.7");
        } else if purva.has_text("yAvat") {
            // TODO: avyaya
            sp.mark_avyayibhava("2.1.8");
        } else if uttara.has_text("prati") {
            sp.mark_avyayibhava("2.1.9");
        } else if (purva.has_text_in(&["akza", "SalAkA"]) || purva.has_tag(T::Sankhya))
            && uttara.has_text("pari")
        {
            sp.mark_avyayibhava("2.1.10");
        } else if purva.has_text_in(&["apa", "pari", "bahis"]) && uttara.is_panchami() {
            sp.mark_avyayibhava("2.1.12");
        } else if purva.has_text("A") {
            sp.mark_avyayibhava("2.1.13");
        } else if purva.has_text_in(&["aBi", "prati"]) {
            sp.mark_avyayibhava("2.1.14");
        } else if purva.has_text("anu") {
            // TODO: 2.1.16
            sp.mark_avyayibhava("2.1.15");
        } else if purva.first().is_sankhya() {
            // dvimuni, ...
            sp.mark_avyayibhava("2.1.19");
        } else if purva.is_avyaya() {
            sp.mark_avyayibhava("2.1.6");
        }
    } else if args.is_tatpurusha() {
        if purva.is_dvitiya() {
            if uttara.has_text_in(&[
                "Srita", "atIta", "patita", "gata", "atyasta", "prApta", "Apanna",
            ]) {
                sp.mark_tatpurusha("2.1.24");
            } else if purva.has_text("KawvA") && uttara.is_kta() {
                sp.mark_tatpurusha("2.1.26");
            }
        } else if purva.has_text("svayam") && uttara.is_kta() {
            sp.mark_tatpurusha("2.1.25");
        } else if purva.has_text("sAmi") && uttara.is_kta() {
            sp.mark_tatpurusha("2.1.27");
        } else if purva.is_trtiya() {
            if uttara.has_text_in(&[
                "pUrva", "sadfSa", "sama", "Una", "kalaha", "nipuRa", "miSra", "SlakzRa",
            ]) {
                // TODO: artha
                sp.mark_tatpurusha("2.1.31");
                sp.try_trtiya_samasa_sarvanama();
            } else if (purva.has_text("ahi") && uttara.has_text("hata"))
                || (purva.has_text("naKa") && uttara.has_text("nirBinna"))
                || (purva.has_text("paraSu") && uttara.has_text("Cinna"))
            {
                sp.mark_tatpurusha("2.1.32");
            } else if uttara.is_krtya() {
                sp.mark_tatpurusha("2.1.33");
            } else if uttara.has_text_in(&["anna", "odana"]) {
                // daDyodana, ...
                sp.mark_tatpurusha("2.1.34");
            } else {
                // TODO: gunavacana
                sp.mark_tatpurusha("2.1.30");
            }
        } else if purva.is_caturthi() {
            // We don't need a check like:
            //
            // uttara.has_text_in(&["arTa", "bali", "hita", "suKa", "rakzita"])
            //
            // Because `tadartha` includes most cases.
            sp.mark_tatpurusha("2.1.36");
        } else if purva.is_panchami() {
            if uttara.has_text("Baya") {
                // vfkaBaya, ...
                sp.mark_tatpurusha("2.1.37");
            } else if uttara.has_text_in(&["BIta", "BIti", "BI"]) {
                // vfkaBIta, ...
                sp.mark_tatpurusha(Varttika("2.1.37.1"));
            } else if uttara.has_text_in(&["apeta", "apoQa", "mukta", "patita", "apatrasta"]) {
                // suKApeta, ...
                sp.mark_tatpurusha("2.1.38");
            } else if purva.has_text_in(&[
                // From the rule
                "stoka",
                "antika",
                "dUra",
                "kfcCra",
                // From commentaries
                "alpa",
                "aByASa",
                "viprakfzwa",
            ]) && uttara.is_kta()
            {
                // stokAnmukta, ...
                sp.mark_tatpurusha("2.1.39");
            }
        } else if purva.is_saptami() {
            if uttara.has_text_in(gana::SHAUNDADI) {
                sp.mark_tatpurusha("2.1.40");
            } else if uttara.has_text_in(&["sidDa", "Suzka", "pakva", "banDa"]) {
                sp.mark_tatpurusha("2.1.41");
            } else if uttara.has_text("DvANkza") {
                sp.mark_tatpurusha("2.1.42");
            } else if uttara.is_krtya() {
                sp.mark_tatpurusha("2.1.43");
            } else if uttara.is_kta() {
                if purva.has_text("tatra") {
                    sp.mark_tatpurusha("2.1.46");
                } else {
                    sp.mark_tatpurusha("2.1.45");
                }
            } else {
                // TODO: mark samjna
                sp.mark_tatpurusha("2.1.44");
            }
        } else if args.is_karmadharaya() {
            if purva.has_text_in(&["eka", "sarva", "jarat", "purARa", "nava", "kevala"]) {
                sp.mark_tatpurusha("2.1.49");
            } else if purva.has_text_in(&[
                "pUrva", "apara", "praTama", "carama", "jaGanya", "samAna", "maDya", "maDyama",
                "vIra",
            ]) {
                sp.mark_tatpurusha("2.1.54");
            } else if purva.has_text_in(&["sat", "mahat", "parama", "uttama", "utkfzwa"]) {
                // satpuruza, ...
                sp.mark_tatpurusha("2.1.61");
            } else if purva.has_text_in(&["vfndAraka", "nAga", "kuYjara"]) {
                // govfndAraka, ...
                sp.mark_tatpurusha("2.1.62");
            } else if purva.has_text_in(&["katara", "katama"]) {
                // govfndAraka, ...
                sp.mark_tatpurusha("2.1.63");
            } else if purva.has_text("kim") {
                sp.mark_tatpurusha("2.1.64");
            } else if uttara.has_text_in(&[
                "powA",
                "yuvati",
                "stoka",
                "katipaya",
                "gfzwi",
                "Denu",
                "vaSA",
                "vehat",
                "bazkayaRI",
                "pravaktf",
                "Srotriya",
                "aDyApaka",
                "DUrta",
            ]) {
                // iBapowA, ...
                sp.mark_tatpurusha("2.1.65");
            } else if purva.has_text("yuvan")
                && uttara.has_text_in(&["Kalati", "palita", "valina", "jarati"])
            {
                // yuvaKalati
                sp.mark_tatpurusha("2.1.67");
            } else if purva.is_krtya() || purva.has_text("tulya") {
                // BojyozRa
                sp.mark_tatpurusha("2.1.68");
            } else if purva.has_text("kumAra") && uttara.has_text_in(gana::SHRAMANADI) {
                // kumAraSramaRa, ...
                sp.mark_tatpurusha("2.1.70");
            } else {
                sp.mark_tatpurusha("2.1.57");
            }
        } else if uttara.has_text("ahan") {
            // sAyAhna, ...
            sp.mark_tatpurusha("2.2.1");
        } else if purva.has_u("naY") {
            // abrAhmaRa, ...
            sp.mark_tatpurusha("2.2.6");
        } else if purva.has_text("Izat") && !uttara.is_krt() {
            sp.mark_tatpurusha("2.2.7");
        } else if purva.is_sasthi() {
            if uttara.has_text_in(gana::YAJAKADI) {
                sp.mark_tatpurusha("2.2.9");
            } else {
                sp.mark_tatpurusha("2.2.8");
            }
        } else if purva.has_text("ku") || purva.last().is_gati() || purva.has_text_in(gana::PRADI) {
            sp.mark_tatpurusha("2.2.18");
        } else if purva.has_text_in(AVYAYA_UPAPADAS) && uttara.is_krt() {
            // An upapada that is not a tiNanta compounds with the krdanta that it qualifies:
            // nAnAkftya, pArSvataHkftya, dviDAkftya (the Kashika's examples on 7.1.37), nAnABUya.
            //
            // TODO: this should follow the 3.4 sutras that let an avyaya be the upapada of a ktvA
            // word, not a list. Any other avyaya (`Sukla`) still derives no samasa.
            sp.mark_tatpurusha("2.2.19");
        }
    } else if args.is_dvigu() {
        // trilokI, paYcapAtram, ...
        if purva.first().is_sankhya() {
            // 4.1.21.2 saMKyApUrvaM rAtraM is_klibamm
            let is_klibam = uttara.has_text("rAtra");
            // 4.1.21.1 akArAntottarapado dviguH striyAM BAzyate
            let nitya_stri = args.is_samahara_dvigu()
                && !is_klibam
                && uttara.last().has_antya('a')
                && !uttara.has_text_in(PATRADI);
            sp.mark_dvigu(args.is_samahara_dvigu(), args.stri(), nitya_stri, is_klibam);
        }
    } else if args.is_kevala() {
        // nEka, ...
        sp.mark_kevala("2.1.4");
    } else if args.is_bahuvrihi() {
        // Read the members first: the rules below change the terms.
        let is_multiple = args.padas().len() >= 3;
        let is_nan_astyartha =
            is_multiple && purva.has_u("naY") && uttara.has_text_in(ASTYARTHA);
        let is_upamana = is_multiple && uttara.has_text("iva");
        // A saptami first member and a krdanta second member (kaRWe sTitaH kAlaH yasya saH).
        let is_saptami_krt = is_multiple
            && purva.sup().is_some_and(|t| t.has_tag(T::V7))
            && uttara.is_krt();
        // The second member and its sup.
        let start = uttara.start();
        let mut end = uttara.end() + 1;
        while sp.p.has(end, |t| t.is_sup()) {
            end += 1;
        }

        // 2.2.24.1 prAdiByo DAtujasya vAcyo vA cottarapadalopaH: a dhatuja (krdanta) member after a
        // prAdi may be deleted. Either a krdanta member follows a prAdi member (`pra patita
        // parRa`), or the first member is a krdanta whose dhatu has a prAdi upasarga
        // (`prapatita parRa`); then only the dhatu and the krt are deleted, which leaves the prAdi.
        let is_other_varttika = is_nan_astyartha || is_upamana || is_saptami_krt;
        let pradi_then_krdanta =
            is_multiple && purva.has_text_in(gana::PRADI) && uttara.is_krt();
        let i_purva_dhatu = purva
            .terms()
            .iter()
            .position(|t| t.is_dhatu())
            .filter(|&i| i > 0)
            .map(|i| purva.start() + i);
        let upasarga_then_krdanta = i_purva_dhatu.is_some()
            && purva.first().is_upasarga()
            && purva.first().has_text_in(gana::PRADI)
            && purva.last().is_krt();
        if !is_other_varttika && pradi_then_krdanta {
            sp.p.optionally(Varttika("2.2.24.1"), |rule, p| {
                p.run(rule, |p| {
                    p.terms_mut().drain(start..end);
                });
            });
        } else if !is_other_varttika && upasarga_then_krdanta {
            let i_dhatu = i_purva_dhatu.expect("checked above");
            let i_krt = purva.end();
            sp.p.optionally(Varttika("2.2.24.1"), |rule, p| {
                p.run(rule, |p| {
                    p.terms_mut().drain(i_dhatu..=i_krt);
                });
            });
        }

        // 2.2.24.2 naYo'styarTAnAM vAcyo vA cottarapadalopaH: in `naY vidyamAna putra`, the
        // astyartha member may be deleted, leaving `naY putra` (aputra).
        if is_nan_astyartha {
            sp.p.optionally(Varttika("2.2.24.2"), |rule, p| {
                p.run(rule, |p| {
                    p.terms_mut().drain(start..end);
                });
            });
        }

        // 2.2.24.3 saptamyupamAnapUrvapadasyottarapadalopaSca: in `puzkara iva akzan`, the
        // upamana marker `iva` is deleted (puzkarAkza). After a saptami first member, the
        // krdanta second member is deleted (kaRWe sTitaH kAlaH yasya saH gives kaRWekAla).
        // This is not optional.
        if is_upamana || is_saptami_krt {
            sp.p.run(Varttika("2.2.24.3"), |p| {
                p.terms_mut().drain(start..end);
            });
        }
        // 2.2.28 tena saheti tulyayoge: saha putreRa (saputra, sahaputra).
        sp.mark_bahuvrihi(if args.is_saha_bahuvrihi() {
            "2.2.28"
        } else {
            "2.2.24"
        });
    } else if args.is_dvandva() {
        // "samAhAra" is not provided explictly, so reuse the same rule.
        sp.mark_dvandva("2.2.29", args);
    }

    Some(sp.done)
}

pub fn try_sup_luk(p: &mut Prakriya) -> Option<()> {
    let i_end = p.find_last_where(|t| t.is_samasa())?;
    for i in 0..i_end {
        let t = p.get(i)?;
        if t.is_sup() {
            if t.has_tag(T::Aluk) {
                it_samjna::run(p, i).expect("ok");
            } else {
                p.run_at("2.4.71", i, op::luk);
            }
        }
    }

    Some(())
}

/// Replaces the sup at `i` with `am`, so that later rules (such as 7.1.20) no longer see the
/// original sup.
fn adesha_am(rule: impl Into<crate::core::Rule>, p: &mut Prakriya, i: usize) {
    op::adesha(rule, p, i, "am");
    p.set(i, |t| t.morph = Morph::Sup(Sup::am));
}

pub fn run_avyaya_sup_lopa(p: &mut Prakriya) -> Option<()> {
    p.debug("run_avyaya_sup_lopa");

    let i_avyaya = p.find_last_where(|t| t.is_avyaya() && !t.is_sup())?;
    let i_n = i_avyaya + 1;

    if p.is_avyayibhava() {
        p.run("2.4.17", |p| {
            p.add_tag(PT::Napumsaka);
            set_last_pada_linga(p, Linga::Napumsaka);
        });

        if !p.has(i_n, |t| t.is_sup()) {
            p.run("4.1.2", |p| p.push(make_su_pratyaya()));
        }
    }

    if p.has(i_n, |t| {
        t.is(Stri::cAp) || t.is(Stri::qAp) || t.is(Stri::wAp) || t.is_sup()
    }) {
        if p.is_avyayibhava() && p.has(i_avyaya, |t| t.has_antya('a')) {
            // 2.4.83 nAvyayIBAvAdato 'm tv apaYcamyAH
            if p.has(i_n, |t| t.has_tag(T::V5)) {
                // The pancami keeps its usual ending: upakfzRAt.
            } else if p.has(i_n, |t| t.has_tag(T::V3) || t.has_tag(T::V7)) {
                // 2.4.84 tftIyAsaptamyor bahulam
                p.optionally("2.4.84", |rule, p| {
                    adesha_am(rule, p, i_n);
                });
            } else {
                adesha_am("2.4.83", p, i_n);
            }
        } else {
            // kftvA, hftvA
            p.run_at("2.4.82", i_avyaya + 1, op::luk);
        }
    }

    Some(())
}

pub fn run(p: &mut Prakriya, args: &Samasa) -> bool {
    let res = decide_samasa_type(p, args);
    match res {
        Some(true) => (),
        _ => return false,
    }

    if p.has_tag(PT::Tatpurusha) && args.is_karmadharaya() {
        p.run("1.2.42", |p| p.add_tag(PT::Karmadharaya));
    }

    true
}

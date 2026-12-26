use crate::args::Agama as A;
use crate::args::Aupadeshika as Au;
use crate::args::BaseKrt as K;
use crate::args::Lakara::*;
use crate::args::Taddhita as D;
use crate::args::Upasarga as U;
use crate::args::Vikarana as V;
use crate::args::{Gana, Sanadi, Unadi, Upasarga};
use crate::core::char_view::{CharIndex, IndexPrakriya};
use crate::core::iterators::xy_rule;
use crate::core::operators as op;
use crate::core::Prakriya;
use crate::core::Rule;
use crate::core::Rule::Varttika;
use crate::core::Stage;
use crate::core::Tag as T;
use crate::core::Term;
use crate::it_samjna;
use crate::sounds as al;
use crate::sounds::{s, Set, AC, HAL, IK, JHAL};
use crate::tripadi::do_ru_adesha;

/// The tags of a term whose `s` can be that of an adesha or a pratyaya (8.3.59).
const PRATYAYA_S: [T; 2] = [T::Pratyaya, T::FlagSaAdeshadi];
const IN1: Set = s(&["iR"]);
const IN2: Set = s(&["iR2"]);
const IN_KU: Set = s(&["iR2", "ku~"]);
const KU_PU: Set = s(&["ku~", "pu~"]);
const KHAR: Set = s(&["Kar"]);
const KHAY: Set = s(&["Kay"]);
const SHAR: Set = s(&["Sar"]);
const CHAV: Set = s(&["Cav"]);
const AA: Set = s(&["a"]);
const AM: Set = s(&["am"]);
const ASH: Set = s(&["aS"]);
const SHAR_VISARGA: Set = s(&["Sar", "H"]);

/// Returns whether `t` ends in an `iR` or `ku` sound, which is the nimitta of the ShatvA rules.
///
/// By 8.3.58, one visarjanIya or Sar sound may come between the nimitta and the `s`. An upasarga
/// such as `dus` or `nis` has such a sound at its end (`duH`, `dus`), so we allow it for
/// upasargas.
fn is_inku_for_shatva(t: &Term) -> bool {
    t.has_antya(IN_KU) || (t.is_upasarga() && t.has_upadha(IN_KU) && t.has_antya(SHAR_VISARGA))
}

/// Returns whether a pada boundary of a vakya lies between the term at `i_nimitta` and the later
/// term at `i_term`. The `iR`/`ku` nimitta of the shatva rules must be in the same pada as the `s`.
fn crosses_pada(p: &Prakriya, i_nimitta: usize, i_term: usize) -> bool {
    p.pada_ends()
        .iter()
        .any(|&i_end| i_end >= i_nimitta && i_end < i_term)
}

fn try_na_adesha(p: &mut Prakriya) -> Option<()> {
    for i in 0..p.terms().len() {
        let j = p.next_not_empty(i)?;

        let c = p.get(i)?;
        let n = p.get(j)?;

        if c.has_text("pum") && n.has_adi(KHAY) && n.has_at(1, AM) {
            do_ru_adesha("8.3.7", p, i);
        } else if c.has_antya('n')
            // In a vakya, the pada tag of a finished word can be on an empty sup after `c`.
            && (c.is_pada() || (p.is_in_derived_pada(i) && p.is_pada(i)))
            && n.has_adi(CHAV)
            && n.has_at(1, AM)
            && !c.has_text("praSAn")
            // A finished pada of a vakya keeps the `n` that is inside it.
            && !p.is_inside_derived_pada(i, true)
        {
            do_ru_adesha("8.3.7", p, i);
        } else {
            continue;
        }

        let ran = p.optional_run_at("8.3.2", i, |t| t.set_antya("~r"));
        if !ran {
            p.run_at("8.3.4", i, |t| t.set_antya("Mr"));
        }
    }

    Some(())
}

/// Returns whether the term before `i` (skipping empty terms) ends in an `a`-varna.
fn i_prev_has_a(p: &Prakriya, i: usize) -> bool {
    p.find_prev_where(i, |t| !t.is_empty())
        .is_some_and(|k| p.has(k, |t| t.has_antya(AA)))
}

fn try_ra_lopa(p: &mut Prakriya) -> Option<()> {
    for i in 0..p.terms().len() {
        let j = p.next_not_empty(i);
        let is_avasane = j.is_none();
        let is_khari = j.is_some_and(|j| p.has(j, |t| t.has_adi(KHAR)));

        // 8.3.15
        // TODO: next pada
        let c = p.get(i)?;
        let has_ru = c.has_antya('r') && !c.has_tag(T::FlagAntyaAcSandhi);
        if !has_ru {
            continue;
        }

        if j.is_some_and(|j| p.has(j, |t| t.has_adi('r'))) {
            p.run_at("8.3.14", i, op::antya(""));
            let mut j = i;
            let mut c = p.get(j)?;
            while j > 0 && c.is_empty() {
                // Needed for the "ऋ" (03.0017) abhyasa which becomes "a + r + r + ati"
                // due to "ruk~" Agama where the "r" is by itself (yanLuk)
                // 8.3.14 makes it "a + [] + r"
                // Ideally this would have been
                //      [ a + r ] + r + ati
                //      ar + r + ati
                //      A + r + ati
                // This implementation hack ignores the empty term (ra lopa) and applies
                // 6.3.111 rule to the abhyasa ("a") to effectively treat it like "ar"
                // instead of "a" + "r"
                j -= 1;
                c = p.get(j)?;
            }
            if c.is_hrasva() {
                let sub = al::to_dirgha(p.get(j)?.antya()?)?;
                // Placed here, otherwise this is vyartha. See `8.3.13` for the Qa case of
                // this rule.
                p.run_at("6.3.111", j, |t| t.set_antya_char(sub));
            }
        } else if c.ends_with("rr") {
            // Special implementation for apaspAH, etc.
            p.run_at("8.3.14", i, op::antya(""));
            let sub = al::to_dirgha(p.get(i)?.upadha()?)?;
            // Placed here, otherwise this is vyartha. See `8.3.13` for the Qa case of
            // this rule.
            p.run_at("6.3.111", i, |t| t.set_upadha_char(sub));
        }

        if p.is_pada(i) && (is_avasane || is_khari) {
            if j.is_some_and(|j| p.has(j, |t| t.is_sup())) {
                if p.has(i, |t| t.has_tag(T::Ru)) {
                    // payaHsu, ...
                    p.run_at("8.3.16", i, |t| t.set_antya("H"));
                }
                // Otherwise, we have gIrzu, etc.
            } else {
                let should_run = if p.nlp_mode() { !is_avasane } else { true };
                if should_run {
                    // vfkzaH, ...
                    p.run_at("8.3.15", i, |t| t.set_antya("H"));
                }
            }
        }
    }

    // `ru` can also be a term of its own, with the `a` in the previous term (rAma + ru~).
    for i in 0..p.terms().len() {
        let j = match p.next_not_empty(i) {
            Some(j) => j,
            None => break,
        };
        let is_match = p.has(i, |t| {
            t.has_antya('r')
                && t.has_tag(T::Ru)
                && (t.has_u_in(&["Bos", "Bagos", "aGos"])
                    || t.has_upadha(AA)
                    || (t.has_text("r") && i_prev_has_a(p, i)))
        }) && p.has(j, |t| t.has_adi(ASH));
        if !is_match {
            continue;
        }

        p.run_at("8.3.17", i, |t| t.set_antya("y"));
        if p.has(j, |t| t.has_adi(AC)) {
            // Though technically optional, avoid including other rules to prevent creating
            // noisy output.
            p.run_at("8.3.19", i, |t| t.set_antya(""));
        } else {
            p.run_at("8.3.22", i, |t| t.set_antya(""));
        }
    }

    Some(())
}

/// Returns whether the final sound of the term at `i` comes from a sup that an aluk-samasa kept
/// (hotuHputra). It is a pratyaya's visarga, so 8.3.41 (`apratyayasya`) does not apply.
fn visarga_is_from_aluk_sup(p: &Prakriya, i: usize) -> bool {
    p.has(i + 1, |t| t.is_sup() && t.has_tag(T::Aluk))
}

/// Converts "m" and "n" to the anusvara when a consonant follows.
///
/// Example: Sankate -> SaMkate
fn try_mn_to_anusvara(p: &mut Prakriya) -> Option<()> {
    for i in 0..p.terms().len() {
        if p.has(i, |t| t.has_antya('m')) && p.is_pada(i) {
            if let Some(i_next) = p.next_not_empty(i) {
                if p.has(i, |t| t.is(U::sam))
                    && p.has(i_next, |t| t.has_u("rAjf~^"))
                    && p.has(i_next + 1, |t| t.is(K::kvip))
                {
                    // samrAw, samrAjO, ...
                    p.step("8.3.25");
                } else if p.has(i_next, |t| t.has_adi(HAL)) {
                    p.run_at("8.3.23", i, |t| t.set_antya("M"));
                }
            }
        }
    }

    let mut ip = IndexPrakriya::new(p);
    ip.iter(|ip, i_x| {
        let x = ip.char_at(i_x);
        let i_y = ip.next(i_x)?;
        let y = ip.char_at(&i_y);

        if (x == 'm' || x == 'n') && JHAL.contains(y) {
            let t_x = ip.term_at(i_x);

            // In a finished pada of a vakya, the pada can end in a later, empty term (such as
            // the lost `su~` of `paSyan`), so the term of the `n` is not itself a pada.
            let ends_derived_pada = ip.is_term_end(i_x)
                && ip.p.is_in_derived_pada(i_x.i_term)
                && ip.p.is_pada(i_x.i_term);

            if t_x.is_pada() && ip.is_term_end(i_x)
                || ends_derived_pada
                || ip.p.is_inside_derived_pada(i_x.i_term, ip.is_term_end(i_x))
                || t_x.is(Unadi::qumsun)
                || t_x.has_text("pums") && !ip.p.has(i_x.i_term + 1, |t| t.is_pada())
            {
                // Don't make this change for "m" in a pratipadika, so that we can derive
                // "supums".
            } else {
                ip.run_for_char("8.3.24", i_x, "M");
            }
        }
        Some(i_y)
    });

    Some(())
}

/// Adds `Duw` after a pada-final `q` (8.3.29) or `n` (8.3.30) when `s` follows. The augment is
/// optional.
///
/// Example: `Svaliw sAye -> Svaliw tsAye`, `BavAn sAye -> BavAnt sAye`
///
/// (8.3.29 - 8.3.30)
fn try_add_dhut_agama(p: &mut Prakriya) -> Option<()> {
    for i in 0..p.terms().len() {
        let j = p.next_not_empty(i)?;
        let x = p.get(i)?;
        let y = p.get(j)?;
        if !(p.is_pada(i) && y.has_adi('s')) {
            continue;
        }
        let rule = if x.has_antya('q') {
            "8.3.29"
        } else if x.has_antya('n') && !y.is_pratyaya() {
            // The `s` must begin a following pada (nakArAntAt padAd uttarasya sakArasya), so a
            // sup or tin pratyaya after a pada-stem does not count. Example: `suhin + su`.
            "8.3.30"
        } else {
            continue;
        };
        p.optionally(rule, |rule, p| {
            p.insert_ending_pada(j, A::Duw);
            p.step(rule);
            it_samjna::run(p, j).ok();
        });
    }

    Some(())
}

/// Doubles a pada-final `N`, `R` or `n` that follows a short vowel when a vowel begins the next
/// pada. `N` takes `Nuw`, `R` takes `Ruw` and `n` takes `nuw` (yathAsaNkhya). The rule is nityam.
///
/// Example: `pratyaN Aste -> pratyaNN Aste`, `kurvan Aste -> kurvann Aste`
///
/// (8.3.32)
fn try_nuw_agama(p: &mut Prakriya) -> Option<()> {
    for i in 0..p.terms().len() {
        let j = p.next_not_empty(i)?;
        let x = p.get(i)?;
        let y = p.get(j)?;
        // `y` must begin a separate pada. Inside a samasa, the pada-ness of a member is marked by
        // an empty (lupta) sup between the members, so there `j != i + 1`.
        if !(j == i + 1 && p.is_pada(i) && y.has_adi(AC) && !y.is_pratyaya()) {
            continue;
        }
        let agama = match x.antya() {
            Some('N') => A::Nuw,
            Some('R') => A::Ruw,
            Some('n') => A::nuw,
            _ => continue,
        };

        // The sound before the final one might be in an earlier term.
        let text: String = p.terms()[..=i].iter().map(|t| t.text.as_str()).collect();
        let is_hrasva_before = text.chars().rev().nth(1).is_some_and(al::is_hrasva);
        if is_hrasva_before {
            p.insert_ending_pada(j, agama);
            p.step("8.3.32");
            it_samjna::run(p, j).ok();
        }
    }

    Some(())
}

/// Adds `tuk` after a pada-final `n` when `S` follows. The augment is optional and joins the
/// preceding pada ("pUrvAnta").
///
/// Example: `BavAn Sete -> BavAnt Sete`
///
/// (8.3.31)
fn try_tuk_agama(p: &mut Prakriya) -> Option<()> {
    for i in 0..p.terms().len() {
        let j = p.next_not_empty(i)?;
        let x = p.get(i)?;
        let y = p.get(j)?;
        // The `S` must begin a following pada, so a pratyaya does not count.
        if p.is_pada(i) && x.has_antya('n') && y.has_adi('S') && !y.is_pratyaya() {
            p.optionally("8.3.31", |rule, p| {
                p.insert_ending_pada(j, A::tuk);
                p.step(rule);
                if let Some(t) = p.get_mut(j) {
                    t.add_tag(T::Pada);
                }
                it_samjna::run(p, j).ok();
            });
        }
    }

    Some(())
}

/// Adds `kuk` after a pada-final `N` and `wuk` after a pada-final `R` when a `Sar` sound follows.
/// The pairing is yathAsaNkhya, and each augment is optional. Optionally, the varttika then
/// replaces the augment with its aspirate (`K`, `W`).
///
/// Example: `prAN Sete -> prANk Sete`, `vaR Sete -> vaRw Sete`
///
/// (8.3.28, varttika 8.3.28.1)
fn try_kuk_wuk_agama(p: &mut Prakriya) -> Option<()> {
    for i in 0..p.terms().len() {
        let j = p.next_not_empty(i)?;
        let x = p.get(i)?;
        let y = p.get(j)?;
        if !(p.is_pada(i) && y.has_adi(SHAR)) {
            continue;
        }
        let (agama, dvitiya) = if x.has_antya('N') {
            (A::kuk, "K")
        } else if x.has_antya('R') {
            (A::wuk, "W")
        } else {
            continue;
        };
        let added = p.optionally("8.3.28", |rule, p| {
            p.insert_ending_pada(j, agama);
            p.step(rule);
            // The augment is part of the preceding pada ("pUrvAnta").
            if let Some(t) = p.get_mut(j) {
                t.add_tag(T::Pada);
            }
            it_samjna::run(p, j).ok();
        });
        if added {
            // "chayo dvitIyAH Sari pOzkarasAdeH"
            p.optional_run_at(Varttika("8.3.28.1"), j, |t| {
                t.set_antya(dvitiya);
                t.add_tag(T::FlagpOzkarasAde);
            });
        }
    }

    Some(())
}

/// Runs rules that modify the visarjanIya (visarga).
/// (8.3.34 - 8.3.54)
fn try_visarjaniyasya(p: &mut Prakriya) -> Option<()> {
    let is_it_ut_upadha = |x: &Term| x.has_upadha('i') || x.has_upadha('u');
    let is_samasa = |p: &Prakriya, i_x| p.has(i_x + 1, |t| t.is_empty() && t.is_pada());

    for i_x in 0..p.terms().len() {
        let x = match p.get_if(i_x, |t| t.has_antya('H')) {
            Some(t) => t,
            None => continue,
        };

        let i_y = p.next_not_empty(i_x)?;
        let y = p.get(i_y)?;

        if y.has_adi(SHAR) {
            p.optional_run_at("8.3.36", i_x, |t| t.set_antya("s"));
        } else if y.has_at(1, SHAR) {
            p.run_at("8.3.35", i_x, |_| {});
        } else if y.has_adi(KU_PU) {
            if x.has_u_in(&["namas", "puras"]) && x.is_gati() {
                p.run_at("8.3.40", i_x, |t| t.set_antya("s"));
            } else if is_it_ut_upadha(x) && !x.is_pratyaya() && !visarga_is_from_aluk_sup(p, i_x) {
                p.run_at("8.3.41", i_x, |t| t.set_antya("z"));
            } else if x.has_u("tiras") && x.is_gati() {
                p.optional_run_at("8.3.42", i_x, |t| t.set_antya("s"));
            } else if x.ends_with("aH") && is_samasa(p, i_x) && !x.is_avyaya() && y.is_u(Au::qukfY)
            {
                p.run_at("8.3.46", i_x, |t| t.set_antya("s"));
            } else if x.has_text("BAH") && y.has_text("kar") {
                // TODO: rest of kaskAdi
                p.run_at("8.3.48", i_x, |t| t.set_antya("s"));
            } else if x.has_tag(T::Ru) && y.is_pratyaya() {
                if x.has_antya(IN1) {
                    // sarpizpASam, ...
                    p.run_at("8.3.39", i_x, |t| t.set_antya("z"));
                } else {
                    // yaSaskAmyati, svaHkAmyati,
                    p.run_at("8.3.38", i_x, |t| t.set_antya("s"));
                }
            } else {
                // TODO: jihvamuliya and upadhmaniya
                p.run_at("8.3.37", i_x, |t| t.set_antya("H"));
            }
        } else {
            p.run_at("8.3.34", i_x, |t| t.set_antya("s"));
        }
    }

    Some(())
}

#[derive(Debug)]
struct ShaPrakriya<'a> {
    p: &'a mut Prakriya,
    index: CharIndex,
    done: bool,
}

impl<'a> ShaPrakriya<'a> {
    fn new(p: &'a mut Prakriya, i_term: usize, i_char: usize) -> Self {
        Self {
            p,
            index: CharIndex { i_term, i_char },
            done: false,
        }
    }

    /// Returns a reference to the current term.
    fn term(&self) -> &Term {
        self.p.get(self.index.i_term).expect("ok")
    }

    fn i_prev(&self) -> Option<usize> {
        self.p.find_prev_where(self.index.i_term, |t| !t.is_empty())
    }

    fn has_upasarga_in(&self, values: &[Upasarga]) -> bool {
        if let Some(i_prev) = self.i_prev() {
            self.p.has(i_prev, |t| t.is_any_upasarga(values))
        } else {
            false
        }
    }

    fn try_block(&mut self, rule: impl Into<Rule>) {
        if !self.done {
            self.p.step(rule);
        }
        self.done = true;
    }

    fn try_shatva(&mut self, rule: impl Into<Rule>) {
        if !self.done {
            self.p.run_at(rule, self.index.i_term, |t| {
                t.set_at(self.index.i_char, "z")
            });
        }
        self.done = true;
    }

    fn try_run_with(&mut self, rule: impl Into<Rule>, func: impl Fn(&mut Prakriya)) {
        if !self.done {
            self.p.run(rule.into(), func);
        }
        self.done = true;
    }

    fn optional_try_shatva(&mut self, rule: impl Into<Rule>) -> bool {
        if !self.done {
            let done = self.p.optional_run_at(rule, self.index.i_term, |t| {
                t.set_at(self.index.i_char, "z")
            });
            self.done = done;
            done
        } else {
            false
        }
    }
}

fn run_shatva_rules_at_char_index(sp: &mut ShaPrakriya) -> Option<()> {
    use Gana::*;

    let i_term = sp.index.i_term;
    let i_char = sp.index.i_char;
    let t = sp.term();

    // Skip abhyasas since we handle these as part of the dhatu rules. An abhyasa that copies a
    // pratyaya is the exception: its `s` is that of a pratyaya, so 8.3.59 applies to it.
    if t.is_abhyasa() && !t.has_tag(T::Pratyaya) {
        return None;
    }

    // Skip *uṇādi pratyaya*s that don't allow satva.
    if t.is(Unadi::isan) {
        return None;
    }

    // Various niyamas on shatva
    // -------------------------
    let maybe_i_upasarga = sp.p.find_prev_where(i_term, |t| t.is_upasarga());
    let inku = if let Some(i) = maybe_i_upasarga {
        let upasarga = sp.p.get(i).expect("ok");
        is_inku_for_shatva(upasarga)
    } else {
        false
    };

    if (t.starts_with("s") && t.has_at(1, 'r'))
        || t.has_u_in(&["sf\\px", "sf\\ja~", "sf\\ja~\\", "spf\\Sa~", "spfha"])
    {
        // visfpa
        // TODO: savanAdi
        sp.try_block("8.3.110");
    } else if (t.is(D::sAti) && t.is_pratyaya())
        || (t.has_tag(T::FlagSaAdeshadi) && sp.p.prev_char_index(&sp.index).is_none())
    {
        // daDisAt, daDi siYcati
        sp.try_block("8.3.111");
    } else if t.has_u("zi\\ca~^") && sp.p.has(i_term + 1, |t| t.is_yan()) {
        // aBisesicyate
        sp.try_block("8.3.112");
    } else if t.has_u_in(&["ziDa~"]) && sp.has_upasarga_in(&[U::pari, U::aBi, U::vi]) {
        // Based on commentary, this seems to apply only for abhi-sidh and
        // pari-sidh. SK has vi-sidh.
        sp.try_block("8.3.113");
    } else if t.has_text("saQ") {
        // parisoQa, parisoQum, ...
        //
        // The rule says "soQ" but "soQ" appears only after rule 8.3.13, which itself can occur
        // only after rule 8.4.41.
        sp.try_block("8.3.115");
    } else if inku
        && t.has_u_in(&["stanBu~", "zivu~", "zaha~\\"])
        && sp.p.has(i_term + 1, |t| t.is(V::caN))
    {
        // paryatasTabat, paryazIsivat, ...
        //
        // Per varttika, this is specifically for the abhyasa, not the dhatu.
        // sp.try_block("8.3.116");
    } else if t.has_u("zu\\Y") && sp.p.has(i_term + 1, |t| t.is(V::sya) || t.is_san()) {
        // aBisozyati, ...
        sp.try_block("8.3.117");
    } else if inku && sp.p.terms().last()?.has_lakara(Lit) && i_term > 0 {
        let i_abhyasa = i_term - 1;
        let has_abhyasa = sp.p.has(i_abhyasa, |t| t.is_abhyasa() && !t.is_empty());
        if t.has_u("za\\dx~") && has_abhyasa {
            // nizasAda, ...
            sp.try_run_with("8.3.118", |p| p.set(i_abhyasa, |t| t.set_adi("z")));
        } else if t.has_u("zva\\nja~\\") && has_abhyasa {
            // parizasvaje, ...
            sp.try_run_with(Varttika("8.3.118.1"), |p| {
                p.set(i_abhyasa, |t| t.set_adi("z"))
            });
        }
    }

    // Rules that condition on an upasarga
    // -----------------------------------
    // In general, various terms might intervene between the upasarga and the dhatu. Examples:
    //
    // 1. an abhyAsa (upa-sa-sAra)
    // 2. aw-Agama (sam-a-smarat)
    // 3. suw-Agama (pari-z-karoti, pary-a-z-karot)
    //
    // The rules here have three main sections:
    //
    // a. All terms -- no vyayAya
    // b. Up to sita -- aw-vyavAya OK
    // c. stha to sita -- abhyAsa-vyavAya and aw-vyavAya OK

    let term = sp.term();
    let maybe_i_prev =
        sp.p.find_prev_where(i_term, |t| t.is_upasarga() || t.is_pratipadika());
    if maybe_i_prev.is_some() {
        let i_prev = maybe_i_prev?;

        // No gap between upasarga and dhatu.
        let no_vyavaya = i_prev + 2 == i_term;
        // Gap between upasarga and dhatu is aw-Agama.
        let at_vyavaya = i_prev + 3 == i_term && sp.p.has(i_prev + 2, |t| t.is(A::aw));
        // Gap between upasarga and dhatu is just an abhyasa.
        let abhyasa_vyavaya = i_prev + 3 == i_term
            && sp.p.has(i_prev + 2, |t| t.is_abhyasa())
            && !sp.p.has(i_prev, |t| t.has_tag(T::FlagAntyaAcSandhi));

        // Check both upadesha and gana to avoid matching dhatus in other ganas.
        const SU_TO_STUBH: &[(&str, Gana)] = &[
            ("zu\\Y", Svadi),
            ("zU", Tudadi),
            ("zo\\", Divadi),
            ("zwu\\Y", Adadi),
            ("zwuBu~\\", Bhvadi),
        ];
        const SU_ADI: &[(&str, Gana)] = &[
            ("zu\\Y", Svadi),
            ("zU", Tudadi),
            ("zo\\", Divadi),
            ("zwu\\Y", Adadi),
            ("zwuBu~\\", Bhvadi),
            ("zWA\\", Bhvadi),
            ("ziDa~", Bhvadi),
            ("ziDU~", Bhvadi),
            ("zi\\ca~^", Tudadi),
            ("za\\nja~", Bhvadi),
            ("zva\\nja~\\", Bhvadi),
        ];
        const SEV_ADI: &[(&str, Gana)] = &[
            ("zevf~\\", Bhvadi),
            // TODO: sita, saya
            ("zivu~", Divadi),
            ("zaha~\\", Bhvadi),
            // TODO: suw-Agama
            ("zwu\\Y", Adadi),
            ("zva\\nja~\\", Bhvadi),
        ];

        let prev = sp.p.get(i_prev)?;
        let inku = is_inku_for_shatva(prev);
        let has_dhatu_in = |d: &Term, items: &[(&str, Gana)]| {
            items.iter().any(|(u, g)| d.has_gana(*g) && d.has_u(u))
        };

        // By 8.3.64, zatva also occurs for the abhyasa of dhatus starting with sthA in 8.3.65 and
        // ending with 8.3.70 inclusive.
        if no_vyavaya || at_vyavaya || abhyasa_vyavaya {
            if has_dhatu_in(term, SEV_ADI) || term.is(A::suw) {
                // Rules 8.3.70 and 8.3.71 take priority over 8.3.65 so that we can handle `stu` correctly.
                if prev.is_any_upasarga(&[U::pari, U::ni, U::vi]) {
                    // TODO: also exclude sita
                    let is_siv_adi = !term.has_u("zevf~\\");
                    if is_siv_adi {
                        // "siv" follows "sita" which means we lose "at_vyavaya" and
                        // "abhyava_vyavaya". But 8.3.71 allows "at_vyavaya" again.
                        //
                        // The rule says "aw-vyavAye 'pi" but the KV heavily implies this is
                        // optional strictly for "aw" and mandatory otherwise.
                        if at_vyavaya {
                            sp.optional_try_shatva("8.3.71");
                            sp.done = true;
                        } else if no_vyavaya {
                            sp.try_shatva("8.3.70");
                        }
                    } else {
                        // Other terms (sev, sita) are allowed in any condition.
                        sp.try_shatva("8.3.70");
                    }
                }
            }

            // Avoid `else if` here so we can match svanj again (pratyazvaNkta)
            let term = sp.term();
            let prev = sp.p.get(i_prev)?;
            // senaya: the nama-dhatu `senA + Ric`. Its base `sen` and the `Ric` are separate terms.
            let is_senaya = term.is_pratipadika()
                && term.has_text("sen")
                && sp
                    .p
                    .next_not_empty(i_term)
                    .is_some_and(|j| sp.p.has(j, |t| t.is_nic()));
            if inku && (has_dhatu_in(term, SU_ADI) || is_senaya) {
                let is_stha_adi = !has_dhatu_in(term, SU_TO_STUBH);
                if no_vyavaya || at_vyavaya || (abhyasa_vyavaya && is_stha_adi) {
                    sp.try_shatva("8.3.65");
                }
            } else if inku && term.has_u("za\\dx~") {
                let code = "8.3.66";
                if prev.is(U::prati) {
                    sp.try_block(code);
                } else {
                    sp.try_shatva(code);
                }
            } else if term.has_u("stanBu~") {
                if prev.is(U::ava) {
                    sp.optional_try_shatva("8.3.68");
                } else if inku {
                    // > aprateḥ ityetadiha na anuvartate, tena etadapi bhavati, pratiṣṭabhnāti,
                    // > prayaṣṭabhnāt, pratitaṣṭambha
                    // -- Kashika on 8.3.67
                    sp.try_shatva("8.3.67");
                }
            } else if term.has_u("svana~") && prev.is_any_upasarga(&[U::ava, U::vi]) {
                // vizvanati, visvanati
                sp.optional_try_shatva("8.3.69");
            }

            let dhatu = sp.term();
            if sp.done && dhatu.has_adi('z') {
                let i_abhyasa = i_term - 1;
                let is_stha_adi = !has_dhatu_in(dhatu, SU_TO_STUBH);
                if sp.p.has(i_abhyasa, |t| t.is_abhyasa() && t.has_adi('s')) && is_stha_adi {
                    sp.p.run_at("8.3.64", i_abhyasa, |t| t.set_adi("z"));
                }
            }
        }

        // TODO: are these also at-vyavAya? Unclear from examples, so assume no.
        if no_vyavaya {
            let dhatu = sp.term();
            let prev = sp.p.get(i_prev)?;
            if prev.is_any_upasarga(&[U::anu, U::vi, U::pari, U::aBi, U::ni])
                && dhatu.has_u("syandU~\\")
            {
                sp.optional_try_shatva("8.3.72");
                sp.done = true;
            } else if prev.is_any_upasarga(&[U::vi, U::pari]) && dhatu.has_u("ska\\ndi~r") {
                if prev.is(U::vi) {
                    if !sp.p.has(i_term + 1, |t| t.is_nistha()) {
                        sp.optional_try_shatva("8.3.73");
                    }
                } else {
                    sp.optional_try_shatva("8.3.74");
                }
            } else if prev.is_any_upasarga(&[U::nis, U::ni, U::vi])
                && dhatu.has_u_in(&["sPura~", "sPula~"])
            {
                sp.optional_try_shatva("8.3.76");
            } else if prev.is(U::vi) && dhatu.has_u("skanBu~") {
                sp.try_shatva("8.3.77");
            } else if ((prev.is_upasarga() && prev.has_antya(IN1)) || prev.has_u_in(&["prAdus", "prAdur"]))
                && (dhatu.has_u("asa~") && dhatu.has_text("s"))
                // yac-paraH
                && sp
                    .p
                    .has_next_non_empty(sp.index.i_term, |t| t.has_adi('y') || t.has_adi(AC))
            {
                // aBizanti, nizanti, ...
                sp.try_shatva("8.3.87");
            }
        }

        let term = sp.term();
        let is_pada_adi = sp.index.i_char == 0
            && sp.index.i_term > 0
            && sp.p.has(sp.index.i_term - 1, |t| t.is_pada());
        if term.is_dhatu() && term.has_tag(T::FlagSaAdeshadi) && is_pada_adi {
            sp.try_block("8.3.111");
            sp.p.debug(format!("{:?}", sp.index));
        }
    }

    let term = sp.term();
    if i_term > 0 && term.is_samasa() {
        // TODO: these rules assume one term per pratipadika.
        let i_purva = sp.p.find_prev_where(i_term, |t| !t.is_empty())?;
        let purva = sp.p.get(i_purva)?;
        let uttara = term;

        if sp.index.i_char != 0 {
            // These rules change only the initial `s` of the uttarapada.
        } else if purva.has_text_in(&["mAtur", "pitur", "mAtuH", "pituH"]) && uttara.has_u("svasf")
        {
            // mAtuHzvasA, mAtuHsvasA
            sp.optional_try_shatva("8.3.85");
        } else if purva.has_text("aNguli") && uttara.has_u("saNga") {
            // aNgulizaNga
            sp.try_shatva("8.3.80");
        } else if purva.has_text("BIru") && uttara.has_u("sTAna") {
            // BIruzWAna
            sp.try_shatva("8.3.81");
        } else if purva.has_text_in(&["agni", "agnI"])
            && uttara.has_u_in(&["stut", "stoma", "soma"])
        {
            // agnizwut, agnIzoma (after 6.3.27)
            sp.try_shatva("8.3.82");
        } else if purva.has_text_in(&["mAtf", "pitf"]) && uttara.has_u("svasf") {
            // mAtfzvasA, ...
            sp.try_shatva("8.3.84");
        } else if purva.has_text_in(&["vi", "ku", "Sami", "pari"]) && uttara.has_u("sTala") {
            // vizWala, ...
            sp.try_shatva("8.3.96");
        } else if purva.has_text_in(&[
            "amba", "Amba", "go", "BUmi", "savya", "apa", "dvi", "tri", "ku", "Seku", "SaNku",
            "aNgu", "maYji", "puYji", "parame", "barhis", "divi", "agni",
        ]) && uttara.has_u("sTa")
        {
            // ambazWa, ...
            sp.try_shatva("8.3.97");
        }
    } else if term.has_upadha(IK)
        && term.has_antya('s')
        && sp.p.has(i_term + 1, |t| t.is_taddhita() && t.has_adi('t'))
    {
        // sarpizwama, ...
        sp.try_shatva("8.3.101");
    }

    // General rules
    // -------------

    let term_view = sp.p.pratyaya(i_term);
    let is_apadanta = match &term_view {
        Some(v) => !v.is_empty(),
        None => false,
    };
    let adesha_pratyaya = match &term_view {
        Some(v) => v.last().has_tag_in(&PRATYAYA_S),
        None => false,
    };
    let in_koh = match sp.p.find_prev_where(i_term, |t| !t.is_empty()) {
        Some(i_prev) if !crosses_pada(sp.p, i_prev, i_term) => {
            sp.p.has(i_prev, |t| t.has_antya(IN_KU))
        }
        _ => false,
    };
    if in_koh && is_apadanta && adesha_pratyaya {
        const SVIDI_SVADI: &[&str] = &[
            "YizvidA~\\",
            "YizvidA~",
            "zvi\\dA~",
            "zvada~\\",
            "zvada~",
            "zaha~",
            "zaha~\\",
        ];
        let term = sp.term();
        // Use `find_next_where` to find `san` because position of `san` is uncertain due to iw-Agama
        // and ni-pratyaya. `z` is part of the rule.
        let shan =
            sp.p.find_next_where(i_term, |t| t.is(Sanadi::san) && t.has_adi('z'));

        let prev_is_abhyasa = i_term > 0 && sp.p.has(i_term - 1, |t| t.is_abhyasa());
        if shan.is_some() && prev_is_abhyasa {
            let nau = sp.p.has(i_term + 1, |t| t.is_ni_pratyaya());

            // Prefer `has_u_in` over `has_text_in` because `has_u_in` is more reliable and doesn't
            // include sound changes.
            // TODO: does this overgenerate?
            if nau && term.has_u_in(SVIDI_SVADI) {
                sp.try_block("8.3.62");
            } else {
                let code = "8.3.61";
                if term.has_u("zwu\\Y") || nau {
                    // stu -> tuzwUsati
                    // siv -> sizevayizati
                    sp.try_shatva(code);
                } else {
                    // sisikzati
                    sp.try_block(code);
                }
            }
        }
    }
    let mut is_num_visarjaniya_shar = false;
    let inku = match sp.p.prev_char_index(&sp.index) {
        // The nimitta must be in the same pada as the `s` (e.g. not the `e` of `guRe` before the
        // `s` of `asmin` in `guRe'smin`).
        Some(i_y) if crosses_pada(sp.p, i_y.i_term, i_term) => false,
        Some(i_y) => {
            let y = sp.p.char_at_index(&i_y)?;
            if IN_KU.contains(y) {
                sp.index.i_term != i_y.i_term || adesha_pratyaya
            } else {
                let is_num = y == 'M' && sp.p.has(i_y.i_term, |t| t.has_tag(T::FlagNum));
                is_num_visarjaniya_shar = is_num || y == 'H' || SHAR.contains(y);

                if is_num_visarjaniya_shar {
                    // Per commentaries, allow at most one num-visarjaniya-shar sound in-between.
                    match sp.p.prev_char_index(&i_y) {
                        Some(i_x) => {
                            let x = sp.p.char_at_index(&i_x)?;
                            IN_KU.contains(x)
                        }
                        None => false,
                    }
                } else {
                    false
                }
            }
        }
        None => false,
    };

    let is_antya = sp.p.next_char_index(&sp.index).is_none();

    let term = sp.p.pratyaya(i_term)?;
    let is_pratyaya_s = term.last().has_tag_in(&PRATYAYA_S);
    if inku && is_pratyaya_s && !is_antya {
        // For zRus, etc. -- we want to change the first s here, not the second.
        let is_first_s_of_term = i_char == 0;

        let t = sp.p.get(i_term)?;
        if t.is_dhatu() && !is_first_s_of_term {
            return None;
        }

        if term.last().is(D::sAti) {
            // agnisAt ...
            sp.try_block("8.3.111");
        } else if term.last().is_unadi()
            && (term.last().is(Unadi::sara)
                && i_term > 0
                && sp.p.has(i_term - 1, |t| t.has_text_in(&["kf", "DU"])))
        {
            // Do nothing.
        } else {
            // General case.
            if is_num_visarjaniya_shar {
                sp.p.step("8.3.58");
            }
            sp.try_shatva("8.3.59");
        }
    } else if inku && !is_antya {
        let i_y = sp.p.next_char_index(&sp.index)?;
        let y_term = sp.p.get(i_y.i_term)?;
        if y_term.is_pratyaya()
            && AC.contains(sp.p.char_at_index(&i_y)?)
            && !sp.p.get(i_term)?.is_dhatu()
        {
            sp.try_shatva("8.3.58");
        }
    }

    Some(())
}

/// 8.3.56 saheH sAqaH saH: the `s` of `sAq`, the form that `sah` takes before a pada boundary,
/// becomes `z`, as in `turAzAw`. The other forms of `sah` keep `s`, as in `turAsAham`.
fn try_shatva_of_saq(p: &mut Prakriya) {
    for i in 0..p.terms().len() {
        let t = &p.terms()[i];
        let is_sah = (t.is_dhatu() && t.has_u_in(&["zaha~\\", "zaha~"]))
            // A pratipadika that is given as such, such as `turAsAh`.
            || t.u.as_ref().is_some_and(|u| u.ends_with("sAh"));
        if is_sah && t.text.ends_with("sAq") {
            p.run_at("8.3.56", i, |t| {
                let stem = t.text.len() - "sAq".len();
                let text = format!("{}zAq", &t.text[..stem]);
                t.set_text(&text);
            });
        }
    }
}

fn run_shatva_rules(p: &mut Prakriya) -> Option<()> {
    // Before the other rules, so that 8.3.111 does not keep the `s` of a pada-initial `sAq`.
    try_shatva_of_saq(p);

    // Iterate in reverse order so that we can produce `san` -> `zan`, which can then trigger
    // 8.3.61.
    //
    // Use a `bytes()` iterator because `chars()` doesn't support `.enumerate().rev()`
    let n = p.terms().len();
    for i_term in (0..n).rev() {
        let t = &p.terms()[i_term];
        let len_t = t.len();
        for i_char in (0..len_t).rev() {
            let c = p.terms()[i_term].text.as_bytes()[i_char] as char;
            if c == 's' {
                let mut sp = ShaPrakriya::new(p, i_term, i_char);
                run_shatva_rules_at_char_index(&mut sp);
            }
        }
    }

    // Other s -> z rules
    xy_rule(
        p,
        |x, _| {
            // Also include SAsu~\\ for ASizO, etc.
            x.is_any_u(&[Au::vasa_1, Au::SAsu_u, Au::SAsu_a, Au::Gasx])
                && ((x.has_upadha(IN_KU) && x.has_antya('s'))
                // HACK for UsatuH (U + s + atuH)
                || x.has_text("s"))
        },
        |p, i, _| {
            p.run_at("8.3.60", i, op::antya("z"));
        },
    );

    Some(())
}

fn try_murdhanya_for_dha_in_tinanta(p: &mut Prakriya) -> Option<()> {
    let i = p.terms().len() - 1;
    if i == 0 {
        return None;
    }

    let tin = p.get(i)?;
    let la = tin.lakara?;

    let dha = tin.has_adi('D');
    let shidhvam_lun_lit = p.get(i - 1)?.has_text("zI") || matches!(la, Lun | Lit);

    // The anga ends at its last sound that is not an Agama. Search no further back than the last
    // dhatu, so that an upasarga is never taken as the anga when the terms of the dhatu are empty
    // or Agamas (aDi + A + p + i + Dvam -> aDyApiDvam, not aDyApiQvam).
    let i_dhatu = p.find_prev_where(i, |t| t.is_dhatu())?;
    let i_anga = p.find_prev_where(i, |t| !t.is_empty() && !t.is_agama())?;
    if i_anga < i_dhatu {
        return None;
    }
    let allow_it_agama_as_in = if shidhvam_lun_lit && dha {
        false // p.op_optional(Rule::Kaumudi("2258"), |_| {})
    } else {
        false
    };

    let inah = if allow_it_agama_as_in {
        p.find_prev_where(i, |t| t.is_it_agama()).is_some()
    } else {
        let anga = p.get(i_anga)?;
        anga.has_antya(IN2)
    };

    if inah && shidhvam_lun_lit && dha {
        if p.has(i_anga + 1, |t| t.is_it_agama()) {
            p.optional_run_at("8.3.79", i, op::adi("Q"));
        } else {
            p.run_at("8.3.78", i, op::adi("Q"));
        }
    }

    Some(())
}

/// Optionally deletes the pada-final `y` or `v` that follows an `a`-varna (8.3.19).
///
/// This is the `y` or `v` of 6.1.78: vane udakam -> vanay udakam -> vana udakam. The other option
/// keeps the `y` or `v`. (The `y` of 8.3.17 is handled in `try_ra_lopa`.)
fn try_lopa_shakalyasya(p: &mut Prakriya) -> Option<()> {
    // Only for the padas of a vakya. Inside a pada, the `y` or `v` is followed by other terms of
    // the same pada.
    if p.stage != Stage::Vakya {
        return Some(());
    }
    for i in 0..p.terms().len() {
        let j = match p.next_not_empty(i) {
            Some(j) => j,
            None => break,
        };
        let is_match = p.is_pada(i)
            && p.has(i, |t| {
                t.has_tag(T::FlagEcYavayav)
                    && !t.is_empty()
                    && (t.has_antya('y') || t.has_antya('v'))
                    && (t.has_upadha(AA) || (t.text.len() == 1 && i_prev_has_a(p, i)))
            })
            && p.has(j, |t| t.has_adi(ASH));
        if is_match {
            p.optional_run_at("8.3.19", i, |t| t.set_antya(""));
        }
    }

    Some(())
}

pub fn run(p: &mut Prakriya) {
    // Use `set` for performance to avoid running useless rules.
    let mut set = p.sound_set();

    if set.contains('n') || set.contains('m') {
        try_na_adesha(p);
        set = p.sound_set();
    }

    if set.contains('r') {
        try_ra_lopa(p);
    }

    if set.contains('y') || set.contains('v') {
        try_lopa_shakalyasya(p);
        set = p.sound_set();
    }

    if set.contains_any("mn") {
        try_mn_to_anusvara(p);
    }

    if set.contains_any("NR") {
        try_kuk_wuk_agama(p);
    }

    if set.contains_any("qn") {
        try_add_dhut_agama(p);
    }

    if set.contains_any("nNR") {
        try_nuw_agama(p);
    }

    if set.contains('n') {
        try_tuk_agama(p);
    }

    if set.contains_any("rsH") {
        try_visarjaniyasya(p);
    }

    let set = p.sound_set();
    if set.contains_any("s") {
        // Runs rules that make a sound mUrdhanya when certain sounds precede.
        //
        // Example: `nesyati -> nezyati`
        //
        // (8.3.55 - 8.3.119)
        run_shatva_rules(p);
    }

    if set.contains('D') {
        try_murdhanya_for_dha_in_tinanta(p);
    }
}

use crate::args::Agama as A;
use crate::args::Aupadeshika as Au;
use crate::args::BaseKrt as K;
use crate::args::Gana;
use crate::args::Lakara::*;
use crate::args::Sanadi as S;
use crate::args::Unadi;
use crate::args::Upasarga as U;
use crate::args::Vikarana as V;
use crate::core::operators as op;
use crate::core::Rule::Varttika;
use crate::core::{Code, Prakriya, Rule, Tag as T, Term, TermView};
use crate::ganapatha::{ANUSHATIKADI_SPLITS, SVAGATADI};
use crate::sounds as al;
use crate::sounds::{Set, AC, HAL, IK};

const HRASVA: Set = Set::from("aiufx");

impl Term {
    /// Tries guna of the term's penultimate sound.
    fn try_upadha_guna(&mut self) {
        if let Some(a) = self.upadha() {
            if let Some(sub) = al::to_guna(a) {
                self.set_upadha(sub);
                self.add_tag(T::FlagGuna);
            }
        }
    }

    /// Tries guna of the term's last sound.
    fn try_antya_guna(&mut self) {
        if let Some(a) = self.antya() {
            if let Some(sub) = al::to_guna(a) {
                self.set_antya(sub);
                self.add_tag(T::FlagGuna);
            }
        }
    }

    /// Tries vrddhi of the term's penultimate sound.
    fn try_upadha_vrddhi(&mut self) {
        if let Some(a) = self.upadha() {
            if let Some(sub) = al::to_vrddhi(a) {
                self.set_upadha(sub);
                self.add_tag(T::FlagVrddhi);
            }
        }
    }

    /// Tries vrddhi of the term's last sound.
    fn try_antya_vrddhi(&mut self) {
        if let Some(a) = self.antya() {
            if let Some(sub) = al::to_vrddhi(a) {
                self.set_antya(sub);
                self.add_tag(T::FlagVrddhi);
            }
        }
    }
}

struct GunaVrddhiPrakriya<'a> {
    p: &'a mut Prakriya,
    /// The index of the term that potentially receives guna.
    i_anga: usize,
    /// The index of the start of the view that potentially conditions guna.
    i_next: usize,
    /// The index of the end of the view that potentially conditions guna.
    i_p: usize,
    /// Whether guna/vrddhi has been decided for this anga.
    locked: bool,
}

impl<'a> GunaVrddhiPrakriya<'a> {
    /// Creates a new prakriya wrapper that specializes in guna/vrddhi changes.
    fn new(p: &'a mut Prakriya, i_anga: usize, i_next: usize, i_p: usize) -> Self {
        debug_assert!(i_next <= i_p);
        Self {
            p,
            i_anga,
            i_next,
            i_p,
            locked: false,
        }
    }

    /// Returns the anga that might receive guna/vrddhi.
    fn anga(&self) -> &Term {
        self.p.get(self.i_anga).expect("ok")
    }

    /// Returns the term that might condition guna/vrddhi.
    fn next_view(&self) -> TermView {
        self.p.view(self.i_next, self.i_p).expect("ok")
    }

    /// Checks a standard list of rules that block guna/vrddhi
    fn check_blocking_rules(&mut self) {
        if self.locked {
            return;
        }

        let anga = self.anga();
        let n = self.next_view();

        if anga.has_tag_in(&[T::FlagAtLopa, T::FlagGunaApavada]) {
            self.locked = true;
        } else if self.p.has(self.i_anga + 1, |t| {
            t.is_dhatu() && t.is_empty() && t.has_tag(T::FlagAtLopa)
        }) && n.has_tag(T::Ardhadhatuka)
        {
            self.try_block("1.1.4");
        } else if n.is_knit() && !(n.has_tag(T::Rit) && is_non_ik_upadha(anga)) {
            // 1.1.5 blocks only the guna/vrddhi of `ik` vowels (1.1.3). The `a --> A` of 7.2.116
            // is not an `ik` change, so a `Rit` pratyaya such as the kirac of `ASira` (1.52)
            // can still cause it even though it is kit.
            self.try_block("1.1.5");
        } else if anga.is_any_u(&[Au::dIDIN, Au::vevIN]) || anga.is_it_agama() {
            self.try_block("1.1.6");
        } else if !n.has_tag(T::Pratyaya) {
            self.locked = true;
        }
    }

    /// Blocks guna/vrddhi with the given `rule`.
    fn try_block(&mut self, rule: Code) {
        self.try_run(rule, |_| {});
    }

    /// Tries `func` and blocks further guna/vrddhi changes if it succeeds.
    fn try_run(&mut self, rule: Code, func: impl Fn(&mut Term)) {
        if !self.locked {
            self.p.run_at(rule, self.i_anga, func);
            self.locked = true;
        }
    }

    /// Tries `func` optionally and blocks further guna/vrddhi changes if it succeeds.
    fn run_optional(&mut self, rule: Code, func: impl Fn(&mut Term)) {
        if !self.locked {
            let ran = self.p.optional_run_at(rule, self.i_anga, func);
            self.locked = ran;
        }
    }
}

/// Returns whether the anga ends in a consonant and has `a` as its upadha, so that only the `a -->
/// A` of 7.2.116 (not an `ik` change) is possible.
fn is_non_ik_upadha(anga: &Term) -> bool {
    anga.has_upadha('a') && anga.has_antya(HAL)
}

/// Returns the index of the first term with a vowel if 7.3.3 applies to it: it is a pada whose only
/// vowel is a final `ik` that becomes `y` or `v` before the next term (`su` in `su + aSva`).
fn find_padanta_yv(p: &Prakriya) -> Option<usize> {
    let i = p.find_first_where(|t| t.has_ac())?;
    let t = p.get(i)?;
    // The pada is followed by its empty sup.
    let is_pada = p.has(i + 1, |x| x.is_empty() && x.is_pada());
    let is_i = t.text.ends_with(['i', 'I']);
    let is_u = t.text.ends_with(['u', 'U']);
    if !is_pada || !(is_i || is_u) || t.text.chars().filter(|c| al::is_ac(*c)).count() != 1 {
        return None;
    }

    // Before a similar vowel, there is no `y` or `v`.
    let next = p.get(p.next_not_empty(i)?)?.adi()?;
    let is_similar = if is_i { "iI" } else { "uU" }.contains(next);
    (al::is_ac(next) && !is_similar).then_some(i)
}

/// Returns whether the stem before the taddhita at `i_n` is in *svAgatAdi* (7.3.7). `i_yv` is the
/// term whose final `ik` would become `y` or `v`, if any.
fn is_svagatadi(p: &Prakriya, i_yv: Option<usize>, i_n: usize) -> Option<bool> {
    let i = p.find_first_where(|t| t.has_ac())?;
    if i >= i_n {
        // The stem has no vowel of its own (`stry`), so it cannot be in the gana.
        return Some(false);
    }
    let mut stem = p.get(i)?.text.clone();
    // The gana has its words with sandhi: `su + Agata` is `svAgata`.
    if i_yv.is_some() {
        let ik = stem.pop()?;
        stem.push(if matches!(ik, 'i' | 'I') { 'y' } else { 'v' });
    }
    for t in &p.terms()[i + 1..i_n] {
        stem.push_str(&t.text);
    }
    Some(SVAGATADI.items().contains(&stem.as_str()))
}

/// Tries rules that cause vrddhi when a taddhita-pratyaya follows.
fn try_taddhita_vrddhi(p: &mut Prakriya, i_anga: usize, i_n: usize) -> Option<()> {
    const DVARA_ADI: &[&str] = &[
        "dvAra", "svara", "svADyAya", "vyalkaSa", "svasti", "svar", "sPyakfta", "Svas", "Svan",
        "sva",
    ];

    let anga = p.get(i_anga)?;
    // A taddhita that belongs to a finished base has already caused its own vrddhi. Without this
    // check, vrddhi would apply again to the first vowel of the whole prakriya, which for a
    // samasa is in an earlier member.
    let n = p.get_if(i_n, |t| t.is_taddhita() && !t.is_settled())?;

    let rule = if n.has_tag_in(&[T::Yit, T::Rit]) {
        "7.2.117"
    } else if n.has_tag(T::kit) {
        "7.2.118"
    } else {
        return None;
    };

    if anga.is_any_phit(&["kekaya", "mitrayu", "pralaya"]) {
        p.run_at("7.3.2", i_anga, |t| t.find_and_replace_text("y", "iy"));
    }

    // 7.3.20 needs the text of the base before the vrddhi of its first vowel.
    let base_len: usize = p.terms()[..=i_anga].iter().map(|t| t.text.len()).sum();
    let anushatikadi_split = anushatikadi_split(p, i_anga);
    let hrd_bhaga_split = hrd_bhaga_sindhu_split(p, i_anga);

    // 7.3.21 and 6.3.28 act only after the vrddhi of the first member below.
    let is_devata_dvandva = p
        .find_first_where(|t| t.has_tag(T::FlagDevataUttara))
        .is_some();

    // 7.3.1 - 7.3.5 replace the vrddhi of the stem's first vowel, so they apply only if their word
    // has that vowel: `sva` in `pratisva` does not.
    let is_adi = p.find_first_where(|t| t.has_ac()) == Some(i_anga);

    let i_padanta_yv = find_padanta_yv(p);
    let is_svagatadi = is_svagatadi(p, i_padanta_yv, i_n)?;

    let anga = p.get(i_anga)?;
    // 7.3.6 applies to a stem of reciprocal action, which we recognize by its Rac.
    let is_karmavyatihara = p.terms()[..i_n].iter().any(|t| t.is(K::Rac));
    let no_aic = if is_karmavyatihara {
        Some("7.3.6")
    } else if is_svagatadi {
        Some("7.3.7")
    } else {
        None
    };

    if let Some(code) = no_aic {
        // vyAvakroSI, svAgatika: no aic, so the vowel after the `y` or `v` takes the usual vrddhi.
        p.step(code);
        let i_ac = match i_padanta_yv {
            Some(i) => p.next_not_empty(i)?,
            None => p.find_first_where(|t| t.has_ac())?,
        };
        let adi = p.get(i_ac)?;
        let adi_ac = adi.text.find(al::is_ac)?;
        let vrddhi = al::to_vrddhi(adi.get(adi_ac)?)?;
        p.run_at(rule, i_ac, |t| t.set_at(adi_ac, vrddhi));
    } else if let Some(i) = i_padanta_yv {
        // vEyAkaraRa, sOvaSva
        p.run_at("7.3.3", i, |t| {
            let aic = if t.text.ends_with(['i', 'I']) {
                "Ey"
            } else {
                "Ov"
            };
            t.text.pop();
            t.text.push_str(aic);
        });
    } else if is_adi && anga.is_any_phit(&["devikA", "SiMSapA", "dityavAh", "dIrGasatra", "Sreyas"])
    {
        // dAvikA, ...
        let adi_ac = anga.text.find(al::is_ac)?;
        p.run_at("7.3.1", i_anga, |t| t.set_at(adi_ac, "A"));
    } else if is_adi && anga.starts_with("vy") {
        // HACK: should properly be only with vi-upasarga.
        // TODO: also apply for sv-, .etc.
        p.run_at("7.3.3", i_anga, |t| t.text.replace_range(..2, "vEy"));
    } else if is_adi && anga.is_any_phit(DVARA_ADI) {
        // dvAra -> dOvArika, ...
        p.run_at("7.3.4", i_anga, |t| {
            let i_yan = t.text.rfind(['y', 'v']).expect("ok");
            if t.get(i_yan) == Some('y') {
                t.text.insert(i_yan, 'E');
            } else {
                t.text.insert(i_yan, 'O');
            }
        });
    } else if is_adi && anga.has_text("nyagroDa") {
        p.run_at("7.3.5", i_anga, |t| t.text.replace_range(..2, "nEy"));
    } else {
        let i_ac = p.find_first_where(|t| t.has_ac())?;
        let adi = p.get(i_ac)?;
        let adi_ac = adi.text.find(al::is_ac)?;
        let ac = adi.get(adi_ac)?;
        let vrddhi = al::to_vrddhi(ac)?;
        p.run_at(rule, i_ac, |t| {
            t.set_at(adi_ac, vrddhi);
        });
    }

    if is_devata_dvandva {
        try_devata_dvandva_vrddhi(p);
    }

    try_hrd_bhaga_sindhu_vrddhi(p, i_anga, base_len, hrd_bhaga_split);
    try_anushatikadi_vrddhi(p, i_anga, base_len, anushatikadi_split);

    Some(())
}

/// Returns the length of the first member of the base if the base is a listed word of the
/// *anuśatikādi-gaṇa* (`anu` for `anuSatika`).
fn anushatikadi_split(p: &Prakriya, i_anga: usize) -> Option<usize> {
    let text: String = p.terms()[..=i_anga]
        .iter()
        // `inaN` changes the end of a listed word (parastrin), so use its original form.
        .map(|t| match &t.u {
            Some(u) if t.has_tag(T::FlagInan) => u.as_str(),
            _ => t.text.as_str(),
        })
        .collect();
    ANUSHATIKADI_SPLITS
        .iter()
        .find(|(purva, uttara)| {
            text.len() == purva.len() + uttara.len()
                && text.starts_with(purva)
                && text.ends_with(uttara)
        })
        .map(|(purva, _)| purva.len())
}

/// Returns the length of the first member of the base if the base is a compound that ends in
/// `hfd`, `Baga` or `sinDu` (7.3.19). A stem might already have a substitute (`suBagin`), so this
/// checks the original form of its last term.
fn hrd_bhaga_sindhu_split(p: &Prakriya, i_anga: usize) -> Option<usize> {
    let terms = &p.terms()[..=i_anga];
    let i_last = terms.iter().rposition(|t| !t.text.is_empty())?;
    let last = &terms[i_last];
    let original = last.u.as_deref().unwrap_or(&last.text);
    let member = ["hfd", "Baga", "BagA", "sinDu"]
        .iter()
        .find(|m| original.ends_with(*m))?;

    let before: String = terms[..i_last].iter().map(|t| t.text.as_str()).collect();
    let split = before.len() + (original.len() - member.len());
    let text = before + &last.text;
    // The first member must be a real word, so it must have a vowel.
    text.get(..split)?.contains(al::is_ac).then_some(split)
}

/// Causes vrddhi in the first vowel of the second member of a compound that ends in `hfd`, `Baga`
/// or `sinDu` (7.3.19). The caller has already caused the vrddhi of the first member. `split` and
/// `base_len` are as in `try_anushatikadi_vrddhi`.
fn try_hrd_bhaga_sindhu_vrddhi(
    p: &mut Prakriya,
    i_anga: usize,
    base_len: usize,
    split: Option<usize>,
) -> Option<()> {
    // The vrddhi of the first member can make it longer (`f` becomes `Ar`).
    let new_len: usize = p.terms()[..=i_anga].iter().map(|t| t.text.len()).sum();
    let mut start = split? + new_len - base_len;
    let mut found = None;
    for (i, t) in p.terms()[..=i_anga].iter().enumerate() {
        if start < t.text.len() {
            found = Some((i, start));
            break;
        }
        start -= t.text.len();
    }
    let (i_term, i_vowel) = found?;

    let term = p.get(i_term)?;
    let adi_ac = i_vowel + term.text[i_vowel..].find(al::is_ac)?;
    let vrddhi = al::to_vrddhi(term.get(adi_ac)?)?;
    let is_single_term = i_vowel > 0;
    p.run_at("7.3.19", i_term, |t| {
        t.set_at(adi_ac, vrddhi);
        if is_single_term {
            t.add_tag(T::FlagDvipadaVrddhi);
        }
    });
    Some(())
}

/// Causes vrddhi in the first vowel of the second member of an *anuśatikādi* word (7.3.20).
///
/// The word is either a samasa that the caller marked (`FlagAnushatikadiUttara`) or one of the
/// words in `ANUSHATIKADI_SPLITS`. `split` is the length of the first member of the latter before
/// its own vrddhi, and `base_len` is the length of the base at that time.
fn try_anushatikadi_vrddhi(
    p: &mut Prakriya,
    i_anga: usize,
    base_len: usize,
    split: Option<usize>,
) -> Option<()> {
    // The index of the term and of the vowel that gets vrddhi.
    let (i_term, i_vowel) =
        if let Some(i) = p.find_first_where(|t| t.has_tag(T::FlagAnushatikadiUttara)) {
            (i, 0)
        } else {
            // The vrddhi of the first member can make it longer (`f` becomes `Ar`).
            let new_len: usize = p.terms()[..=i_anga].iter().map(|t| t.text.len()).sum();
            let mut start = split? + new_len - base_len;
            let mut found = None;
            for (i, t) in p.terms()[..=i_anga].iter().enumerate() {
                if start < t.text.len() {
                    found = Some((i, start));
                    break;
                }
                start -= t.text.len();
            }
            found?
        };

    let term = p.get(i_term)?;
    let adi_ac = i_vowel + term.text[i_vowel..].find(al::is_ac)?;
    let vrddhi = al::to_vrddhi(term.get(adi_ac)?)?;
    if al::is_vrddhi(term.get(adi_ac)?) {
        // The vowel already has vrddhi.
        p.step("7.3.20");
        return Some(());
    }
    p.run_at("7.3.20", i_term, |t| t.set_at(adi_ac, vrddhi));
    Some(())
}

/// Causes vrddhi in the second member of a devata-dvandva, and then restores `i` in `agni`.
///
/// - 7.3.21 (devatAdvandve ca): AgnimAruta, AgnIsOma
/// - 7.3.22 (nendrasya parasya): no vrddhi in `indra` as the second member (sOmendra)
/// - 6.3.28 (kftavfdDAv uttarapade): `agni` ends in `i` again if vrddhi happened (AgnivAruRa)
/// - The vartika `vizROr na` blocks 6.3.28 before `vizRu` (AgnAvEzRava).
fn try_devata_dvandva_vrddhi(p: &mut Prakriya) -> Option<()> {
    let i_purva = p.find_first_where(|t| t.has_tag(T::FlagDevataPurva))?;
    let i_uttara = p.find_first_where(|t| t.has_tag(T::FlagDevataUttara))?;

    if p.has(i_uttara, |t| t.has_text("indra")) {
        p.step("7.3.22");
        return None;
    }

    let is_vishnu = p.has(i_uttara, |t| t.has_text("vizRu"));
    let uttara = p.get(i_uttara)?;
    let adi_ac = uttara.text.find(al::is_ac)?;
    let vrddhi = al::to_vrddhi(uttara.get(adi_ac)?)?;
    p.run_at("7.3.21", i_uttara, |t| t.set_at(adi_ac, vrddhi));

    let purva = p.get(i_purva)?;
    if purva.has_text_in(&["agnAn", "AgnAn", "agnI", "AgnI"]) {
        if is_vishnu {
            p.step(Varttika("6.3.28.1"));
        } else {
            p.run_at("6.3.28", i_purva, |t| t.set_text("Agni"));
        }
    }
    Some(())
}

/// Runs rules for vrddhi conditioned on following Nit-Yit.
///
/// (7.2.115 - 7.3.35)
/// Taddhita rules: 7.2.117 - 7.3.31
fn try_nnit_vrddhi(p: &mut Prakriya, i_anga: usize, i_n: usize) -> Option<()> {
    let n = p.get(i_n)?;
    if !n.has_tag_in(&[T::Yit, T::Rit]) {
        return None;
    }

    let anga_has_kit_agama = p.has(i_anga + 1, |t| {
        t.is_agama() && t.is_knit() && !t.is_it_agama()
    });
    if anga_has_kit_agama {
        // `kza + pu~k` (kzE + Ric) is one anga whose upadha is the `a` of `kza`, so 7.2.116 applies
        // to it even though 7.2.115 does not (the final sound of the anga is `p`). After this,
        // 6.4.92 shortens the dhatu again: kzApin.
        let anga = p.get(i_anga)?;
        if p.has(i_anga + 1, |t| t.is(A::puk)) && anga.has_antya('a') {
            p.run_at("7.2.116", i_anga, op::antya("A"));
        }
        return None;
    }

    // Allow RiN even though it is Nit. Without this check, RiN will be excluded by
    // `can_use_guna_or_vrddhi`.
    if !n.has_u("RiN") {
        let mut gp = GunaVrddhiPrakriya::new(p, i_anga, i_n, i_n);
        gp.check_blocking_rules();
        if gp.locked {
            p.debug("locked, returning");
            return None;
        }
    }

    let anga = p.get(i_anga)?;
    let n = p.get(i_n)?;
    let is_cin = n.is(V::ciR) || n.has_tag(T::Cinvat);
    let is_cin_krt = is_cin || n.has_tag(T::Krt);
    let has_udatta = !anga.has_tag(T::Anudatta);

    let is_aacam_adi = {
        let is_aacam = anga.has_u("camu~")
            && anga.has_gana(Gana::Bhvadi)
            && p.find_prev_where(i_anga, |t| t.is(U::AN)).is_some();
        is_aacam || anga.has_u_in(&["kamu~\\", "wuvama~"])
    };

    if is_cin_krt && has_udatta && anga.has_antya('m') && !is_aacam_adi {
        p.step("7.3.34");
    } else if is_cin_krt && anga.has_text_in(&["jan", "vaD"]) && !n.is(Unadi::YuR) {
        // ajani, avaDi, ...
        p.step("7.3.35");
    } else if is_cin_krt && anga.has_antya('A') {
        op::add_agama("7.3.33", p, i_anga, A::yuk);
    } else if anga.is_u(Au::hana) && !is_cin && !n.has_u("Ral") {
        p.run("7.3.32", |p| {
            p.set(i_anga, op::upadha("A"));
            p.set(i_anga, op::antya("t"));
        });
    } else if anga.has_antya(AC) {
        // The use of "acaH" in 7.2.115 indicates that we should ignore "iko guNavRddhI" which
        // ordinarily restricts vrddhi to ik vowels only. By ignoring this restriction, we can
        // correctly generate `vye -> vivyAya` etc.
        let antya = anga.antya()?;
        if !al::is_vrddhi(antya) {
            p.run_at("7.2.115", i_anga, |t| t.try_antya_vrddhi());
        }
    } else if anga.has_upadha('a') && !anga.has_tag(T::FlagSamjnaPurvaka) {
        if anga.has_u_in(&["kamu~\\", "wuvama~"]) {
            // akAmi, avAmi
            p.step(Varttika("7.3.34.1"))
        }

        // pAcayati
        p.run_at("7.2.116", i_anga, op::upadha("A"));
    }

    Some(())
}

/// Tries rules that replace an anga's vowel with a vrddhi substitute.
///
/// Example: kf + i + ta -> kArita
fn try_vrddhi_adesha(p: &mut Prakriya, i_anga: usize, i_n: usize) -> Option<()> {
    let anga = p.get_if(i_anga, |t| !t.has_tag(T::FlagGunaApavada))?;
    let n = p.view(i_anga + 1, i_n)?;
    let i_p = n.end();

    if anga.has_text("mfj") && !n.last().is_knit() {
        let mut gp = GunaVrddhiPrakriya::new(p, i_anga, i_n, i_p);
        gp.check_blocking_rules();
        gp.try_run("7.2.114", |t| t.try_upadha_vrddhi());
    } else if anga.has_text("mfj") && n.last().is_knit() && n.has_adi(AC) && !n.last().is_krt() {
        // mfjanti, mArjanti, ...
        p.optional_run_at(Rule::Kaumudi("2473"), i_anga, |t| t.try_upadha_vrddhi());
    } else if n.first().is_taddhita() {
        try_taddhita_vrddhi(p, i_anga, i_n);
    } else {
        try_nnit_vrddhi(p, i_anga, i_n);
    }

    Some(())
}

/// Runs rules that replace an anga's vowel with its corresponding guna.
/// Example: buD + a + ti -> boDati
fn try_guna_adesha(p: &mut Prakriya, i_anga: usize, i_n: usize) -> Option<()> {
    let anga = p.get(i_anga)?;
    if anga.has_tag(T::FlagGunaApavada)
        || !anga.has_tag_in(&[T::Dhatu, T::Sarvadhatuka, T::Ardhadhatuka])
    {
        return None;
    }

    let n = p.get_if(i_n, |t| !t.is_empty())?;
    let is_sarva_ardha = n.has_tag_in(&[T::Sarvadhatuka, T::Ardhadhatuka]);
    if !is_sarva_ardha {
        return None;
    }

    let has_only_wit_agamas = p.terms()[i_anga + 1..i_n]
        .iter()
        .all(|t| t.is_empty() || t.has_tag(T::wit));
    let is_puganta = p.has(i_anga + 1, |t| t.is(A::puk));
    if !has_only_wit_agamas && !is_puganta {
        return None;
    }

    let i_n_start = p.find_next_where(i_anga, |t| !t.is_empty())?;
    let mut gp = GunaVrddhiPrakriya::new(p, i_anga, i_n_start, i_n);

    let anga = gp.anga();
    let n_view = gp.next_view();
    let n_adi = n_view.first().adi()?;
    let n = gp.p.get(i_n)?;
    let piti_sarvadhatuke = n.has_all_tags(&[T::pit, T::Sarvadhatuka]);

    if anga.is_any_u(&[Au::Divi, Au::kfvi]) {
        // Per commentary on 3.1.81, these roots don't take guna.
    } else if anga.has_text("mid") && n.has_tag(T::Sit) {
        // medyati
        gp.try_run("7.3.82", |t| t.try_upadha_guna());
    } else if anga.has_antya(IK) && n_view.first().has_u("jus") {
        // ajuhavuH
        gp.try_run("7.3.83", |t| t.try_antya_guna());
    } else if anga.has_text("tfnah")
        && HAL.contains(n_adi)
        && piti_sarvadhatuke
        && !n.has_tag(T::Nit)
    {
        // tfneQi; otherwise, tfRahAni, tfRQaH.
        // HACK: check for absence of `Nit` on first term to prevent tfnhyAt -> tfRihyAt
        p.run_at("7.3.92", i_anga, op::mit("i"));
    } else {
        let is_yan_luk = || gp.p.has(i_anga + 1, |t| t.is(S::yaN) && t.is_lupta());
        // Exceptions
        if anga.has_text_in(&["BU", "sU"])
            && n.is_tin()
            && piti_sarvadhatuke
            // See KV on 7.3.88 for why we exclude yaN-luk forms (boBoti, etc.)
            && !is_yan_luk()
        {
            // aBUt, ...
            gp.try_block("7.3.88");
        } else if anga.has_antya('u') && HAL.contains(n_adi) && piti_sarvadhatuke {
            gp.check_blocking_rules();
            let n = gp.p.get(i_n)?;

            let anga = gp.anga();
            if anga.has_u("UrRuY") {
                if n.is_aprkta() {
                    // prOrRot
                    gp.try_run("7.3.91", |t| t.try_antya_guna());
                } else {
                    // UrROti, UrRoti
                    // If vrddhi is declined, UrRu will take guna by 7.3.84 below.
                    let sub = al::to_vrddhi(anga.antya()?)?;
                    gp.run_optional("7.3.90", op::antya(sub));
                }
            } else if gp.p.get(i_anga + 1)?.has_tag(T::Luk) && !anga.is_abhyasta() {
                // Why check for abhyasta?
                //
                // > na abhyastasya ityetadiha anuvartate, yoyoti, roroti ityevamādyartham.
                //
                // -- KV on 7.3.89.
                gp.try_run("7.3.89", |t| t.try_antya_vrddhi());
            };
        }

        // Main guna rules.
        let anga = gp.anga();
        let is_laghu_upadha = anga.has_upadha(HRASVA);

        // HACK to ignore antya A and avoid applying guna to it.
        if is_puganta || is_laghu_upadha {
            if anga.is_abhyasta() && piti_sarvadhatuke && AC.contains(n_adi) {
                // e.g. nenijAma
                gp.try_block("7.3.87");
            } else {
                let code = "7.3.86";
                if is_puganta {
                    let sub = al::to_guna(anga.antya()?)?;
                    // Ignore 'a/A' by "iko gunavRddhI"
                    if !(sub == "a" || sub == "A") {
                        gp.check_blocking_rules();
                        gp.try_run(code, |t| t.try_antya_guna());
                    }
                } else {
                    let sub = al::to_guna(anga.upadha()?)?;
                    if !(sub == "a" || sub == "A") {
                        gp.check_blocking_rules();
                        gp.try_run(code, |t| t.try_upadha_guna());
                    }
                }
            }
        } else if anga.has_antya(IK) {
            gp.check_blocking_rules();
            gp.try_run("7.3.84", |t| t.try_antya_guna());
        }
    }

    Some(())
}

/// Runs rules that condition on a following liT-pratyaya.
///
/// Per commentaries, these rules apply for cases where guna does not otherwise obtain.
///
/// Constraints:
/// - must run after guna/vrddhi have been tried.
///
/// (7.4.10 - 7.4.12)
fn try_r_guna_before_lit(p: &mut Prakriya, i: usize) -> Option<()> {
    if !p.has(i, |t| t.is_dhatu()) {
        return None;
    }

    if !p.terms().last()?.has_lakara(Lit) {
        return None;
    }

    if p.get(i + 1)?.has_tag(T::Krt) {
        // Skip if this is kvasu~ or kAnac. Since these are the only krt-pratyayas that replace
        // li~w, just check if the pratyaya is `Krt`.
        //
        // > ṛkārāntānāṃ guṇapratiṣedhārthaṃ tarhi kittvaṃ vaktavyam। ayaṃ hi liṭi ṛkārāntānāṃ
        // > pratiṣedhaviṣaye guṇa ārabhyate। sa yathaiveha pratiṣedhaṃ bādhitvā guṇo bhavati -
        // > teratuḥ teruriti। evamihāpi syāt - titīrvān, titirāṇa iti। punaḥ kitkaraṇāt
        // > pratiṣidhyate। tasmātkittvaṃ kartavyam।
        //
        // -- Mahabhashya on 3.2.107.
        return None;
    }

    let do_ar_guna = |t: &mut Term| {
        t.add_tag(T::FlagGuna);
        t.set_antya("ar");
    };

    let anga = p.get(i)?;
    let is_skr = || anga.has_u("qukf\\Y") && i > 0 && p.has(i - 1, |t| t.is(A::suw));
    if anga.has_antya('f') && (anga.is_samyogadi() || is_skr()) {
        p.run_at("7.4.10", i, do_ar_guna);
    } else if anga.has_antya('F') || (anga.has_u_in(&["fCa~", "f\\"]) && anga.has_adi('f')) {
        if anga.has_u("fCa~") {
            p.run_at("7.4.11", i, op::adi("ar"));
        } else {
            let mut skipped = false;
            if anga.has_text_in(&["SF", "dF", "pF"]) && !anga.has_gana(Gana::Curadi) {
                skipped = p.optional_run_at("7.4.12", i, |t| {
                    t.set_antya("f");
                    t.add_tag(T::FlagGunaApavada);
                });
            }

            if !skipped {
                p.run_at("7.4.11", i, do_ar_guna);
            }
        }
    }

    Some(())
}

/// Runs the vrddhi rules for the dhatu at `i_anga` after the Ric after it was removed (6.4.51),
/// so that the pratyaya that follows the Ric (`in` of `yam + Ric + Rini`) acts on the dhatu.
pub(crate) fn run_vrddhi_after_ni_lopa(p: &mut Prakriya, i_anga: usize, i_ni: usize) -> Option<()> {
    let i_n = p.find_next_where(i_ni, |t| !t.is_empty())?;
    // The dhatu and its Agama belong to a sealed stem, but this pratyaya is a new nimitta for
    // the dhatu, so the rules may change it.
    p.allowing_settled_changes(|p| {
        try_vrddhi_adesha(p, i_anga, i_n);
    });
    Some(())
}

fn run_for_index(p: &mut Prakriya, i_anga: usize, i_n: usize) -> Option<()> {
    let anga = p.get(i_anga)?;
    let n = p.get(i_n)?;

    if anga.is_dhatu()
        && anga.has_gana(Gana::Tanadi)
        && anga.has_u_in(&["kziRu~^", "fRu~^", "tfRu~^", "GfRu~^"])
        && n.is(V::u)
    {
        // kziRoti, kzeRoti, ...
        p.optional_add_tag_at(Rule::Kaumudi("2547.1"), i_anga, T::FlagGunaApavada);
    }

    let anga = p.get(i_anga)?;
    let n = p.get(i_n)?;
    if anga.is_u(Au::jAgf)
        && !(n.is(V::ciR) || n.is(Unadi::kvin) || n.has_u("Ral"))
        && !p.pratyaya(i_n)?.has_tag(T::Nit)
    {
        // jAgf-guna takes priority over vrddhi. Skip if already applied (e.g. for jAgf + Ric).
        if anga.has_antya('f') {
            p.run_at("7.3.85", i_anga, |t| {
                t.set_antya("ar");
                t.add_tag(T::FlagGuna);
            });
        }
    } else {
        // Vrddhi takes priority over guna. For example, Ric is Ardhadhatuka (guna)
        // and Rit (vrddhi), but it will cause vrddhi if possible.
        try_vrddhi_adesha(p, i_anga, i_n);
        try_guna_adesha(p, i_anga, i_n);
        // TODO: 7.4.23-4
    }

    try_r_guna_before_lit(p, i_anga);

    Some(())
}

pub fn run(p: &mut Prakriya) -> Option<()> {
    let mut i = p.find_first_where(|t| t.is_anga())?;

    loop {
        let j = p.find_next_where(i, |t| !t.is_agama() && (!t.is_empty() || !t.is_lupta()))?;
        let t = p.get(i)?;

        if t.is_anga() && !t.has_tag_in(&[T::FlagAntyaAcSandhi, T::FlagPratipadikaTiLopa]) {
            // A pratyaya that was deleted (kvip, vic, ...) still stands between the anga and the
            // sup, so look through it to a Rit or Yit sup: ko + vic + s -> kOH (7.1.90.1).
            let is_lopa = p.has(j, |t| t.is_empty() && t.is_pratyaya());
            let is_rit_sup = p.has(j + 1, |t| {
                t.has_tag(T::Sup) && t.has_tag_in(&[T::Rit, T::Yit])
            });
            let i_n = if is_lopa && is_rit_sup { j + 1 } else { j };
            run_for_index(p, i, i_n);
        }

        i = j;
    }
}

//! Adhyaya 6.3 of the Ashtadhyayi concerns itself with changes caused by a following word
//! (*uttarpada*). For now, we keep those rule here.

use crate::args::Aadesha::{kI, A, IS};
use crate::args::BaseKrt as K;
use crate::args::SamasaArtha;
use crate::args::Sup;
use crate::args::Taddhita as D;
use crate::args::TaddhitaArtha;
use crate::args::Upasarga as U;
use crate::args::{Aadesha, Artha};
use crate::core::operators as op;
use crate::core::Prakriya;
use crate::core::Rule;
use crate::core::Rule::Varttika;
use crate::core::Term;
use crate::core::{PrakriyaTag as PT, Tag as T};
use crate::ganapatha::PRIYADI;
use crate::sounds as al;
use crate::sounds::{s, Set, AC, IK};

const AA: Set = s(&["a"]);

/// Words that end in `f` and name a teacher of a vidya or a relation of birth (6.3.23, 6.3.24).
///
/// TODO: the Kashika gives no closed list, so this one is from its examples and the usual kinship
/// terms.
const RKARANTA_VIDYA_YONI: &[&str] = &[
    "hotf", "potf", "pitf", "mAtf", "svasf", "duhitf", "bhrAtf", "naptf", "nanAndf", "jAmAtf",
];

/// Words that end in `f` and name a teacher of a vidya or a relation of birth, for the dvandva
/// of 6.3.25.
///
/// TODO: the Kashika gives no closed list, so this one is from its examples and the usual kinship
/// terms.
const DVANDVA_RKARANTA: &[&str] = &[
    "hotf",
    "potf",
    "nezwf",
    "udgAtf",
    "praSAstf",
    "pratihartf",
    "pitf",
    "mAtf",
    "svasf",
    "duhitf",
    "bhrAtf",
    "naptf",
    "nanAndf",
    "yAtf",
    "jAmAtf",
];

/// Pairs of deities (first member, second member) that are well known as a pair, for the dvandva
/// of 6.3.26 - 6.3.31 (`prasiddhasAhacarya`).
///
/// TODO: the Kashika gives only examples, so this table is a floor and not a full list.
const DEVATA_PAIRS: &[(&str, &str)] = &[
    // 6.3.26
    ("agni", "marut"),
    ("agni", "vizRu"),
    ("agni", "indra"),
    ("indra", "varuRa"),
    ("indra", "soma"),
    ("indra", "bfhaspati"),
    ("indra", "pUzan"),
    ("soma", "pUzan"),
    ("indra", "agni"),
    ("mitra", "varuRa"),
    // 6.3.27
    ("agni", "soma"),
    ("agni", "varuRa"),
    // 6.3.29 - 6.3.30
    ("div", "kzAmA"),
    ("div", "BUmi"),
    ("div", "pfTivI"),
    // 6.3.31
    ("uzas", "sUrya"),
    ("uzas", "naktA"),
];

/// Uttarapadas that name a pupil or a relation of birth, as 6.3.23 needs.
const VIDYA_YONI_UTTARA: &[&str] = &[
    "putra",
    "antevAsin",
    "SiSya",
    "pitf",
    "mAtf",
    "duhitf",
    "bhrAtf",
    "naptf",
];

/// Svanga words that 6.3.12 applies to (`mUrDan` and `mastaka` are excluded).
///
/// TODO: the Kashika gives no closed list.
const SVANGA_6_3_12: &[&str] = &[
    "kaRWa", "uras", "udara", "hasta", "pAda", "muKa", "pArSva", "pfzWa", "karRa", "akzi",
];

/// Feminine words that are *not* bhAzitapuMska: they have no masculine with the same meaning (or,
/// for `KaTvA` and `droRI`, the Kashika says there is none). 6.3.34 treats every other feminine
/// first member as bhAzitapuMska unless the caller says so with the flag `BAzitapuMska`.
///
/// Each word is compared without its last vowel, so `gOrI` also stands for `gOra` + `NIz`.
///
/// TODO: the Kashika gives no closed list, so this one is from its examples and the usual
/// feminine-only words. It is a floor and not a full list.
const NOT_BHASHITAPUMSKA: &[&str] = &[
    // Kashika examples
    "KaTvA", "droRI", "gOrI", // Words for women and female relations
    "strI", "vaDU", "mAtA", "duhitA", "svasA", "nanAndA", "yAtA", "jananI", "kanyA", "jAyA",
    "patnI", "BAryA", "sKI", // Other feminine-only words
    "vidyA", "ramA", "latA", "nadI", "pfTvI", "Denu", "SAlA", "senA", "CAyA", "BASA", "kfpA",
];

/// Removes the last vowel and a visarga, so that two forms of a word compare equal.
fn stem_without_last_vowel(x: &str) -> String {
    x.trim_end_matches('H')
        .trim_end_matches(['a', 'A', 'i', 'I', 'u', 'U'])
        .to_string()
}

/// Applies 6.3.34 (`striyAH puMvad BAzitapuMskAd anUN samAnADikaraRe striyAm apUraRIpriyAdizu`).
///
/// A feminine bhAzitapuMska first member acts like its masculine before a feminine second member
/// with the same referent: `darSanIyA` + `BAryA` becomes `darSanIya`+`BAryA`.
///
/// The engine cannot know the meaning of a word, so it takes a first member to be bhAzitapuMska
/// unless the word is in `NOT_BHASHITAPUMSKA`. The flag `BAzitapuMska` overrides that list.
///
/// TODO: `Satf` and `Sanac` stems (`pacantI` to `pacat`), other stems that come from a krt or a
/// taddhita, and a plain nyap stem that ends in `I`.
fn try_pumvat_before_stri(p: &mut Prakriya) -> Option<()> {
    // The second member must have the same referent as the first.
    if !(p.has_tag(PT::Bahuvrihi) || p.is_karmadharaya()) {
        return None;
    }

    let i_sup = p.terms().iter().position(|t| t.is_sup())?;
    // The linga and the flag are on the last term of the member, which may be an empty dummy term.
    let tags = p.get(i_sup.checked_sub(1)?)?;
    if !tags.has_tag(T::PadaStri) {
        return None;
    }
    let explicit = tags.has_tag(T::BhashitaPumska);
    let i_purva = p.terms()[..i_sup].iter().rposition(|t| !t.is_empty())?;
    let purva = p.get(i_purva)?;
    // The first member must not end in UN (anUN).
    if matches!(purva.morph, crate::core::Morph::Stri(crate::args::Stri::UN)) {
        return None;
    }
    if !explicit {
        let purva_text: String = p.terms()[..i_sup].iter().map(|t| t.text.as_str()).collect();
        let purva_stem = stem_without_last_vowel(&purva_text);
        if NOT_BHASHITAPUMSKA
            .iter()
            .any(|x| stem_without_last_vowel(x) == purva_stem)
        {
            return None;
        }
    }

    // The second member must be feminine.
    let uttara_terms: Vec<&Term> = p.terms()[i_sup + 1..]
        .iter()
        .filter(|t| !t.is_sup())
        .collect();
    // (A samasanta pratyaya such as `kap` may already come after the member.)
    if !uttara_terms.iter().any(|t| t.has_tag(T::PadaStri)) {
        return None;
    }
    // ... and not a pUraRI or a member of the priyAdi gaNa.
    if p.terms()[i_sup + 1..]
        .iter()
        .any(|t| t.is_taddhita() && (t.is(D::qaw) || t.is(D::tIya)))
    {
        return None;
    }
    let uttara_text: String = uttara_terms
        .iter()
        .filter(|t| !t.is_pratyaya())
        .map(|t| t.text.as_str())
        .collect();
    // The second member may already be shortened (1.2.48), so ignore its last vowel.
    let uttara_stem = stem_without_last_vowel(&uttara_text);
    if PRIYADI
        .items()
        .iter()
        .any(|x| stem_without_last_vowel(x) == uttara_stem)
    {
        return None;
    }

    if purva.is_nyap_pratyaya() {
        // kalyARI -> kalyARa, bAlA -> bAla
        let i_base = p.terms()[..i_purva].iter().rposition(|t| !t.is_empty())?;
        // Only a basic pratipadika is handled here: a stem from a krt or a taddhita needs more
        // than its last vowel restored.
        if p.has(i_base, |t| {
            t.is_krt() || t.is_taddhita() || !t.is_pratipadika()
        }) {
            return None;
        }
        // The `a` of `kalyARa` was deleted before the NIp (6.4.148).
        let restore_a = p.has(i_base, |t| {
            t.u.as_deref().is_some_and(|u| u == format!("{}a", t.text))
        });
        p.run("6.3.34", |p| {
            p.set(i_purva, |t| t.set_text(""));
            if restore_a {
                p.set(i_base, |t| t.text.push('a'));
            }
        });
    } else if purva.text.ends_with('A') {
        // A plain nyap stem such as `darSanIyA`.
        p.run_at("6.3.34", i_purva, |t| t.set_antya("a"));
    }
    Some(())
}

/// Returns whether `p` has a purana-pratyaya after `i_uttara` (paYcama, ...).
fn is_purana(p: &Prakriya, i_uttara: usize) -> bool {
    p.terms()
        .iter()
        .skip(i_uttara)
        .any(|t| t.is_taddhita() && (t.is(D::qaw) || t.is(D::tIya)))
}

/// The result of the saptami aluk rules 6.3.13 - 6.3.19.
enum SaptamiAluk {
    /// The aluk is obligatory by the given rule.
    Nitya(Rule),
    /// The aluk is optional by the given rule.
    Vikalpa(Rule),
    /// 6.3.19 blocks the aluk.
    Blocked,
}

/// Decides which of the saptami aluk rules 6.3.13 - 6.3.19 applies to a saptami-tatpurusha whose
/// purvapada is at `i_purva` and whose uttarapada starts at `i_uttara`.
fn saptami_aluk_before_uttarapada(
    p: &Prakriya,
    i_purva: usize,
    i_uttara: usize,
) -> Option<SaptamiAluk> {
    use SaptamiAluk::*;

    let purva = p.get(i_purva)?;
    let uttara = p.get(i_uttara)?;

    // 6.3.9 `halad-antAt` continues through 6.3.17.
    if !(purva.has_antya('a') || !purva.has_antya(AC)) {
        return None;
    }

    let after = || p.terms().iter().skip(i_uttara);
    let has_krt = |krt: K| after().any(|t| t.is(krt));
    let has_banda = after().any(|t| t.is_dhatu() && t.has_u("banDa~"));

    let is_kala = purva.has_text_in(&["pUrvAhRa", "aparAhRa", "sAyAhna", "prAhRa", "kAla"]);
    let is_krdanta = after().any(|t| t.is_krt());

    if has_banda && has_krt(K::GaY) {
        // hasteBanDa, hastabanDa
        return Some(Vikalpa("6.3.13".into()));
    }

    // 6.3.19: no aluk before an `-in` krdanta, `siddha`, or `badhnAti`.
    if has_krt(K::ini)
        || has_krt(K::Rini)
        || uttara.has_text("siddha")
        || (has_banda && has_krt(K::kta))
    {
        return Some(Blocked);
    }

    if is_krdanta && purva.has_text_in(&["stamba", "karRa"]) {
        // stamberama, karReja pa
        // The Kashika calls this `bahulam`, so the list is closed to its examples.
        Some(Nitya("6.3.14".into()))
    } else if is_kala && uttara.has_text("kAla") {
        // pUrvAhRekAle, pUrvAhRakAle
        Some(Vikalpa("6.3.17".into()))
    } else if !is_kala && uttara.has_text_in(&["Saya", "vAsa", "vAsin"]) {
        // KeSaya, grAmevAsa, grAmevAsin
        Some(Vikalpa("6.3.18".into()))
    } else if purva.has_text("ap") && uttara.has_text("yoni") && purva.has_tag(T::Bahuvacana) {
        // apsuyoni
        Some(Nitya(Varttika("6.3.18.1")))
    } else {
        None
    }
}

/// Replaces the final `f` of a member of a dvandva with `An` (`AnaN`) before the next member.
///
/// 6.3.25 (`AnaN fto dvanDe`): hotApotArO, mAtApitarO, pitAputrO. The Kashika adds `putra` as a
/// possible uttarapada by anuvrtti, but a member must still be a word for a teacher or relative
/// (`pitfpitAmahO` has no change).
fn try_anan_in_dvandva(p: &mut Prakriya) -> Option<()> {
    let members: Vec<usize> = (0..p.len())
        .filter(|&i| p.has(i, |t| t.is_pratipadika_or_nyapu() && !t.is_empty()))
        .collect();

    for pair in members.windows(2) {
        let (i_purva, i_uttara) = (pair[0], pair[1]);
        let is_match = p.has(i_purva, |t| t.has_text_in(DVANDVA_RKARANTA))
            && p.has(i_uttara, |t| {
                t.has_text_in(DVANDVA_RKARANTA) || t.has_text("putra")
            });
        if is_match {
            op::aadesha("6.3.25", p, i_purva, Aadesha::AnaN);
        }
    }
    Some(())
}

/// Changes the first member of a dvandva of two deities before the second member.
///
/// - 6.3.26: `AnaN` for the first member (indrAvaruRO, indrAsomO).
/// - 6.3.27: `agni` becomes `agnI` before `soma` and `varuRa` (agnIzomO).
/// - 6.3.29: `div` becomes `dyAvA` (dyAvAkzAmA, dyAvABUmI).
/// - 6.3.30: `div` becomes `divas` or `dyAvA` before `pfTivI` (divaspfTivyO, dyAvApfTivyO).
/// - 6.3.31: `uzas` becomes `uzAsA` (uzAsAsUrya, uzAsAnaktA).
///
/// The Kashika says these apply only to a pair that is well known as a pair, so we check a table.
/// The vartika `ubhayatra vAyoH pratiSedhaH` (agnivAyU, vAyvagnI) then needs no code, since `vAyu`
/// is not in it.
fn try_devata_dvandva(p: &mut Prakriya) -> Option<()> {
    let members: Vec<usize> = (0..p.len())
        .filter(|&i| p.has(i, |t| t.is_pratipadika_or_nyapu() && !t.is_empty()))
        .collect();

    for pair in members.windows(2) {
        let (i_purva, i_uttara) = (pair[0], pair[1]);
        let is_pair = |first: &str, second: &str| {
            p.has(i_purva, |t| t.has_text(first)) && p.has(i_uttara, |t| t.has_text(second))
        };
        let matches = DEVATA_PAIRS.iter().any(|(a, b)| is_pair(a, b));
        if !matches {
            continue;
        }

        p.set(i_purva, |t| t.add_tag(T::FlagDevataPurva));
        p.set(i_uttara, |t| t.add_tag(T::FlagDevataUttara));

        if p.has(i_purva, |t| t.has_text("div")) {
            if p.has(i_uttara, |t| t.has_text("pfTivI")) {
                // The `ca` of 6.3.30 adds `dyAvA`.
                if !p.optional_run_at("6.3.30", i_purva, |t| {
                    t.set_text("divas");
                    t.add_tag(T::FlagNoRutva);
                }) {
                    p.run_at("6.3.30", i_purva, |t| t.set_text("dyAvA"));
                }
            } else {
                p.run_at("6.3.29", i_purva, |t| t.set_text("dyAvA"));
            }
        } else if p.has(i_purva, |t| t.has_text("uzas")) {
            p.run_at("6.3.31", i_purva, |t| t.set_text("uzAsA"));
        } else if p.has(i_purva, |t| t.has_text("agni"))
            && p.has(i_uttara, |t| t.has_text_in(&["soma", "varuRa"]))
        {
            p.run_at("6.3.27", i_purva, |t| t.set_antya("I"));
        } else {
            p.run_at("6.3.26", i_purva, |t| t.set_antya("An"));
        }
    }
    Some(())
}

/// Returns the index of the last term of the first member if the whole member is `mahat`.
///
/// The member may have several terms: a `mahat` that is derived from `maha~` and the unadi `ati~`
/// is `mah` and `at`.
fn mahat_end(p: &Prakriya) -> Option<usize> {
    // A single term: `mahat` as a basic pratipadika.
    if p.has(0, |t| t.has_text("mahat")) {
        return Some(0);
    }
    // Several terms: the first member ends at its sup, even if that sup was elided.
    let i_sup = p.terms().iter().position(|t| t.is_sup())?;
    let text: String = p.terms()[..i_sup].iter().map(|t| t.text.as_str()).collect();
    if text == "mahat" {
        p.terms()[..i_sup].iter().rposition(|t| !t.is_empty())
    } else {
        None
    }
}

/// Runs rules that apply when an uttarapada is present.
pub fn run(p: &mut Prakriya) -> Option<()> {
    p.debug("==== uttarapade ====");
    let last = p.terms().last()?;

    if p.terms().len() == 2
        && p.has(0, |t| !t.is_ekac() && t.ends_with("I"))
        && (last.has_tag(T::Gha) || last.is(D::rUpap) || last.is(D::kalpap))
    {
        // TODO; check for bhASitapuMsvat
        p.run_at("6.3.43", 0, |t| {
            // Rule only applies for NI, so just change `I`.
            t.set_antya("i");
        });
    }

    if p.has_tag(PT::Dvandva) {
        try_anan_in_dvandva(p);
        try_devata_dvandva(p);
    }

    try_pumvat_before_stri(p);

    // TODO: calculate this properly.
    let i_purva = 0;
    let i_purva_sup = i_purva + 1;
    let i_uttara = p.find_next_where(i_purva, |t| !t.is_sup() && !t.is_empty())?;
    let saptami_aluk = if p.is_saptami_tatpurusha() {
        saptami_aluk_before_uttarapada(p, i_purva, i_uttara)
    } else {
        None
    };
    let i_mahat = mahat_end(p);
    let purva = p.get(i_purva)?;
    let uttara = p.get(i_uttara)?;

    if p.is_panchami_tatpurusha() {
        // kta-pratyaya is generally available in panchami-tatpurusha only in the sense of "stokAntika" etc., so check for kta.
        if p.find_next_where(i_uttara, |t| t.is(K::kta)).is_some() {
            // stokAnmukta, ...
            p.add_tag_at("6.3.2", i_purva_sup, T::Aluk);
        }
    } else if p.is_trtiya_tatpurusha() {
        if purva.has_text_in(&["ojas", "sahas", "amBas", "tamas"]) {
            // ojasAkfta, ...
            p.add_tag_at("6.3.3", i_purva_sup, T::Aluk);
        } else if purva.has_text("manas") && p.has_artha(Artha::Samasa(SamasaArtha::Samjnayam)) {
            // manasAdatta, ...
            p.add_tag_at("6.3.4", i_purva_sup, T::Aluk);
        } else if purva.has_text("manas") && uttara.has_text("AjYAyin") {
            // manasAjYAyI
            p.add_tag_at("6.3.5", i_purva_sup, T::Aluk);
        } else if purva.has_text("Atman") && is_purana(p, i_uttara) {
            // AtmanApaYcama, ...
            p.add_tag_at("6.3.6", i_purva_sup, T::Aluk);
        }
    } else if p.is_caturthi_tatpurusha() {
        if purva.has_text("Atman") && uttara.has_text("pada") {
            // Atmanepada
            p.add_tag_at("6.3.7", i_purva_sup, T::Aluk);
        } else if purva.has_text("para") && uttara.has_text("pada") {
            // parasmEpada
            p.add_tag_at("6.3.8", i_purva_sup, T::Aluk);
        }
    } else if p.is_saptami_tatpurusha() {
        if purva.has_text("maDya") && uttara.has_text("guru") {
            // maDyeguru
            p.add_tag_at("6.3.11", i_purva_sup, T::Aluk);
        } else if purva.has_text("anta") && uttara.has_text("guru") {
            // anteguru
            p.add_tag_at(Varttika("6.3.11.1"), i_purva_sup, T::Aluk);
        } else if let Some(action) = saptami_aluk {
            // hasteBanDa, stamberama, pUrvAhRekAla, KeSaya, apsuyoni, ...
            match action {
                SaptamiAluk::Nitya(rule) => p.add_tag_at(rule, i_purva_sup, T::Aluk),
                SaptamiAluk::Vikalpa(rule) => {
                    p.optional_add_tag_at(rule, i_purva_sup, T::Aluk);
                }
                SaptamiAluk::Blocked => p.step("6.3.19"),
            }
        } else if purva.has_text_in(&["prAvfz", "Sarad", "kAla", "div"]) && uttara.has_text("ja") {
            // prAvfzija, ...
            p.add_tag_at("6.3.15", i_purva_sup, T::Aluk);
        } else if purva.has_text_in(&["varza", "kzara", "Sara", "vara"]) && uttara.has_text("ja") {
            // varzeja, varzaja
            p.optional_add_tag_at("6.3.16", i_purva_sup, T::Aluk);
        } else if uttara.has_text("sTa") && !p.is_chandasi() {
            // kUwasTa, ...
            p.step("6.3.20");
        } else if p.has_artha(Artha::Samasa(SamasaArtha::Samjnayam))
            && purva.has_text_in(&["stUpa", "dfzad", "hala"])
            && uttara.has_text_in(&["SARa", "mAzaka", "dvipadikA", "tripadikA"])
        {
            // stUpeSARa, dfzadimAzaka, haledvipadikA, halettripadikA
            //
            // The Kashika calls this a niyama on 6.3.9 (for the name of a tax in the east, the
            // uttarapada must start with a consonant), so we cite 6.3.10 for its examples.
            //
            // TODO: enforce the niyama for other names of a kara. That needs an input for it.
            p.add_tag_at("6.3.10", i_purva_sup, T::Aluk);
        } else if p.has_artha(Artha::Samasa(SamasaArtha::Samjnayam))
            && (purva.has_antya('a') || !purva.has_antya(AC))
        {
            // yuDiSWira, tvacisAra, araRyetilaka, ...
            p.add_tag_at("6.3.9", i_purva_sup, T::Aluk);
        } else if purva.has_text_in(&["hfd", "div"])
            && p.terms().iter().skip(i_uttara).any(|t| t.is_krt())
        {
            // hfdispfS, divispfS
            p.add_tag_at(Varttika("6.3.9.1"), i_purva_sup, T::Aluk);
        }
    } else if p.is_sasthi_tatpurusha() {
        let akrosha = p.has_artha(Artha::Samasa(SamasaArtha::Akrosha));
        let samjna = p.has_artha(Artha::Samasa(SamasaArtha::Samjnayam));
        if purva.has_text_in(RKARANTA_VIDYA_YONI) && uttara.has_text_in(&["svasf", "pati"]) {
            // mAtuHzvasA, mAtuHsvasA, mAtfzvasA, duhituHpati, duhitfpati
            p.optional_add_tag_at("6.3.24", i_purva_sup, T::Aluk);
        } else if purva.has_text_in(RKARANTA_VIDYA_YONI) && uttara.has_text_in(VIDYA_YONI_UTTARA) {
            // hotuHputra, hoturantevAsin, pituHputra
            p.add_tag_at("6.3.23", i_purva_sup, T::Aluk);
        } else if akrosha && uttara.has_text("putra") {
            // dAsyAHputra, dAsIputra
            p.optional_add_tag_at("6.3.22", i_purva_sup, T::Aluk);
        } else if akrosha {
            // cOrasyakula, vfzalasyakula
            p.add_tag_at("6.3.21", i_purva_sup, T::Aluk);
        } else if (purva.has_text("vAc") && uttara.has_text("yukti"))
            || (purva.has_text("diS") && uttara.has_text("daRqa"))
            || (purva.has_text("paSyat") && uttara.has_text("hara"))
        {
            // vAcoyukti, diSodaRqa, paSyatohara
            p.add_tag_at(Varttika("6.3.21.1"), i_purva_sup, T::Aluk);
        } else if samjna
            && purva.has_text("Svan")
            && uttara.has_text_in(&["Sepa", "pucCa", "lANgUla"])
        {
            // SunaHSepa, SunaHpucCa, SunolANgUla
            p.add_tag_at(Varttika("6.3.21.4"), i_purva_sup, T::Aluk);
        } else if purva.has_text("deva") && purva.has_tag(T::Bahuvacana) && uttara.has_text("priya")
        {
            // devAnAMpriya
            p.add_tag_at(Varttika("6.3.21.3"), i_purva_sup, T::Aluk);
        } else if purva.has_text("adas") && uttara.has_text_in(&["putra", "kula"]) {
            // amuzyaputra, amuzyakula (the base of AmuzyaputrikA and AmuzyakulikA)
            p.add_tag_at(Varttika("6.3.21.2"), i_purva_sup, T::Aluk);
        } else if purva.has_text("div") && uttara.has_text("dAsa") {
            // divodAsa
            p.add_tag_at(Varttika("6.3.21.5"), i_purva_sup, T::Aluk);
        }
    } else if p.has_tag(PT::Bahuvrihi)
        && p.find_first_with_tag(T::V7).is_some()
        && purva.has_text_in(SVANGA_6_3_12)
        && !uttara.has_text("kAma")
        && (purva.has_antya('a') || !purva.has_antya(AC))
    {
        // kaRWekAla, urasiloma, udaremaRi
        p.add_tag_at("6.3.12", i_purva_sup, T::Aluk);
    } else if i_mahat.is_some()
        && (p.has_tag_in(&[PT::Karmadharaya, PT::Bahuvrihi]) || uttara.has_text("jAtIya"))
    {
        p.run_at("6.3.46", i_mahat.expect("checked"), |t| t.set_antya("A"));
    } else if purva.has_text_in(&["dvi", "azwan"])
        && uttara.has_tag(T::Sankhya)
        && !p.has_tag(PT::Bahuvrihi)
        && !uttara.has_text("aSIti")
    {
        // dvAdaSan, azwAdaSan, dvAviMSati, ...
        let sub = if purva.has_text("dvi") { "dvA" } else { "azwA" };
        p.run_at("6.3.47", i_purva, |t| t.set_text(sub));
    } else if purva.has_text("azwan") && p.has_artha(Artha::Samasa(SamasaArtha::Samjnayam)) {
        // azwADyAyI, azwApada, ...
        p.run_at("6.3.125", i_purva, |t| t.set_text("azwA"));
    } else if purva.has_text("hfdaya")
        && (uttara.is(D::yat) || uttara.is(D::aR) || uttara.has_text_in(&["leKa", "lAsa"]))
    {
        // hflleKa, ...
        p.run_at("6.3.50", i_purva, |t| t.set_text("hfd"));
    } else if purva.has_text("pAda")
        && uttara.is(D::yat)
        && !p.has_artha(Artha::Taddhita(TaddhitaArtha::Tadarthye))
    {
        p.run_at("6.3.53", i_purva, |t| t.set_text("pad"));
    }

    let purva = p.get(i_purva)?;
    let uttara = p.get(i_uttara)?;
    let is_drk_drsha_vatu = || uttara.has_text_in(&["dfS"]) || uttara.is(D::vatup);

    if purva.has_u("naY") {
        p.run_at("6.3.73", i_purva, |t| t.set_text("a"));

        let uttara = p.get(i_uttara)?;
        if uttara.has_adi(AC) {
            // The uttarapada may be a finished base (e.g. `ud + Cid + ktin`), but the `n` comes
            // from the purvapada, so it is not a rule inside that base.
            p.allowing_settled_changes(|p| {
                p.run_at("6.3.74", i_uttara, |t| t.text.insert(0, 'n'));
            });
        }
    } else if purva.has_text("saha") && p.has_tag(PT::Bahuvrihi) {
        // TODO: 6.3.78 may also apply to other samasas.
        if p.has_artha(Artha::Samasa(SamasaArtha::Samjnayam)) {
            p.run_at("6.3.78", i_purva, |t| t.set_text("sa"));
        } else {
            // saputra, sahaputra
            p.optional_run_at("6.3.82", i_purva, |t| t.set_text("sa"));
        }
    } else if purva.has_text("samAna") {
        if uttara.has_text_in(&[
            "jyotis", "janapada", "rAtri", "nABi", "nAman", "gotra", "rUpa", "sTAna", "varRa",
            "vayas", "vacana", "banDu",
        ]) {
            // sajyotiH, ...
            p.run_at("6.3.85", i_purva, |t| t.set_text("sa"));
        } else if uttara.has_text("tIrTa") && p.has(i_uttara + 1, |t| t.is(D::yat)) {
            // satIrTya, ...
            p.run_at("6.3.87", i_purva, |t| t.set_text("sa"));
        } else if uttara.has_text("udara") && p.has(i_uttara + 1, |t| t.is(D::yat)) {
            // sodarya, samAnodarya
            p.run_at("6.3.88", i_purva, |t| t.set_text("sa"));
        } else if is_drk_drsha_vatu() {
            // sadfS, sadfSa
            p.run_at("6.3.89", i_purva, |t| t.set_text("sa"));
        }
    } else if purva.has_text_in(&["idam", "kim"]) && is_drk_drsha_vatu() {
        // kIdfk, Idfk, ...
        op::aadesha(
            "6.3.90",
            p,
            i_purva,
            if purva.has_text("idam") { IS } else { kI },
        );
    } else if purva.is_sarvanama() && is_drk_drsha_vatu() {
        // tAdfk, ...
        op::aadesha("6.3.91", p, i_purva, A);
        // p.run_at("6.3.91", i_purva, |t| t.set_antya("A"));
    } else if purva.has_text("ku") && p.is_tatpurusha() {
        if uttara.has_text_in(&["paTin", "akza"]) {
            // kApaTa, kAkza
            p.run_at("6.3.104", i_purva, |t| t.set_text("kA"));
        } else if uttara.has_text_in(&["raTa", "vada"]) {
            // kadraTa, ...
            p.run_at("6.3.102", i_purva, |t| t.set_text("kat"));
        } else if uttara.has_adi(AC) {
            // kadajaH, ...
            p.run_at("6.3.101", i_purva, |t| t.set_text("kat"));
        }
    } else if purva.has_text("SinG") && uttara.has_text("ARaka") {
        // TODO: add many others
        p.optional_run_at("6.3.109", i_uttara, |t| t.set_text("ARa"));
    } else if uttara.is(D::valac) {
        if purva.has_text_in(&["utsAha", "BrAtf", "pitf", "putra"]) {
            // utsAhavala, ...
            // TODO: "putra" not part of the varttika, but then how do we derive
            // putravala?
            p.step(Varttika("6.3.118.1"));
        } else {
            // AsutIvala, ...
            let antya = purva.antya()?;
            if al::is_hrasva(antya) {
                let sub = al::to_dirgha(purva.antya()?)?;
                p.run_at("6.3.118", i_purva, |t| {
                    t.set_antya_char(sub);
                });
            }
        }
    } else if !purva.is_avyaya() && p.find_last_with_tag(T::Kit).is_some() {
        let ajanta = al::is_ac(purva.antya()?);
        let i_khit = p.find_last_where(|t| t.has_tag(T::Kit))?;
        debug_assert!(i_khit > 0);

        if purva.has_text_in(&["vAc", "pur"]) {
            // vAcaMyama, purandara
            //
            // This function runs after each suffix is added, and the `am` is a separate term, so
            // `purva` is unchanged after the first run. Check that we haven't already added `am`.
            let already_added = p.has(i_purva + 1, |t| t.is(Sup::am) && t.has_tag(T::Aluk));
            if already_added {
                return Some(());
            }
            p.run("6.3.69", |p| {
                let mut am = Term::from(Sup::am);
                am.add_tags(&[T::Vibhakti, T::V2, T::Pada, T::Aluk]);
                p.insert_after(i_purva, am);
                p.set(i_purva, |t| t.remove_tag(T::Pada));
            });
        } else if purva.num_vowels() == 1 && purva.has_antya(AC) && !purva.has_antya(AA) {
            p.run("6.3.68", |p| {
                let mut am = Term::from(Sup::am);
                am.add_tags(&[T::Vibhakti, T::V2, T::Pada, T::Aluk]);
                p.insert_after(i_purva, am);
            });
        } else if purva.has_u_in(&["arus", "dvizat"]) || ajanta {
            if al::is_dirgha(purva.antya()?) && !purva.is_avyaya() {
                let sub = al::to_hrasva(purva.antya()?)?;
                p.run_at("6.3.66", i_purva, |t| {
                    t.set_antya_char(sub);
                });
            }

            // aruntuda, dvizantapa
            p.run_at("6.3.67", i_purva, |t| {
                op::mit("m")(t);
                // HACK: add `pada` for m -> M (8.3.23).
                t.add_tag(T::Pada);
            });
        }
    }
    Some(())
}

pub fn run_after_guna_and_bhasya(p: &mut Prakriya) -> Option<()> {
    let i_purva = 0;
    let i_uttara = p.find_next_where(i_purva, |t| !t.is_empty())?;
    let purva = p.get(i_purva)?;
    let uttara = p.get(i_uttara)?;

    if purva.is_upasarga() {
        if p.has(i_uttara + 1, |t| t.is(K::GaY)) {
            // rule is "bahulam"
            if purva.is(U::ni) && uttara.has_u_in(&["vfN", "vfY"]) {
                // nIvAra
                p.run_at("6.3.122", i_purva, |t| t.set_antya("I"));
            }
        } else if purva.has_antya(IK) {
            if uttara.has_text("kAS") && p.has(i_uttara + 1, |t| t.is(K::ac)) {
                // nIkASa, vIkASa, anUkASa
                let sub = al::to_dirgha(purva.antya()?)?;
                p.run_at("6.3.123", i_purva, |t| t.set_antya_char(sub));
            } else if uttara.has_tag(T::Ghu) && uttara.has_text("t") {
                // nItta, vItta, parItta
                let sub = al::to_dirgha(purva.antya()?)?;
                p.run_at("6.3.124", i_purva, |t| t.set_antya_char(sub));
            }
        }
    }
    let purva = p.get(i_purva)?;
    let uttara = p.get(i_uttara)?;
    if uttara.has_u_in(&[
        "Ra\\ha~^", "vftu~\\", "vfzu~", "vya\\Da~", "ruca~\\", "zaha~\\", "tanu~^",
    ]) && p.has(i_uttara + 1, |t| t.is(K::kvip))
        && al::is_hrasva(purva.antya()?)
    {
        // upAnat, nIvft, prAvfw, hfdayAvit, nIruk, ftIzaw, ...
        //
        // TODO: marmAvit (the `n` of `marman` is deleted later, so its last sound is not a vowel
        // yet) and parItat (6.4.40 should apply to `tan`).
        let sub = al::to_dirgha(purva.antya()?)?;
        p.run_at("6.3.116", i_purva, |t| t.set_antya_char(sub));
    }
    let purva = p.get(i_purva)?;
    let uttara = p.get(i_uttara)?;
    if uttara.has_u_in(&["ancu~", "ancu~^"]) && p.has(i_uttara + 1, |t| t.is(K::kvin)) {
        // 6.3.92 carries "ancati apratyaye": a following anc whose pratyaya has disappeared.
        if purva.has_text("sam") {
            // samyaN, samIcaH
            p.run_at("6.3.93", i_purva, |t| t.set_text("sami"));
        } else if purva.has_text("tiras")
            && !uttara.has_text("c")
            && p.find_next_where(i_uttara, |t| t.is_sup() || t.is_stri_pratyaya())
                .is_some()
        {
            // tiryaN, but tiraScaH, where the a of anc is elided (alope). Whether it is elided
            // (6.4.138) depends on the ending, so wait for one: the bare stem keeps tiras.
            p.run_at("6.3.94", i_purva, |t| t.set_text("tiri"));
        }
    }

    let purva = p.get(i_purva)?;
    let uttara = p.get(i_uttara)?;
    if uttara.has_text("c") && uttara.has_u_in(&["ancu~", "ancu~^"]) {
        let dirgha = al::to_dirgha(purva.antya()?)?;
        p.run_at("6.3.138", i_purva, |t| t.set_antya_char(dirgha));
    } else if uttara.has_text("citi") && p.has(i_uttara + 1, |t| t.is(D::kap)) {
        // citIka
        p.run_at("6.3.125", i_uttara, |t| t.set_antya_char('I'));
    }

    Some(())
}

//! Generates the *vigraha-vākya* (the analytical paraphrase) of a *samāsa*, such as
//! `rAjYaH puruzaH` for `rAjapuruza`.
//!
//! The vigraha is written from the padas of the `Samasa`, each in the vibhakti and vacana that it
//! was given with, so it needs no information that the `Samasa` does not already have. Words are
//! written separately, with no sandhi between them.
//!
//! Supported so far: tatpurusha (including *naY* and the other gati/avyaya first members),
//! kevala, karmadharaya, bahuvrihi, dvandva, the dvigu and the samahara dvigu, and the avyayibhava. An avyaya
//! in `AVYAYIBHAVA_VIGRAHAS` has the wording of its sense. Any other avyaya follows the noun, which
//! keeps its own vibhakti (`dehAt UrDva`). Every other type has no vigraha yet.

use crate::args::{BaseKrt, Krt};
use crate::args::{
    Krdanta, Lakara, Linga, Pratipadika, Prayoga, Purusha, Samasa, SamasaType, Slp1String, Subanta,
    Tinanta, Vacana, Vibhakti, VigrahaStep,
};
use crate::core::{Prakriya, Rule};
use crate::sounds::AC;
use crate::Vyakarana;

/// The word that follows each member of a dvandva (`rAmaH ca kfzRaH ca`).
const CA: &str = "ca";

/// Returns the texts of every form of `pada`, without duplicates.
///
/// A nañ is written as `na`: the `Y` of `naY` is an anubandha, not part of the word.
fn pada_forms(v: &Vyakarana, pada: &Subanta) -> Vec<String> {
    if pada.is_avyaya() {
        if let Pratipadika::Basic(basic) = pada.pratipadika() {
            if basic.text() == "naY" {
                return vec!["na".to_string()];
            }
        }
    }

    let mut ret: Vec<String> = v.derive_subantas(pada).iter().map(|p| p.text()).collect();
    ret.sort();
    ret.dedup();
    ret
}

/// A word of a vigraha: all the forms that can stand in its place.
type Slot = Vec<String>;

/// Returns a slot with only `text`.
fn fixed(text: &str) -> Slot {
    vec![text.to_string()]
}

/// Returns one slot for each pada, holding every form of that pada.
fn pada_slots(v: &Vyakarana, padas: &[Subanta]) -> Vec<Slot> {
    padas.iter().map(|pada| pada_forms(v, pada)).collect()
}

/// Writes a vigraha on one line. The words are separated by spaces. A word with several forms is
/// written in parentheses, with its forms separated by ` / `:
/// `sarvayogAH ( viniHsftAH / vinissftAH ) ( yasmAd / yasmAt ) saH`.
///
/// The spaces keep the marks apart from the Devanagari text, where `/` is also a svara mark. The
/// forms of each word are independent of each other, so the line stands for every sentence that is
/// made by choosing one form of each word.
fn render(slots: &[Slot]) -> String {
    slots
        .iter()
        .map(|forms| match forms.as_slice() {
            [form] => form.clone(),
            _ => format!("( {} )", forms.join(" / ")),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Returns `pada` with a different vibhakti and vacana.
fn with_vibhakti_vacana(pada: &Subanta, vibhakti: Vibhakti, vacana: Vacana) -> Subanta {
    if pada.is_avyaya() {
        return pada.clone();
    }
    Subanta::new(pada.pratipadika().clone(), pada.linga(), vibhakti, vacana)
}

/// Returns a pronoun (`tad`, `yad`) that agrees with `pada` in linga, vibhakti and vacana.
fn pronoun_like(text: &str, pada: &Subanta) -> Subanta {
    pronoun(text, pada.linga(), pada.vibhakti(), pada.vacana())
}

/// Returns a form of a pronoun (`tad`, `yad`).
fn pronoun(text: &str, linga: Linga, vibhakti: Vibhakti, vacana: Vacana) -> Subanta {
    let basic = Pratipadika::basic(Slp1String::from(text).expect("ok"));
    Subanta::new(basic, linga, vibhakti, vacana)
}

/// How a short form is written as a full word in a vigraha.
#[derive(Clone, Copy)]
enum Full {
    /// An adjective that agrees with the next pada (`SoBanaH puruzaH`).
    Adjective(&'static str),
    /// An avyaya, which has no agreement (`suzWu`).
    Avyaya(&'static str),
}

/// Short forms that are written as a full word in a vigraha, since the short form cannot be
/// declined: `su` is written as `SoBana` (`SoBanaH puruzaH`). A short form with several senses
/// has one entry for each, and each gives its own vigraha.
const VIGRAHA_EXPANSIONS: &[(&str, Full)] = &[
    ("su", Full::Adjective("SoBana")),
    ("su", Full::Avyaya("suzWu")),
    ("ku", Full::Adjective("kutsita")),
    ("dur", Full::Adjective("duzwa")),
];

/// Returns `padas` with the short form at `i` written as `full`.
///
/// An adjective agrees with the next pada in linga, vibhakti and vacana. It returns `None` if
/// there is no declinable pada after the short form.
fn expand_short_form(padas: &[Subanta], i: usize, full: Full) -> Option<Vec<Subanta>> {
    let mut ret = padas.to_vec();
    ret[i] = match full {
        Full::Adjective(text) => {
            let next = padas[i + 1..].iter().find(|p| !p.is_avyaya())?;
            pronoun_like(text, next)
        }
        Full::Avyaya(text) => {
            Subanta::avyaya(Pratipadika::avyaya(Slp1String::from(text).expect("ok")))
        }
    };
    Some(ret)
}

/// Returns every way to write the pada list of a vigraha, with each short form replaced by one
/// of its full words (`VIGRAHA_EXPANSIONS`). A list with no short form has one way: itself.
fn expand_short_forms(padas: &[Subanta]) -> Vec<Vec<Subanta>> {
    let mut ret = vec![padas.to_vec()];
    for i in 0..padas.len() {
        let Pratipadika::Basic(basic) = padas[i].pratipadika() else {
            continue;
        };
        if !padas[i].is_avyaya() {
            continue;
        }

        let mut next = Vec::new();
        for variant in &ret {
            let expansions: Vec<Vec<Subanta>> = VIGRAHA_EXPANSIONS
                .iter()
                .filter(|(short, _)| *short == basic.text())
                .filter_map(|(_, full)| expand_short_form(variant, i, *full))
                .collect();
            if expansions.is_empty() {
                next.push(variant.clone());
            } else {
                next.extend(expansions);
            }
        }
        ret = next;
    }
    ret
}

/// How the vigraha of an avyayibhava is written, by its avyaya: the vibhakti (and, if it is set,
/// the vacana) of the noun, and the template of the vigraha. In the template, each `{}` is the noun
/// and each `{yad}` is the form of `yad` that agrees with the noun. An avyaya with several senses
/// has one entry for each sense.
///
/// The senses and wording are from the Kashika on 2.1.6 - 2.1.15. TODO: the rest of the senses
/// (`ati` of *asamprati*, `sa` of *sAdfSya* and *sampatti*, `iti`, `yAvat`, ...).
const AVYAYIBHAVA_VIGRAHAS: &[(&str, Vibhakti, Option<Vacana>, &str)] = &[
    // 2.1.6 vibhakti: strISu aDikftya
    ("aDi", Vibhakti::Saptami, None, "{} aDikftya"),
    // 2.1.6 samIpa: kumBasya samIpam
    ("upa", Vibhakti::Sasthi, None, "{} samIpam"),
    // 2.1.6 samfdDi: madrARAm samfdDiH
    ("su", Vibhakti::Sasthi, None, "{} samfdDiH"),
    // 2.1.6 vyfdDi: gavadikAnAm fdDeH aBAvaH
    ("dur", Vibhakti::Sasthi, None, "{} fdDeH aBAvaH"),
    // 2.1.6 arTABAva: makzikARAm aBAvaH
    ("nir", Vibhakti::Sasthi, None, "{} aBAvaH"),
    // 2.1.6 atyaya: himasya atyayaH
    ("ati", Vibhakti::Sasthi, None, "{} atyayaH"),
    // 2.1.6 paScAt: raTAnAm paScAt
    ("anu", Vibhakti::Sasthi, None, "{} paScAt"),
    // 2.1.6 AnupUrvya: jyezWAnAm AnupUrvyeRa
    ("anu", Vibhakti::Sasthi, None, "{} AnupUrvyeRa"),
    // 2.1.6 vIpsA: arTam arTam prati
    ("prati", Vibhakti::Dvitiya, None, "{} {} prati"),
    // 2.1.6 padArTAnativfttiH: SaktiM anatikramya
    ("yaTA", Vibhakti::Dvitiya, None, "{} anatikramya"),
    // 2.1.7 yaTAvfdDam: ye ye vfdDAH
    (
        "yaTA",
        Vibhakti::Prathama,
        Some(Vacana::Bahu),
        "{yad} {yad} {}",
    ),
    // 2.1.6 yaugapadya: yugapat cakram
    ("sa", Vibhakti::Dvitiya, None, "yugapat {}"),
    // 2.1.6 sAkalya: tfRam api aparityajya
    ("sa", Vibhakti::Dvitiya, None, "{} api aparityajya"),
    // 2.1.12 apatrigartam: apa trigartebhyaH
    ("apa", Vibhakti::Panchami, None, "apa {}"),
    ("pari", Vibhakti::Panchami, None, "pari {}"),
    ("bahis", Vibhakti::Panchami, None, "bahiH {}"),
    ("prAk", Vibhakti::Panchami, None, "prAk {}"),
    // 2.1.13 ApATaliputram: A pATaliputrAt
    ("A", Vibhakti::Panchami, None, "A {}"),
    // 2.1.14 abyagni: agnim aBi
    ("aBi", Vibhakti::Dvitiya, None, "{} aBi"),
    ("prati", Vibhakti::Dvitiya, None, "{} prati"),
    // 2.1.15 - 2.1.16 anuvanam: vanam anu
    ("anu", Vibhakti::Dvitiya, None, "{} anu"),
];

/// Returns the vigraha-vakyas of an avyayibhava of an avyaya and a noun, or `None` if it has a
/// different shape.
///
/// An avyaya in `AVYAYIBHAVA_VIGRAHAS` is written as that table says. Any other avyaya has no
/// list of senses, so it is written after the noun as it is given, and the noun keeps the vibhakti
/// and vacana that it was given with (`dehAt UrDva`).
fn avyayibhava_vigrahas(v: &Vyakarana, padas: &[Subanta]) -> Option<Vec<String>> {
    let [purva, uttara] = padas else {
        return None;
    };
    if !purva.is_avyaya() {
        return None;
    }
    let Pratipadika::Basic(basic) = purva.pratipadika() else {
        return None;
    };

    let mut ret = Vec::new();
    for (avyaya, vibhakti, vacana, template) in AVYAYIBHAVA_VIGRAHAS {
        if basic.text() != *avyaya {
            continue;
        }
        let vacana = vacana.unwrap_or_else(|| uttara.vacana());
        let noun = with_vibhakti_vacana(uttara, *vibhakti, vacana);
        // The yad (if any) agrees with the noun.
        let yad_forms = if template.contains("{yad}") {
            pada_forms(v, &pronoun_like("yad", &noun))
        } else {
            Vec::new()
        };
        let noun_forms = pada_forms(v, &noun);
        let slots: Vec<Slot> = template
            .split_whitespace()
            .map(|word| match word {
                "{}" => noun_forms.clone(),
                "{yad}" => yad_forms.clone(),
                _ => fixed(word),
            })
            .collect();
        ret.push(render(&slots));
    }
    if ret.is_empty() {
        ret.push(render(&[pada_forms(v, uttara), pada_forms(v, purva)]));
    }
    Some(ret)
}

/// Returns the word that says that a samahara dvandva is a group of `n` members.
fn samahara_phrase(n: usize) -> &'static str {
    if n == 2 {
        "anayoH samAhAraH"
    } else {
        "eteSAM samAhAraH"
    }
}

/// Returns the vigraha-vakyas of `samasa`, or `None` if its type has no vigraha yet.
///
/// A pada with several forms does not give several vakyas. Its forms are written together in
/// the vakya, in parentheses and separated by ` / ` (`( yasmAd / yasmAt )`). A type can still give several vakyas if it has
/// several different ways to explain the samasa.
pub(crate) fn derive_vigrahas(v: &Vyakarana, samasa: &Samasa) -> Option<Vec<String>> {
    derive_agreeing_vigrahas(v, samasa, None)
}

/// The linga and vacana of the pada that a samasa is in. The "yad" and "tad" of a bahuvrihi agree
/// with them.
type Agreement = Option<(Linga, Vacana)>;

/// Like `derive_vigrahas`, for a samasa whose pada has `agreement`.
fn derive_agreeing_vigrahas(
    v: &Vyakarana,
    samasa: &Samasa,
    agreement: Agreement,
) -> Option<Vec<String>> {
    // The avyayibhava uses the short form itself (`su` in `{} samfdDiH`).
    if samasa.samasa_type() == SamasaType::Avyayibhava {
        return derive_vigrahas_for(v, samasa, samasa.padas(), agreement);
    }

    let mut ret = Vec::new();
    for padas in expand_short_forms(samasa.padas()) {
        ret.extend(derive_vigrahas_for(v, samasa, &padas, agreement)?);
    }
    Some(ret)
}

/// Returns the vigrahas of `samasa` when its padas are written as `padas`.
fn derive_vigrahas_for(
    v: &Vyakarana,
    samasa: &Samasa,
    padas: &[Subanta],
    agreement: Agreement,
) -> Option<Vec<String>> {
    let ret = match samasa.samasa_type() {
        // kazwam SritaH, rAjYaH puruzaH, na brAhmaRaH, na ekaH
        // A dvigu that is not a group has the numeral and the noun in the same vibhakti (paYca
        // gAvaH, paYca gAvaH DanaM). It has no word for the group, unlike the samahara dvigu.
        SamasaType::Tatpurusha | SamasaType::Kevala | SamasaType::Dvigu => {
            vec![render(&pada_slots(v, padas))]
        }
        // rAmaH ca kfzRaH ca
        SamasaType::Dvandva => vec![render(&with_ca(pada_slots(v, padas)))],
        // pARiH ca pAdaH ca anayoH samAhAraH
        SamasaType::SamaharaDvandva => {
            let mut slots = with_ca(pada_slots(v, padas));
            slots.push(fixed(samahara_phrase(padas.len())));
            vec![render(&slots)]
        }
        // mahAn ca saH rAjA ca
        SamasaType::Karmadharaya => {
            let [purva, uttara] = padas else {
                return None;
            };
            // The "tad" agrees with the second pada (nIlam ca tat utpalam ca).
            let tad = pronoun_like("tad", uttara);
            let slots = vec![
                pada_forms(v, purva),
                fixed(CA),
                pada_forms(v, &tad),
                pada_forms(v, uttara),
                fixed(CA),
            ];
            vec![render(&slots)]
        }
        // padmam nABiH yasya saH
        SamasaType::Bahuvrihi => {
            // `(vigraha-pada ...)` chooses another form of "yad": prAptam udakam yam saH.
            if let Some(yad) = samasa.vigraha_pada() {
                // The pada of the samasa, if known, decides the linga and vacana.
                let (linga, vacana) = agreement.unwrap_or((yad.linga(), yad.vacana()));
                let mut padas = padas.to_vec();
                padas.push(pronoun("yad", linga, yad.vibhakti(), vacana));
                // The "tad" is in the first vibhakti and agrees with the "yad".
                let tad = pronoun("tad", linga, Vibhakti::Prathama, vacana);
                padas.push(tad);
                return Some(vec![render(&pada_slots(v, &padas))]);
            }

            let mut slots = pada_slots(v, padas);
            if let Some((linga, vacana)) = agreement {
                // yasya tat, yayoH te, yezAm tAH. A 2.2.28 bahuvrihi has "yad" in the
                // nominative: saha putreRa yO tO.
                let vibhakti = if samasa.is_saha_bahuvrihi() {
                    Vibhakti::Prathama
                } else {
                    Vibhakti::Sasthi
                };
                slots.push(pada_forms(v, &pronoun("yad", linga, vibhakti, vacana)));
                slots.push(pada_forms(
                    v,
                    &pronoun("tad", linga, Vibhakti::Prathama, vacana),
                ));
            } else {
                // A feminine bahuvrihi is "yasyAH sA". A 2.2.28 bahuvrihi is in the nominative:
                // saha putreRa yaH saH.
                let tail = match (samasa.is_saha_bahuvrihi(), samasa.stri()) {
                    (true, true) => "yA sA",
                    (true, false) => "yaH saH",
                    (false, true) => "yasyAH sA",
                    (false, false) => "yasya saH",
                };
                slots.push(fixed(tail));
            }
            vec![render(&slots)]
        }
        // paYcAnAm pAtrANAm samAhAraH
        SamasaType::SamaharaDvigu => {
            // The group of a numeral and a noun: both are in the genitive plural, or the genitive
            // dual if the numeral is "dvi" (dvayoH pAtrayoH samAhAraH).
            let is_dvi = matches!(
                padas.first().map(|p| p.pratipadika()),
                Some(Pratipadika::Basic(b)) if b.text() == "dvi"
            );
            let vacana = if is_dvi { Vacana::Dvi } else { Vacana::Bahu };
            let genitives: Vec<Subanta> = padas
                .iter()
                .map(|p| with_vibhakti_vacana(p, Vibhakti::Sasthi, vacana))
                .collect();
            let mut slots = pada_slots(v, &genitives);
            slots.push(fixed("samAhAraH"));
            vec![render(&slots)]
        }
        SamasaType::Avyayibhava => return avyayibhava_vigrahas(v, padas),
        _ => return None,
    };
    Some(ret)
}

/// Writes `ca` after each slot.
fn with_ca(slots: Vec<Slot>) -> Vec<Slot> {
    slots
        .into_iter()
        .flat_map(|slot| [slot, fixed(CA)])
        .collect()
}

/// Returns the vigraha of `samasa` and of every samasa that is one of its padas, in order, or `None`
/// if the type of `samasa` itself has no vigraha yet.
///
/// `linga` is the linga that `samasa` was given with, if known, and `vacana` is its vacana. A nested
/// samasa has the linga and vacana of the pada that it is in. A nested samasa whose type has no vigraha yet is left out of the result.
pub(crate) fn derive_vigraha_steps(
    v: &Vyakarana,
    samasa: &Samasa,
    linga: Option<Linga>,
    vacana: Option<Vacana>,
) -> Option<Vec<VigrahaStep>> {
    fn collect(
        v: &Vyakarana,
        samasa: &Samasa,
        given: Option<Linga>,
        agreement: Agreement,
        steps: &mut Vec<VigrahaStep>,
    ) -> Option<()> {
        let mut vigrahas = derive_agreeing_vigrahas(v, samasa, agreement)?;
        vigrahas.sort();
        vigrahas.dedup();

        let prakriyas = v.derive_samasas(samasa);
        let mut texts: Vec<String> = prakriyas.iter().map(|p| p.text()).collect();
        texts.sort();
        texts.dedup();

        // The sutras for a dvigu and an avyayibhava decide the linga of the samasa. The last term
        // of the samasa has it. Another samasa has the linga that it was given with.
        let by_sutra = matches!(
            samasa.samasa_type(),
            SamasaType::Dvigu | SamasaType::SamaharaDvigu | SamasaType::Avyayibhava
        );
        let linga = if by_sutra {
            prakriyas
                .iter()
                .find_map(|p| {
                    p.terms()
                        .iter()
                        .rev()
                        .find(|t| t.is_samasa())
                        .and_then(|t| t.pada_linga())
                })
                .or(given)
        } else {
            given
        };

        steps.push(VigrahaStep {
            samasa: texts,
            vigrahas,
            linga,
        });
        for pada in samasa.padas() {
            if let Pratipadika::Samasa(inner) = pada.pratipadika() {
                // A nested samasa without a vigraha is skipped.
                let agreement = Some((pada.linga(), pada.vacana()));
                let _ = collect(v, inner, Some(pada.linga()), agreement, steps);
            }
        }
        Some(())
    }

    let mut steps = Vec::new();
    collect(v, samasa, linga, linga.zip(vacana), &mut steps)?;
    Some(steps)
}

/// Returns the forms of the dhatu of `krdanta`, with its prefixes, in `tumun`.
fn tumun_forms(v: &Vyakarana, krdanta: &Krdanta) -> Option<Vec<String>> {
    let tumun = Krdanta::builder()
        .dhatu(krdanta.dhatu().clone())
        .krt(BaseKrt::tumun)
        .build()
        .ok()?;
    let mut forms: Vec<String> = v.derive_krdantas(&tumun).iter().map(|p| p.text()).collect();
    forms.sort();
    forms.dedup();
    Some(forms)
}

/// For a `Kal` krdanta with an upapada of 3.3.126, returns the word that says what its upapada
/// means: with difficulty (`dus`, `dur`) or without it (`Izat`, `su`). The word has no final
/// sound, which depends on the next word.
fn khal_adverb(krdanta: &Krdanta) -> Option<&'static str> {
    if !matches!(krdanta.krt(), Krt::Base(BaseKrt::Kal)) {
        return None;
    }
    match krdanta.upapada()?.pratipadika() {
        Pratipadika::Basic(basic) => match basic.text() {
            "dus" | "dur" => Some("kfcCra"),
            "Izat" | "su" => Some("akfcCra"),
            _ => None,
        },
        _ => None,
    }
}

/// Writes `adverb` before `next`, ending in `m` before a vowel and `M` before a consonant.
fn with_final_m(adverb: &str, next: &str) -> String {
    let m = if next.starts_with(|c| AC.contains(c)) {
        'm'
    } else {
        'M'
    };
    format!("{}{} {}", adverb, m, next)
}

/// Returns the vigrahas of a krdanta that paraphrases its upapada and its dhatu with a verb: the
/// upapada, then `<dhatu>+tumun SIlam asya` for 3.2.78 or the tinanta of the dhatu otherwise.
fn upapada_vigrahas(v: &Vyakarana, krdanta: &Krdanta) -> Option<Vec<String>> {
    let upapada = krdanta.upapada()?;
    let kartari = matches!(krdanta.prayoga(), None | Some(Prayoga::Kartari));
    // `su` is not a word by itself, so the vigraha has the avyaya `suzWu` in its place (`sukft:
    // suzWu karoti`), whether or not the upapada is marked as an avyaya.
    let is_su = matches!(upapada.pratipadika(), Pratipadika::Basic(b) if b.text() == "su");
    if !kartari || (upapada.is_avyaya() && !is_su) {
        return None;
    }
    let upapadas = if is_su {
        vec!["suzWu".to_string()]
    } else {
        pada_forms(v, upapada)
    };

    let prakriyas = v.derive_krdantas(krdanta);
    // A krdanta in 3.2.78 (uzRaBojin) has the sense of habit: `uzRam Boktum SIlam asya`. Any
    // other upapada-krdanta is a paraphrase with the tinanta of its dhatu.
    let is_tacchilya = |p: &Prakriya| {
        p.history()
            .iter()
            .any(|s| s.rule() == Rule::Ashtadhyayi("3.2.78"))
    };
    let tacchilya = !prakriyas.is_empty() && prakriyas.iter().all(is_tacchilya);

    let predicates: Vec<String> = if tacchilya {
        tumun_forms(v, krdanta)?
            .iter()
            .map(|form| format!("{} SIlam asya", form))
            .collect()
    } else {
        let tin = Tinanta::builder()
            .dhatu(krdanta.dhatu().clone())
            .prayoga(Prayoga::Kartari)
            .lakara(Lakara::Lat)
            .purusha(Purusha::Prathama)
            .vacana(Vacana::Eka)
            .build()
            .ok()?;
        let mut forms: Vec<String> = v.derive_tinantas(&tin).iter().map(|p| p.text()).collect();
        forms.sort();
        forms.dedup();
        forms
    };

    let mut vigrahas = Vec::new();
    for upapada in upapadas {
        for predicate in &predicates {
            vigrahas.push(format!("{} {}", upapada, predicate));
        }
    }
    Some(vigrahas)
}

/// Returns the step for a krdanta that compounds with its upapada (2.2.19), such as
/// `kumBakAra: kumBaM karoti`, or `None` if it has no such vigraha yet.
///
/// The compound is a nitya samasa, so its vigraha is a paraphrase: the upapada, in the vibhakti
/// that it was given with, and the tinanta of the dhatu in laT, kartari, prathama, eka. A krdanta
/// in 3.2.78 (habit) has `<dhatu>+tumun SIlam asya` instead. An
/// ubhayapadi dhatu has a tinanta in each pada, and so gives one vigraha for each.
///
/// A `Kal` krdanta with an upapada of 3.3.126 has `kfcCraM <dhatu>+tumun` (`dus`, `dur`) or
/// `akfcCraM <dhatu>+tumun` (`Izat`, `su`), in any prayoga, whether or not the upapada is marked
/// as an avyaya.
///
/// Any other krdanta has a vigraha only if it is in kartari prayoga and neither it nor its upapada
/// is an avyaya. The upapada `su` is the exception: its vigraha has the avyaya `suzWu`
/// (`sukft: suzWu karoti`).
pub(crate) fn derive_krdanta_vigraha_step(v: &Vyakarana, krdanta: &Krdanta) -> Option<VigrahaStep> {
    krdanta.upapada()?;
    if krdanta.krt().is_avyaya() {
        return None;
    }

    let mut vigrahas: Vec<String> = match khal_adverb(krdanta) {
        Some(adverb) => tumun_forms(v, krdanta)?
            .iter()
            .map(|form| with_final_m(adverb, form))
            .collect(),
        None => upapada_vigrahas(v, krdanta)?,
    };
    vigrahas.sort();
    vigrahas.dedup();

    let mut texts: Vec<String> = v
        .derive_krdantas(krdanta)
        .iter()
        .map(|p| p.text())
        .collect();
    texts.sort();
    texts.dedup();
    if vigrahas.is_empty() || texts.is_empty() {
        return None;
    }
    Some(VigrahaStep {
        samasa: texts,
        vigrahas,
        linga: None,
    })
}

/*!
Implements the taddhita prakarana (4.1.76 - end of 5.4).

The taddhita prakarana has more than 1000 sutras and thus represents more than a quarter of all
rules in the Ashtadhyayi. The core types here are:

- `Taddhita`, which enumerates all of the taddhita pratyayas that Vidyut supports.
- `Artha`, which lists most of the meaning conditions that Vidyut supports.
- `TaddhitaPrakriya`, which wraps `Prakriya` and adds various helper methods specific to creating
  derivations with taddhitas.
*/
use crate::args::{Agama, Sup, Taddhita};
use crate::core::Prakriya;
use crate::core::Tag as T;
use crate::core::Term;
use crate::it_samjna;

mod matvartha_prakarana;
mod nan_snan_adhikara_prakarana;
mod panchami_prakarana;
mod pragdishiya;
mod pragdivyatiya;
mod pragghitiya;
pub(crate) mod pragiviya;
mod pragvahatiya;
mod pragvatiya;
mod prakkritiya;
mod samasanta_prakarana;
mod svarthika_prakarana;
mod utils;

pub(crate) use svarthika_prakarana::QAC_KR_WORDS;

/// Runs the taddhita-prakarana and adds `taddhita` to `prakriya` if and only if there is a sutra
/// capable of doing so. Returns whether `taddhita` was added.
///
/// A sutra is capable of acting if and only if all of these conditions apply:
///
/// 1. It requires terms or samjnas that are present in `prakriya`. For example, sutra 4.3.157 adds
///    vuY-pratyaya only after the base "uzwra".
///
/// 2. It is not blocked by some other sutra. For example, sutra 4.3.135, which adds aR-pratyaya,
///    is blocked by 4.3.157, which adds vuY-pratyaya.
///
/// 3. It implies a meaning condition that is compatible with `prakriya`. For example, sutra
///    4.3.157 adds vuY-pratyaya after "uzwra" in the sense of "product or part." In other senses,
///    different pratyayas might be available instead.
pub fn run(prakriya: &mut Prakriya, taddhita: Taddhita) -> bool {
    let mut taddhita_prakriya = utils::TaddhitaPrakriya::new(prakriya, taddhita);
    let tp = &mut taddhita_prakriya;

    // Tradition divides the the taddhita rules into 12 distinct sections. Accordingly, we split
    // our rules into 12 distinct modules, one for each section.

    // 5.4.14
    svarthika_prakarana::run_for_rac(tp);

    // 4.1.83 - 4.3.168 (end of 4.3)
    pragdivyatiya::run(tp);
    // 4.4.1 - 4.4.74
    pragvahatiya::run(tp);
    // 4.4.75 - 4.4.144 (end of 4.4)
    pragghitiya::run(tp);

    // 5.1.1 - 5.1.17
    prakkritiya::run(tp);
    // 5.1.18 - 5.1.114
    pragvatiya::run(tp);
    // 5.1.115 - 5.1.136 (end of 5.1)
    nan_snan_adhikara_prakarana::run(tp);

    // 5.2.1 - 5.2.44
    panchami_prakarana::run(tp);
    // 5.2.45 - 5.2.140 (end of 5.2)
    matvartha_prakarana::run(tp);

    // 5.3.1 - 5.3.26
    pragdishiya::run(tp);
    // 5.3.27 - 5.3.95
    pragiviya::run(tp);
    // 5.3.96 - 5.4.67
    svarthika_prakarana::run(tp);

    if tp.has_taddhita {
        try_sarvanama_pratyaya(tp);
        try_saptami_aluk_before_gha_and_tana(tp);
        try_ap_aluk_before_yat_and_matup(tp);
    }

    tp.has_taddhita
}

/// Marks a pratyaya that leaves a sarvanama a sarvanama, so that the rules for the final part of
/// a stem see it: `akac`, which is inside the word (sarvakasmE), and `qatara` and `qatama`, whose
/// words are sarvAdi by 1.1.27 (katarasmE).
fn try_sarvanama_pratyaya(tp: &mut utils::TaddhitaPrakriya) -> Option<()> {
    let i_prati = tp.i_prati;
    let p = &mut *tp.p;
    let pratyaya = p.get(i_prati + 1)?;
    let keeps = [Taddhita::akac, Taddhita::qatarac, Taddhita::qatamac]
        .iter()
        .any(|&t| pratyaya.is(t));
    if keeps && p.has(i_prati, |t| t.is_sarvanama()) {
        p.add_tag_at("1.1.27", i_prati + 1, T::Sarvanama);
    }
    Some(())
}

/// Keeps the plural saptami sup of `ap` before `yat` and `matup`.
///
/// Vartika on 6.3.18 (`apo yoniyanmatuSu`): apsavya, apsumat. (`apsuyoni` is a samasa and is in
/// `uttarapade.rs`.)
fn try_ap_aluk_before_yat_and_matup(tp: &mut utils::TaddhitaPrakriya) -> Option<()> {
    use crate::core::Rule::Varttika;

    let i_prati = tp.i_prati;
    let p = &mut *tp.p;
    let pratyaya = p.get(i_prati + 1)?;
    if !(pratyaya.is(Taddhita::yat) || pratyaya.is(Taddhita::matup))
        || !p.has(i_prati, |t| t.has_text("ap"))
    {
        return None;
    }

    p.run(Varttika("6.3.18.1"), |p| {
        let mut su = Term::from(Sup::sup);
        su.add_tags(&[T::Vibhakti, T::V7, T::Bahuvacana, T::Pada, T::Aluk]);
        p.insert_after(i_prati, su);
    });
    it_samjna::run(p, i_prati + 1).expect("ok");

    // The sup is part of the base before `yat`, so its `u` takes guna (6.4.146), which 6.1.79 then
    // changes to `av`. The bhasya rules do not see a sup that sits inside a base.
    if p.has(i_prati + 2, |t| t.is(Taddhita::yat)) {
        p.run_at("6.4.146", i_prati + 1, |t| t.set_antya("o"));
    }

    Some(())
}

/// Names of a time of day that 6.3.17 applies to (`kAlanAmnaH`).
///
/// TODO: the Kashika gives no closed list, so this one is from its examples.
const KALA_NAMES: &[&str] = &["pUrvAhRa", "aparAhRa", "sAyAhna", "prAhRa"];

/// Optionally keeps the saptami sup of a time-name before `tarap`, `tamap` (the `Gha` pratyayas)
/// or `tana` (`wyu`, `wyul`).
///
/// 6.3.17 (`Gakaalatanateshu kaalanaamnaH`): pUrvAhRetara, pUrvAhRatara, pUrvAhRetana.
///
/// Our taddhita input is a bare pratipadika, so the saptami sup is not in the input. We add it
/// here, in the sense that the base is the saptamyanta word that 4.3.24 and 5.3.55 can follow.
fn try_saptami_aluk_before_gha_and_tana(tp: &mut utils::TaddhitaPrakriya) -> Option<()> {
    let i_prati = tp.i_prati;
    let p = &mut *tp.p;

    let pratyaya = p.get(i_prati + 1)?;
    let is_gha = pratyaya.is(Taddhita::tarap) || pratyaya.is(Taddhita::tamap);
    let is_tana = pratyaya.is(Taddhita::wyu) || pratyaya.is(Taddhita::wyul);
    if !is_gha && !is_tana {
        return None;
    }

    // 4.3.23 and 4.3.24 model the `tuw` Agama of `tana` by adding `t` to the base.
    let prati = p.get(i_prati)?;
    let has_tuw = is_tana && prati.text.ends_with('t');
    let base = if has_tuw {
        &prati.text[..prati.text.len() - 1]
    } else {
        prati.text.as_str()
    };
    if !KALA_NAMES.contains(&base) {
        return None;
    }

    p.optionally("6.3.17", |rule, p| {
        let mut ni = Term::from(Sup::Ni);
        ni.add_tags(&[T::Vibhakti, T::V7, T::Pada, T::Aluk]);
        if has_tuw {
            p.set(i_prati, |t| {
                t.text.pop();
            });
        }
        p.insert_after(i_prati, ni);
        it_samjna::run(p, i_prati + 1).expect("ok");
        if has_tuw {
            p.insert_after(i_prati + 1, Term::from(Agama::tuw));
            it_samjna::run(p, i_prati + 2).expect("ok");
        }
        p.step(rule);
    });

    Some(())
}

pub fn run_for_samasas(prakriya: &mut Prakriya) {
    // 5.4.68 - 5.4.160 (end of 5.4)
    samasanta_prakarana::run(prakriya);
}

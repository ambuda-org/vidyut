//! `it_samjna`
//! ===========
//! (1.3.2 - 1.3.9)
//!
//! The most "core" prakaraṇa is the it-saṁjñā-prakaraṇa, which identifies remove different `it`
//! sounds from an upadeśa. Most derivations use this prakaraṇa at least once.
use crate::args::Sanadi as S;
use crate::args::Taddhita as D;
use crate::args::Unadi as U;
use crate::args::{Anubandha, Gana};
use crate::core::errors::*;
use crate::core::Prakriya;
use crate::core::Rule::Varttika;
use crate::core::{Morph, Tag as T, Term};
use crate::sounds::{s, Set, AC, HAL};

// Common constants. Benchmark indicates that switching to `const` has negligible or negative
// impact:
//
// lazy_static:
//     Benchmark 1: hyperfine "../target/release/create_tinantas > /dev/null"
//       Time (mean ± σ):      7.604 s ±  0.095 s    [User: 7.545 s, System: 0.021 s]
//       Range (min … max):    7.502 s …  7.793 s    10 runs
//
// const:
//     Benchmark 1: hyperfine "../target/release/create_tinantas > /dev/null"
//       Time (mean ± σ):      7.768 s ±  0.122 s    [User: 7.714 s, System: 0.021 s]
//       Range (min … max):    7.596 s …  7.984 s    10 runs
//
// The poor results for `const` are surprising to me. I'm not sure how to explain them.
//
// Update 2024-11-27 -- the difference is negligble if I bench `const` before `lazy_static`.
const TUSMA: Set = s(&["tu~", "s", "m"]);
const CU_TU: Set = s(&["cu~", "wu~"]);
const CUTU_EXCEPTION: Set = Set::from("CJWQ");
const LA_SHA_KU: Set = s(&["l", "S", "ku~"]);

fn get_adi(s: &str) -> Option<char> {
    s.as_bytes().first().map(|u| *u as char)
}

fn is_exempt_from_cutu(t: &Term) -> bool {
    // The sounds C, J, W, and Q are replaced later in the grammar. If we substitute them now,
    // those rules will become vyartha.
    if t.has_adi(CUTU_EXCEPTION) {
        true
    } else if t.is_any_unadi(&[U::Ru, U::cik, U::wan, U::qa]) {
        // unAdayo bahulam --> bahulavacanAt itsaMjYAnizeDaH
        // See Unadi-5.47 vs Unadi-1.111 for bahulam arbitrariness examples
        true
    } else {
        t.is_any_taddhita(&[
            D::jAtIyar,
            D::caraw,
            D::cuYcup,
            D::caRap,
            D::jAhac,
            D::wIwac,
        ])
    }
}

fn is_exempt_from_lakshaku(t: &Term) -> bool {
    if t.lakara.is_some() && t.has_adi('l') {
        // Keep the first "l" of the lakAras. Otherwise, rule 3.4.77 will become vyartha.
        true
    } else if t.is_unadi()
        && t.is_any_unadi(&[
            U::kan,
            U::Ka,
            U::SvaR,
            U::Sun,
            U::ga,
            U::gan,
            U::gaR,
            U::gak,
            U::karan,
            U::lak,
        ])
    {
        true
    } else {
        t.is(S::kAmyac)
    }
}

fn is_exempt_from_vibhaktau(t: &Term) -> bool {
    t.is(D::at) && t.is_taddhita()
}

fn get_aupadeshika(t: &Term) -> Result<&str> {
    match &t.u {
        Some(s) => Ok(s),
        None => {
            if let Some(la) = t.lakara {
                Ok(la.aupadeshika())
            } else {
                match t.morph {
                    Morph::Aadesha(val) => Ok(val.aupadeshika()),
                    Morph::Agama(val) => Ok(val.aupadeshika()),
                    Morph::Krt(val) => Ok(val.aupadeshika()),
                    Morph::Sanadi(val) => Ok(val.aupadeshika()),
                    Morph::Stri(val) => Ok(val.aupadeshika()),
                    Morph::Sup(val) => Ok(val.aupadeshika()),
                    Morph::Taddhita(val) => Ok(val.aupadeshika()),
                    Morph::Unadi(val) => Ok(val.as_str()),
                    Morph::Upasarga(val) => Ok(val.aupadeshika()),
                    Morph::Vikarana(val) => Ok(val.aupadeshika()),
                    _ => Err(Error::invalid_aupadeshika(&t.text)),
                }
            }
        }
    }
}

/// Runs rules that identify and remove it letters from the term at index `i`.
///
/// (1.3.2 - 1.3.9)
pub fn run(p: &mut Prakriya, i_term: usize) -> Result<()> {
    let t = match p.get(i_term) {
        Some(t) => t,
        None => return Ok(()),
    };

    // Ignore empty terms if they were deleted by luk, etc.
    if t.is_empty() && t.has_tag(T::Luk) {
        return Ok(());
    }

    if t.is_dhatu()
        && t.has_gana(Gana::Kandvadi)
        && (t.has_antya('s') || t.has_antya('w') || t.has_antya('j'))
    {
        return Ok(());
    }

    // Dhatu adesha's like "ad\\a" --> "jagD" don't need it_samjna rocessing
    if t.is_dhatu() && t.has_text_in(&["jagD"]) {
        return Ok(());
    }

    // All it sounds are removed at once by 1.3.9 "tasya lopaH". Before then, keep the text in the
    // term unchanged. Instead, mutate a new temporary string and copy it over as part of 1.3.9.
    let mut changed = false;
    let mut i_start = 0;
    let mut i_end = t.text.len();

    // Varttika: `i~r` is its own it.
    let mut irit = false;
    if p.has(i_term, |t| t.has_suffix_in(&["i~r", "i~^r", "i~\\r"])) {
        let ir_slice = t.text.rfind('i').expect("present");
        i_end = ir_slice;

        p.run_at(Varttika("1.3.3.1"), i_term, |t| {
            let suffix = &t.text[ir_slice..];
            if suffix == "i~^r" {
                t.add_tags(&[T::irit, T::svaritet]);
            } else if suffix == "i~\\r" {
                t.add_tags(&[T::irit, T::anudattet]);
            } else {
                t.add_tag(T::irit);
            }
        });

        irit = true;
        changed = true;
    }

    // Rule 1.3.2 ("upadeśe janunāsika iṭ").
    let mut is_yu_vu = false;
    if let Some(t) = p.get_mut(i_term) {
        // If the text contains `yu~` or `vu~`, skip lopa of nasal vowels so that rule 7.1.1
        // (yuvoranAkau) can apply.
        is_yu_vu = t.is_pratyaya() && (t.text.contains("yu~") || t.text.contains("vu~"));
        if !is_yu_vu {
            let mut should_mark_rule = false;

            let upadesha = &get_aupadeshika(t)?[..i_end];
            for i in 0..upadesha.len() {
                let upadesha = &get_aupadeshika(t)?[..i_end];
                let bytes = upadesha.as_bytes();
                let c = *bytes.get(i).expect("present") as char;

                if !AC.contains(c) {
                    continue;
                }

                let next = match bytes.get(i + 1) {
                    Some(b) => *b,
                    None => continue,
                };

                if next == b'~' {
                    should_mark_rule = true;
                    let maybe_tag = match bytes.get(i + 2) {
                        Some(b'^') => Some(T::svaritet),
                        Some(b'\\') => Some(T::anudattet),
                        _ => None,
                    };

                    t.add_tag(T::parse_it(c)?);
                    if let Some(tag) = maybe_tag {
                        t.add_tag(tag);
                    };
                } else if next == b'\\' {
                    t.add_tag(T::Anudatta);
                } else if next == b'^' {
                    t.add_tag(T::Svarita);
                }
            }

            if should_mark_rule {
                p.run_at("1.3.2", i_term, |_| {});
                changed = true;
            }
        }
    }

    if let Some(t) = p.get(i_term) {
        let antya = match t.antya() {
            Some(x) => x,
            None => return Err(Error::invalid_aupadeshika(&t.text)),
        };

        if HAL.contains(antya) && !irit {
            let vibhaktau_tusmah = t.is_vibhakti() && TUSMA.contains(antya);

            // Not sure how this is supposed to work:
            //
            // - 5.3.12 introduces at-pratyaya (kim + at --> kva).
            // - 5.3.1 (prAg diSo viBaktiH) includes 5.3.12 as part of its adhikara.
            // - So, these pratyayas are in scope for 1.3.4. Example: dAnIm-pratyaya (5.3.18) for
            //   idAnIm.
            // - But, at-pratyaya *should* have its final t deleted.
            //
            // For now, hard-code an exception.
            if vibhaktau_tusmah && !is_exempt_from_vibhaktau(t) {
                p.step("1.3.4");
            } else {
                p.add_tag_at("1.3.3", i_term, T::parse_it(antya)?);
                changed = true;
                i_end -= 1;
            }
        }
    }

    if let Some(t) = p.get(i_term) {
        let aupadeshika = get_aupadeshika(t)?;
        let adi = match get_adi(aupadeshika) {
            Some(x) => x,
            None => return Err(Error::invalid_aupadeshika(aupadeshika)),
        };

        if t.is_pratyaya() {
            if adi == 'z' {
                p.add_tag_at("1.3.6", i_term, T::parse_it(adi)?);
                changed = true;
                i_start += 1;
            } else if CU_TU.contains(adi) && !is_exempt_from_cutu(t) {
                p.add_tag_at("1.3.7", i_term, T::parse_it(adi)?);
                changed = true;
                i_start += 1;
            } else if !t.is_taddhita() && t.has_adi(LA_SHA_KU) && !is_exempt_from_lakshaku(t) {
                p.add_tag_at("1.3.8", i_term, T::parse_it(adi)?);
                changed = true;
                i_start += 1;
            }
        } else if !t.is_agama() {
            // Apply 1.3.5 only for non-pratyayas. This way, we avoid including qu-pratyaya, etc.
            // Also skip agamas, whose initial `wu` (as in `wu~k`) is the augment itself.
            for (it, tag) in [("Yi", T::YIt), ("wu", T::wvit), ("qu", T::qvit)] {
                if aupadeshika.strip_prefix(it).is_some() {
                    p.add_tag_at("1.3.5", i_term, tag);
                    changed = true;
                    i_start += it.len();
                    break;
                }
            }
        }
    }

    if changed {
        p.run_at("1.3.9", i_term, |t| {
            // Remove it-samjnas, excluding nasal vowels.
            t.text.truncate(i_end);
            t.text.drain(..i_start);

            // Remove accents.
            t.text.retain(|c| c != '\\' && c != '^');

            // Remove nasal vowels.
            if !is_yu_vu {
                while let Some(i_nasal) = t.text.find('~') {
                    if i_nasal > 0 {
                        t.text.drain(i_nasal - 1..i_nasal + 1);
                    }
                }
            }

            // TODO: justify this change.
            if t.has_tag(T::zit) && t.has_adi('w') {
                t.set_adi("t");
            }
            // Note: it_samjna processing should not be changing Dhatu's sthanivat
            //       for eg. if an adesh changes the dhatu ("ad"->"Gasx~" by 2.4.40)
            if !t.is_dhatu() {
                t.maybe_save_sthanivat();
            }
        });
    } else {
        // Remove accents. This should happen even if `changed` is false.
        p.set(i_term, |t| t.text.retain(|c| c != '\\' && c != '^'));
    }

    Ok(())
}

/// Helper function for public APIs that return anubandhas set on a dhatu, krt, etc.
pub(crate) fn drshya_for_term(term: &Term) -> (usize, usize) {
    let text = get_aupadeshika(term).expect("ok");

    let mut start = 0;
    let mut end = text.len();
    let adi = text.chars().next().expect("present");
    let antya = text.chars().last().expect("present");

    if term.is_dhatu() {
        if term.has_prefix_in(&["Yi", "wu", "qu"]) {
            // 1.3.5
            start += 2;
        }
    } else if term.is_pratyaya() {
        if adi == 'z' {
            // 1.3.6
            start += 1;
        } else if CU_TU.contains(adi) && !is_exempt_from_cutu(term) {
            // 1.3.7
            start += 1;
        } else if !term.is_taddhita() && LA_SHA_KU.contains(adi) && !is_exempt_from_lakshaku(term) {
            // 1.3.8
            start += 1;
        }
    }

    // 1.3.3
    if HAL.contains(antya) {
        if TUSMA.contains(antya) && term.is_vibhakti() && !is_exempt_from_vibhaktau(term) {
            // 1.3.4
        } else {
            end -= 1;
        }
    }

    // 1.3.2
    let slice = &text[start..end];
    if !matches!(slice, "yu~" | "vu~") {
        if slice.chars().nth(1) == Some('~') {
            start += 2;
        }

        if slice.ends_with("~\\") || slice.ends_with("~^") {
            // Vowel + anunasika + svara = 3 chars
            end -= 3;
        } else if slice.ends_with('~') {
            end -= 2;
        }
    }

    (start, end)
}

/// Helper function for public APIs that return anubandhas set on a dhatu, krt, etc.
pub(crate) fn anubandhas_for_term(term: Term) -> Vec<Anubandha> {
    let mut ret = Vec::new();

    let text = get_aupadeshika(&term).expect("verified OK with exhaustive unit tests.");
    let (i_start, i_end) = drshya_for_term(&term);
    let start = &text[..i_start];
    let end = &text[i_end..];

    if !start.is_empty() {
        if term.is_dhatu() && start.len() >= 2 {
            // 1.3.5
            match &start[..2] {
                "Yi" => ret.push(Anubandha::YIt),
                "wu" => ret.push(Anubandha::wvit),
                "qu" => ret.push(Anubandha::qvit),
                _ => (),
            };

            if start.ends_with('~') {
                // 1.3.2
                let ac = start.chars().nth_back(1).expect("present");
                ret.push(ac.try_into().expect("TODO verify"))
            }
        } else if term.is_pratyaya() {
            let adi = start.chars().next().expect("present");
            if adi == 'z' {
                // 1.3.6
                ret.push(Anubandha::zit);
            } else if CU_TU.contains(adi) && !is_exempt_from_cutu(&term) {
                // 1.3.7
                ret.push(adi.try_into().expect("in CU_TU"));
            } else if !term.is_taddhita()
                && LA_SHA_KU.contains(adi)
                && !is_exempt_from_lakshaku(&term)
            {
                // 1.3.8
                ret.push(adi.try_into().expect("in LA_SHA_KU"));
            }
        }
    }

    if !end.is_empty() {
        if term.has_suffix_in(&["i~r", "i~^r", "i~\\r"]) {
            // 1.3.3.1
            ret.push(Anubandha::irit);
        } else {
            let antya = end.chars().next_back().expect("not empty");

            if end.chars().nth(1) == Some('~') {
                // 1.3.2
                let ac = end.chars().next().expect("present");
                ret.push(ac.try_into().expect("TODO verify"))
            }

            if HAL.contains(antya) {
                ret.push(antya.try_into().expect("in HAL"));
            }
        }
    }

    ret
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::{Agama, BaseKrt, Krt, Sanadi, Stri, Sup, Taddhita, Vikarana};
    use crate::core::Term;

    /// Checks that this term passes various functions without panicking.
    fn check_all(t: Term) -> Term {
        // Term --> anubandha list
        _ = anubandhas_for_term(t.clone());

        // Term --> raw text
        _ = drshya_for_term(&t);

        // Derivation with term
        let mut p = Prakriya::new();
        p.push(t);
        match run(&mut p, 0) {
            Ok(_) => (),
            Err(e) => {
                assert!(false, "{e:?}");
            }
        }
        p.get(0).expect("test").clone()
    }

    #[test]
    fn missing_upadesha() {
        let mut p = Prakriya::new();
        p.push(Term::make_text("buD"));
        assert!(run(&mut p, 0).is_err());
    }

    #[test]
    fn test_common() {
        let tests = [
            ("i", "i", vec![]),
            ("df\\Si~r", "dfS", vec![T::irit, T::Anudatta]),
            ("ga\\mx~", "gam", vec![T::xdit]),
            ("vftu~\\", "vft", vec![T::udit, T::anudattet]),
            ("qukfY", "kf", vec![T::qvit, T::Yit]),
            (
                "qupa\\ca~^z",
                "pac",
                vec![T::qvit, T::Anudatta, T::adit, T::svaritet, T::zit],
            ),
            (
                "qula\\Ba~\\z",
                "laB",
                vec![T::qvit, T::Anudatta, T::adit, T::anudattet, T::zit],
            ),
        ];

        for (raw, expected, tags) in tests {
            let t = check_all(Term::make_upadesha(raw));
            assert_eq!(expected, t.text);
            assert!(t.has_all_tags(&tags));
        }
    }

    #[test]
    fn test_vibhakti() {
        let tests = [
            ("su~", "s", vec![T::udit]),
            ("tip", "ti", vec![T::pit]),
            ("t", "t", vec![]),
            ("n", "n", vec![]),
            ("mas", "mas", vec![]),
            ("AtAm", "AtAm", vec![]),
        ];

        for (raw, expected, tags) in tests {
            let mut start = Term::make_upadesha(raw);
            start.add_tag(T::Vibhakti);
            let t = check_all(start);

            assert_eq!(expected, t.text);
            assert!(t.has_all_tags(&tags));
        }
    }

    #[test]
    fn test_pratyaya() {
        use crate::args::Lakara;

        let tests = [
            ("kta", "ta", vec![T::Pratyaya, T::kit]),
            ("Sap", "a", vec![T::Pratyaya, T::Sit, T::pit]),
            ("Ric", "i", vec![T::Pratyaya, T::Rit, T::cit]),
            ("la~w", "l", vec![T::Pratyaya, T::adit, T::wit]),
        ];
        for (raw, expected, tags) in tests {
            let mut start = Term::make_upadesha(raw);
            start.add_tag(T::Pratyaya);
            if raw == "la~w" {
                start.lakara = Some(Lakara::Lat)
            }

            let t = check_all(start);
            assert_eq!(expected, t.text);
            assert!(t.has_all_tags(&tags), "Missing one or more of `{tags:?}`");
        }
    }

    #[test]
    fn agamas() {
        for agama in Agama::iter() {
            check_all(agama.into());
        }
    }

    #[test]
    fn krt_pratyayas() {
        for krt in BaseKrt::iter() {
            let t = Krt::Base(krt).to_term();
            check_all(t);
        }
    }

    #[test]
    fn taddhita_pratyayas() {
        for taddhita in Taddhita::iter() {
            check_all(taddhita.into());
        }
    }

    #[test]
    fn sanadi_pratyayas() {
        for sanadi in Sanadi::iter() {
            check_all(sanadi.into());
        }
    }

    #[test]
    fn sup_pratyayas() {
        for s in Sup::iter() {
            check_all(s.into());
        }
    }

    #[test]
    fn stri_pratyayas() {
        for stri in Stri::iter() {
            check_all(stri.into());
        }
    }

    #[test]
    fn vikarana_pratyayas() {
        for vikarana in Vikarana::iter() {
            check_all(vikarana.into());
        }
    }
}

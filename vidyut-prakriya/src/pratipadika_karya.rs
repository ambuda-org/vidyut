use crate::args::{BasicPratipadika, Krdanta, Stri, Taddhita as D, Upasarga};
use crate::core::operators as op;
use crate::core::Prakriya;
use crate::core::Rule::Varttika;
use crate::core::{Morph, PrakriyaTag as PT, Tag as T, Term};
use crate::Error;
use crate::{ashtadhyayi, sounds as al};

/// FOO
pub fn add_basic(p: &mut Prakriya, basic: &BasicPratipadika) {
    let mut base = match basic.text.0.parse::<Upasarga>() {
        Ok(u) => u.into(),
        _ => Term::make_pratipadika(&basic.text.0),
    };

    // HACK: old implemenation of `Pratipadika` has these tags, so keep them here for consistency
    // for now.
    if basic.is_nyap {
        base.add_tags(&[T::Stri, T::StriNyap]);
    }
    if basic.is_avyaya {
        base.add_tags(&[T::Avyaya]);
    }
    p.push(base);

    // HACK: Add a dummy pratyaya so rules pass.
    // TODO: see if we can delete `is_nyap`.
    if basic.is_nyap {
        let last = p.terms().last();
        let stri = if let Some(t) = last {
            match t.antya() {
                Some('I') => Stri::NIp,
                Some('U') => Stri::UN,
                _ => Stri::wAp,
            }
        } else {
            Stri::wAp
        };
        let mut nyap = Term::make_upadesha(stri.as_str());
        nyap.add_tags(&[T::Pratyaya, T::StriNyap, T::Stri]);
        nyap.set_text("");
        nyap.morph = Morph::Stri(stri);
        p.push(nyap);
    }
}

/// Derives the krdanta and adds it to `p0` as a pratipadika.
///
/// Returns `None` if the krdanta does not derive (for example, `yat` after a consonant-final
/// dhatu), so that the caller can abort instead of crashing.
pub fn add_krdanta(p0: &mut Prakriya, p1: &Box<Krdanta>) -> Option<()> {
    let result = match ashtadhyayi::derive_krdanta(p0.clone(), p1) {
        Ok(result) => result,
        Err(Error::Abort(choices)) => {
            // Hand back the choices that this path made, so that the caller can try the other
            // path (for example, parasmaipada for `Satf` after atmanepada fails).
            p0.rule_choices = choices;
            return None;
        }
        Err(_) => return None,
    };
    // If the caller is retrying a path that was chosen inside the krdanta (see above), keep the
    // krdanta's choices that the caller forced, so that the path stays consistent with the
    // caller's own choices. Other choices of the krdanta are not explored.
    if !p0.config.rule_choices.is_empty() {
        let n = p0.rule_choices.len();
        let forced = p0.config.rule_choices.clone();
        let kept: Vec<_> = result
            .rule_choices()
            .iter()
            .enumerate()
            .filter(|(i, c)| *i < n || forced.iter().any(|f| f.rule == c.rule))
            .map(|(_, c)| c.clone())
            .collect();
        p0.rule_choices = kept;
    }
    p0.push(Term::make_pratipadika(result.text().as_str()));
    p0.history_extend(result.history());
    p0.debug("=== Use derived Krdanta as Pratipadika (prakriya merge) ----");
    Some(())
}

/// Runs rurles specific to napumsaka-pratipadikas.
pub fn run_napumsaka_rules(p: &mut Prakriya) -> Option<()> {
    if p.has_tag(PT::Napumsaka) {
        let i_last_not_empty = p.find_last_where(|t| !t.is_empty() && !t.is_sup())?;
        // An avyayibhava marks all of its members as avyaya (2.4.17), but its last member is
        // still shortened (aDinadi). Other avyayas are not.
        let is_avyayibhava = p.is_avyayibhava();
        let t = p.get_if(i_last_not_empty, |t| is_avyayibhava || !t.is_avyaya())?;
        let sub = al::to_hrasva(t.antya()?)?;
        if !t.has_antya(sub) {
            p.run_at("1.2.47", i_last_not_empty, |t| {
                t.set_antya_char(sub);
                t.add_tag(T::FlagHrasvaNapumsaka);
            });
        }
    }
    None
}

/// Runs 1.2.48 *gostriyor upasarjanasya* for a bahuvrihi, whose members are all upasarjana.
///
/// The rule shortens a final `go` or a final feminine vowel (citragu, bahukumAri, ...).
///
/// A final `go` is shortened before the samasanta rules so that a samasanta pratyaya sees the
/// shortened ending. A final feminine vowel is shortened after them (`after_samasanta`): if a
/// samasanta pratyaya such as `kap` ends the samasa, the samasa no longer ends in a feminine
/// affix, and the rule does not apply (bahukumArIka).
pub fn run_gostriyor_upasarjanasya(p: &mut Prakriya, after_samasanta: bool) -> Option<()> {
    if !p.has_tag(PT::Bahuvrihi) {
        return None;
    }
    let i_last = p.find_last_where(|t| !t.is_empty() && !t.is_sup())?;
    let t = p.get(i_last)?;
    let is_go = !after_samasanta && t.has_text("go");
    let is_stri = after_samasanta
        && (t.has_tag(T::StriNyap) || t.is_nyap_pratyaya())
        && (t.has_antya('A') || t.has_antya('I') || t.has_antya('U'));
    // 1.2.48.1: the strI pratyaya after `Iyasun` (bahuSreyasI, bahujyAyasI) is not shortened.
    // A strI pratyaya is its own term, so the `Iyasun` is the non-empty term before it.
    let is_after_iyasun = is_stri
        && t.is_nyap_pratyaya()
        && p.prev_not_empty(i_last)
            .is_some_and(|i| p.has(i, |t| t.is(D::Iyasun)));
    if is_after_iyasun {
        p.step(Varttika("1.2.48.1"));
    } else if is_go || is_stri {
        let sub = al::to_hrasva(t.antya()?)?;
        p.run_at("1.2.48", i_last, op::antya_char(&sub));
    }
    None
}

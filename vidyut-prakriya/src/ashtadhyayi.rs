/*!
The rules of the Ashtadhyayi.


# About the sutrapatha

The sutrapatha is the core of Paniniya-vyakarana and defines the grammar itself. It consists of
around 4000 formal rules that generate valid Sanskrit expressions if applied with the various
secondary texts of the Paninian school (i.e. the Unadipatha, the Ganapatha, the Dhatupatha, and the
Linganushasanam).

The rules of the sutrapatha enable and disable each other in various complex patterns. Most
commonly, two rules have an utsarga-apavAda relation, where an exception (apavAda) takes priority
over a general principle (utsarga). The sutrapatha uses various other conflict resolution
mechanisms as well. Most notably, the bulk of the tripAdi (8.2 - 8.4) uses an imperative control
flow, meaning that an earlier rule takes priority over a later one.


# About this code

To manage some of the complexity of the sutrapatha, we have tried to group rules according to their
logical function: defining lakaras, adding pratyayas, etc. This is not always possible due to the
inherent complexities of the text. For that reason, we strongly recommend navigating the rules of
the sutrapatha by grepping over our code.
*/
use crate::angasya;
use crate::ardhadhatuka;
use crate::args::{
    Artha, BasicPratipadika, Dhatu, Krdanta, Krt, Lakara, LetStem, Pada, Pratipadika, Prayoga,
    Samasa, Sanadi, Subanta, Sup, Taddhitanta, Tinanta, Upasarga,
};
use crate::args::{BaseKrt, Linga, Stryanta, Vacana, Vibhakti};
use crate::atidesha;
use crate::atmanepada;
use crate::caching::{calculate_hash, Cache};
use crate::core::errors::*;
use crate::core::prakriya_stack::PrakriyaStack;
use crate::core::{Morph, Prakriya, PrakriyaTag as PT, Stage, Tag, Term};
use crate::dhatu_karya;
use crate::dvitva;
use crate::it_agama;
use crate::krt;
use crate::la_karya;
use crate::linganushasanam;
use crate::misc;
use crate::pratipadika_karya;
use crate::samasa;
use crate::samjna;
use crate::samprasarana;
use crate::sanadi;
use crate::sounds::IK;
use crate::stritva;
use crate::sup_karya;
use crate::svara;
use crate::taddhita;
use crate::tin_pratyaya;
use crate::tripadi;
use crate::uttarapade;
use crate::vikarana;
use crate::{ac_sandhi, pada_8_1};
use core::cell::RefCell;

/// Enough to hold a term changed by up to 4 optional rules (2^4 = 16), plus an extra 2x seems to
/// help.
const CACHE_SIZE: usize = 32;

#[derive(Copy, Clone, Debug, Hash)]
struct MainArgs {
    lakara: Option<Lakara>,
    is_ardhadhatuka: bool,
    needs_dhatu_pada: bool,
    skip_at_agama: bool,
    /// If set, the derivation builds a base (kṛdanta, taddhitānta) that another derivation will
    /// use, so it stops before the rules that apply only to a finished pada.
    is_base: bool,
    /// If set, the derivation leaves sandhi to whichever derivation uses the result, so that
    /// rules triggered by a later pratyaya still see the terms as they were before sandhi.
    defer_sandhi: bool,
}

impl Default for MainArgs {
    fn default() -> Self {
        MainArgs {
            lakara: None,
            is_ardhadhatuka: false,
            needs_dhatu_pada: true,
            skip_at_agama: false,
            is_base: false,
            defer_sandhi: false,
        }
    }
}

impl MainArgs {
    fn dhatu_args(dhatu: &Dhatu, is_ardhadhatuka: bool, future_lakara: Option<Lakara>) -> Self {
        MainArgs {
            lakara: match dhatu.aupadeshika() {
                // Zero out the lakara for most dhatus to increase the cache hit rate.
                Some(s) => {
                    if s == "aja~" || matches!(future_lakara, Some(Lakara::Lun)) {
                        future_lakara
                    } else {
                        None
                    }
                }
                None => future_lakara,
            },
            is_ardhadhatuka,
            needs_dhatu_pada: true,
            skip_at_agama: false,
            is_base: false,
            defer_sandhi: false,
        }
    }
}

#[derive(Debug)]
enum CachedPrakriya {
    Good(Prakriya),
    Fail(Prakriya),
}

// Returns whether this prakriya and its args trigger the `saMscaNoH` condition, which affects
// various dhatu substitutions.
fn is_sani_or_cani(p: &mut Prakriya, dhatu: Option<&Dhatu>, is_lun: bool) -> bool {
    use crate::args::Sanadi;

    // Check if the following pratyaya will be san or can, for 2.4.51 (णौ च सँश्चङोः)
    let is_sani = match dhatu {
        Some(Dhatu::Mula(d)) => d.sanadi().iter().any(|s| *s == Sanadi::san),
        Some(Dhatu::Nama(d)) => d.other_sanadi().iter().any(|s| *s == Sanadi::san),
        None => false,
    };
    let is_cani = is_lun && p.terms().last().is_some_and(|t| t.is_ni_pratyaya());

    is_sani || is_cani
}

/// Adds a dhatu to the prakriya and runs basic follow-up tasks, such as:
///
/// - adding upasargas
/// - replacing initial `R` and `z`  with `n` and `s`, respectively.
/// - recording and removing any it-samjnas
/// - adding any necessary *sanādi pratyaya*s.
///
/// Notes:
/// - `future_lakara` is the lakara we anticipate adding to the dhatu. This is mainly for 2.4.51
///   (adhi + i + i --> adhi + A + i)
fn prepare_dhatu(p: &mut Prakriya, dhatu: &Dhatu, args: MainArgs) -> Result<()> {
    use CachedPrakriya as CP;

    thread_local! {
        static CACHE: RefCell<Cache<(u64, u64, u64), CachedPrakriya>> = RefCell::new(Cache::new(CACHE_SIZE));
    }

    let mut cache_hit = false;
    let mut cache_ret = Ok(());
    let cache_key = (
        calculate_hash(p),
        calculate_hash(dhatu),
        calculate_hash(&args),
    );
    CACHE.with_borrow_mut(|cache| {
        if let Some(val) = cache.read(&cache_key) {
            match val {
                CP::Good(val) => *p = val.clone(),
                CP::Fail(val) => {
                    *p = val.clone();
                    cache_ret = Err(Error::Abort(p.rule_choices().to_vec()));
                }
            }
            cache_hit = true;
        }
    });

    if cache_hit {
        cache_ret
    } else {
        let ret = prepare_dhatu_inner(p, dhatu, args);
        let payload = match ret {
            Ok(()) => CP::Good(p.clone()),
            Err(_) => CP::Fail(p.clone()),
        };
        CACHE.with_borrow_mut(|cache| cache.write(cache_key, payload));
        ret
    }
}

/// Like `prepare_dhatu` but without the cache logic.
fn prepare_dhatu_inner(p: &mut Prakriya, dhatu: &Dhatu, args: MainArgs) -> Result<()> {
    let is_ardhadhatuka = args.is_ardhadhatuka;
    p.debug("== Begin: Prepare Dhatu ==");
    let orig_stage = p.stage;
    p.stage = Stage::DhatuPrep;
    match dhatu {
        Dhatu::Mula(m) => {
            dhatu_karya::run(p, m)?;
        }
        Dhatu::Nama(n) => {
            dhatu_karya::try_add_prefixes(p, n.prefixes(), |i| dhatu.gati_kind(i))?;
            sanadi::try_create_namadhatu(p, n);
            if !p.terms().last().is_some_and(|t| t.is_dhatu()) {
                p.stage = Stage::Error;
                return Err(Error::Abort(p.rule_choices().to_vec()));
            }
        }
    }

    sanadi::try_add_required(p, is_ardhadhatuka, dhatu.sanadi().first().copied());
    if p.terms().last().expect("ok").is_pratyaya() {
        samjna::run(p);
        run_prepare_dhatu_rules(p, Some(dhatu), args);
    }

    if matches!(dhatu, Dhatu::Mula(_)) {
        for s in dhatu.sanadi() {
            sanadi::try_add_optional(p, *s)?;
            samjna::run(p);

            if args.needs_dhatu_pada {
                // HACK: reset padas for next sanadi.
                p.remove_tag(PT::Parasmaipada);
                p.remove_tag(PT::Atmanepada);
                atmanepada::run(p);
            }

            run_prepare_dhatu_rules(p, Some(dhatu), args);
        }
    }

    // The `dhatu + Ric` pair is complete. Later passes of the anga rules must not apply its own
    // rules to it again (7.2.116 for `jYap + Ric`), so we seal it. We seal the pair only, not the
    // sanadi pratyayas that follow it: rules such as 7.4.54 still change those after this point.
    //
    // An Agama such as `pu~k` can sit between a mit dhatu and the Ric (kza + pu~k + Ric), and 6.4.92
    // shortens the dhatu, so a mit dhatu is sealed too. We do not seal other dhatus before an
    // Agama: later rules change them (7.4.5 for `sTA + pu~k + Ric`).
    if let Some(i_ni) = p.find_first_where(|t| t.is_ni_pratyaya()) {
        let i_dhatu = p
            .find_prev_where(i_ni, |t| !t.is_empty() && !t.is_agama())
            .filter(|i| p.has(*i, |t| t.has_tag(Tag::mit)));
        if let Some(start) = i_dhatu.or(i_ni.checked_sub(1)) {
            p.seal_stem_range(start, i_ni + 1);
        }
    }
    p.debug("== End: Prepare Dhatu  ==");
    p.stage = orig_stage;
    // Dhatu prep stage: complete
    Ok(())
}

/// Adds the basic terms necessary to create a *kṛdanta*.
fn prepare_krdanta(p: &mut Prakriya, args: &Krdanta) -> Result<()> {
    // If defined, set the meaning condition that this prakriya must follow.
    if let Some(artha) = args.artha() {
        p.set_artha(Artha::Krt(artha));
    }

    if let Some(upapada) = args.upapada() {
        prepare_pratipadika(p, upapada.pratipadika())?;

        let mut su = Term::make_text("");
        su.add_tags(&[Tag::Pratyaya, Tag::Vibhakti, Tag::Sup]);
        // Record the vibhakti so that krt rules can check it (e.g. 3.2.97 saptamyAM janerqaH).
        su.add_tag(upapada.vibhakti().as_tag());
        p.push(su);
        samjna::run(p);
    }

    let krt = args.krt();
    {
        let mut main_args = MainArgs::dhatu_args(args.dhatu(), krt.is_ardhadhatuka(), None);

        // Disable the pada check for two reasons:
        //
        // 1. Enabling it generates 2x as many nijanta dhatus (one parasmaipada and one
        //    atmanepada), which doubles our runtime for nijanta krdantas.
        //
        // 2. We run this check again in `add_lakara_and_decide_pada`.
        main_args.needs_dhatu_pada = false;
        let prayoga = args.prayoga().unwrap_or(Prayoga::Kartari);
        p.add_tag(prayoga.as_tag());
        prepare_dhatu(p, args.dhatu(), main_args)?;
    }

    if let Some(la) = args.lakara() {
        // `kvasu` replaces a parasmaipada lakara (1.4.99) and `kAnac` replaces an atmanepada one
        // (1.4.100). Set the pada first so that an ubhayapada dhatu such as `zwu\Y` does not
        // fork on 1.3.72 and 1.3.78 into two prakriyas that give the same result.
        if !p.has_tag_in(&[PT::Parasmaipada, PT::Atmanepada]) {
            match args.krt() {
                Krt::Base(BaseKrt::kvasu) => p.add_tag(PT::Parasmaipada),
                Krt::Base(BaseKrt::kAnac) => p.add_tag(PT::Atmanepada),
                // `Satf` replaces a parasmaipada lakara, so an ubhayapada dhatu must not fork into
                // atmanepada. (In the karmani, `Satf` gives no forms.)
                Krt::Base(BaseKrt::Satf)
                    if args.prayoga().unwrap_or(Prayoga::Kartari) == Prayoga::Kartari =>
                {
                    p.add_tag(PT::Parasmaipada)
                }
                _ => {}
            }
        }
        add_lakara_and_decide_pada(p, la);
    }

    let added = match args.krt() {
        Krt::Unadi(unadi) => krt::unadipatha::run(p, unadi),
        Krt::Base(base) => krt::basic::run(p, base),
    };

    if !added {
        return Err(Error::Abort(p.rule_choices().to_vec()));
    }

    if args.upapada().is_some() {
        let i_last = p.terms().len() - 1;
        p.add_tag_at("2.2.19", i_last, Tag::Samasa)
    }

    linganushasanam::run(p);
    samjna::run_prepare_krdanta(p);

    Ok(())
}

pub(crate) fn prepare_pratipadika(p: &mut Prakriya, pratipadika: &Pratipadika) -> Result<()> {
    use CachedPrakriya as CP;

    thread_local! {
        static CACHE: RefCell<Cache<(u64, u64), CachedPrakriya>> = RefCell::new(Cache::new(CACHE_SIZE));
    }

    // Read cache
    let mut cache_hit = false;
    let mut cache_ret = Ok(());
    let cache_key = (calculate_hash(p), calculate_hash(pratipadika));
    CACHE.with_borrow_mut(|cache| {
        if let Some(payload) = cache.read(&cache_key) {
            match payload {
                CP::Good(val) => *p = val.clone(),
                CP::Fail(val) => {
                    *p = val.clone();
                    cache_ret = Err(Error::Abort(p.rule_choices().to_vec()));
                }
            }
            cache_hit = true;
        }
    });

    if cache_hit {
        cache_ret
    } else {
        let ret = prepare_pratipadika_inner(p, pratipadika);
        let payload = match ret {
            Ok(()) => CP::Good(p.clone()),
            Err(_) => CP::Fail(p.clone()),
        };
        CACHE.with_borrow_mut(|cache| cache.write(cache_key, payload));
        ret
    }
}

fn prepare_pratipadika_inner(p: &mut Prakriya, pratipadika: &Pratipadika) -> Result<()> {
    // A krdanta or taddhitanta is a fragment of its own, so mark where it starts and ends.
    let is_fragment = matches!(
        pratipadika,
        Pratipadika::Krdanta(_) | Pratipadika::Taddhitanta(_)
    );
    if is_fragment {
        p.mark_fragment_break();
    }
    match pratipadika {
        Pratipadika::Krdanta(k) if k.require().is_some() => {
            // Log the steps if this prakriya does, so that the base's derivation can be shown.
            let mut stack = PrakriyaStack::new(p.log_steps(), false, false, false, vec![]);
            stack.find_all(|p| derive_krdanta_base(p, k, false));
            use_pinned_base(p, stack, k.require().map(|s| s.as_str()), "Krdanta")?;
        }
        Pratipadika::Taddhitanta(t) if t.require().is_some() => {
            let mut stack = PrakriyaStack::new(p.log_steps(), false, false, false, vec![]);
            stack.find_all(|p| derive_taddhitanta_base(p, t, false));
            use_pinned_base(
                p,
                stack,
                t.require().as_ref().map(|s| s.as_str()),
                "Taddhitanta",
            )?;
        }
        Pratipadika::Stryanta(s) if s.require().is_some() => {
            let mut stack = PrakriyaStack::new(p.log_steps(), false, false, false, vec![]);
            stack.find_all(|mut p| prepare_stri(&mut p, s).map(|_| p));
            use_pinned_base(
                p,
                stack,
                s.require().as_ref().map(|s| s.as_str()),
                "Stryanta",
            )?;
        }
        Pratipadika::Basic(basic) => pratipadika_karya::add_basic(p, basic),
        Pratipadika::Krdanta(krdanta) => derive_base_in_isolation(p, |sub| {
            prepare_krdanta(sub, krdanta)?;
            run_base_rules(sub, krdanta_main_args(sub, true, true));
            Ok(())
        })?,
        Pratipadika::Taddhitanta(taddhitanta) => derive_base_in_isolation(p, |sub| {
            prepare_taddhitanta(sub, taddhitanta)?;
            run_base_rules(
                sub,
                MainArgs {
                    is_base: true,
                    defer_sandhi: true,
                    ..MainArgs::default()
                },
            );
            Ok(())
        })?,
        Pratipadika::Samasa(samasa) => {
            derive_base_in_isolation(p, |sub| {
                use crate::args::SamasaType;
                prepare_samasa(sub, samasa)?;
                if samasa.samasa_type() == SamasaType::Avyayibhava {
                    samjna::run(sub);
                    samasa::run_avyaya_sup_lopa(sub);
                    // 2.4.17 makes the samasa neuter only now.
                    pratipadika_karya::run_napumsaka_rules(sub);
                }
                samjna::try_decide_pratipadika(sub);
                run_main_rules(
                    sub,
                    None,
                    MainArgs {
                        is_base: true,
                        defer_sandhi: true,
                        ..MainArgs::default()
                    },
                );
                Ok(())
            })?;
            p.mark_base_end();
        }
        Pratipadika::Stryanta(s) => {
            derive_base_in_isolation(p, |sub| prepare_stri(sub, s))?;
            p.mark_base_end();
        }
    }
    if is_fragment {
        p.mark_fragment_break();
    }

    samjna::try_decide_pratipadika(p);

    Ok(())
}

/// Derives `base` and adds a strI-pratyaya to it, so that the result can be used as a pratipadika
/// (for example, as a member of a samasa).
///
/// Unlike `derive_stryanta`, this runs neither tripadi nor sandhi: the derivation that uses this
/// base completes it.
fn prepare_stri(p: &mut Prakriya, stryanta: &Stryanta) -> Result<()> {
    use crate::core::Tag as T;

    prepare_pratipadika(p, stryanta.pratipadika())?;
    // Set `artha` *after* `prepare_pratipadika` to avoid clobbering the artha of the base.
    if let Some(artha) = stryanta.artha() {
        p.set_artha(Artha::Stri(artha));
    }
    p.add_tag(PT::Stri);
    // `run_main_rules` skips the strI-pratyayas for a base, so add them here.
    angasya::run_before_stritva(p);
    linganushasanam::run(p);
    stritva::run(p);
    samjna::run(p);
    run_base_rules(
        p,
        MainArgs {
            is_base: true,
            defer_sandhi: true,
            ..MainArgs::default()
        },
    );

    // 1.4.3 yU strI-Akhyau nadI. There is no sup yet, so `samjna` cannot assign this.
    if let Some(i) = p.find_last_where(|t| t.is_pratipadika_or_nyapu()) {
        let is_nadi = p.nyapu_pratipadika(i).is_some_and(|v| {
            let text = v.text();
            (text.ends_with('I') || text.ends_with('U')) && !text.ends_with("strI")
        });
        if is_nadi {
            p.add_tag_at("1.4.3", i, T::Nadi);
        }
    }
    Ok(())
}

/// Derives a base (a krdanta or taddhitanta) in a sub-prakriya of `p` and appends the result.
///
/// The sub-prakriya starts with no terms, so no rule that runs while the base is built can see
/// the terms that surround it in `p` (for example, an earlier member of a samasa). The base's
/// rules run to completion but tripadi does not, since tripadi applies only once a pada is
/// complete. When the base is done, its terms (with all their tags), its history, and its
/// decisions about optional rules are appended to `p`.
fn derive_base_in_isolation(
    p: &mut Prakriya,
    build: impl FnOnce(&mut Prakriya) -> Result<()>,
) -> Result<()> {
    let mut sub = p.fork_for_base();
    match build(&mut sub) {
        Ok(()) => {
            p.absorb(sub, true);
            Ok(())
        }
        Err(e) => {
            // Keep the decisions the base made so that `PrakriyaStack` can explore the other
            // choices.
            p.rule_choices = sub.rule_choices;
            Err(e)
        }
    }
}

/// Appends the pinned candidate from `stack` whose final text equals `required`.
///
/// Each candidate in `stack` is a base that has not yet had tripadi applied, so we apply it to a
/// copy of each one and compare the text. We keep the unfinished candidate.
fn use_pinned_base(
    p: &mut Prakriya,
    stack: PrakriyaStack,
    required: Option<&str>,
    kind: &str,
) -> Result<()> {
    if let Some(required) = required {
        for candidate in stack.prakriyas() {
            let mut finished = candidate.clone();
            tripadi::run(&mut finished);
            if finished.text() == required {
                // The candidate's own decisions stay inside the candidate: the pin already
                // fixes the base's text.
                p.absorb(candidate, false);
                p.debug(format!(
                    "=== Use pinned {kind} as Pratipadika (prakriya merge) ----"
                ));
                return Ok(());
            }
        }
    }
    Err(Error::Abort(p.rule_choices().to_vec()))
}

/// Removes the sup that an avyayibhava has as a word of its own. Inside a taddhitanta, the base
/// is only a pratipadika (2.4.71).
fn remove_base_sup(p: &mut Prakriya) {
    if p.terms().last().is_some_and(|t| t.is_sup()) {
        p.run("2.4.71", |p| {
            while p.terms().last().is_some_and(|t| t.is_sup()) {
                p.terms_mut().pop();
            }
            // The samjnas that the sup gave to the stem go with it. A new pratyaya assigns them
            // again.
            if let Some(i) = p.find_last_where(|t| !t.is_empty()) {
                p.set(i, |t| {
                    use crate::core::Tag as T;
                    t.remove_tag(T::Pada);
                    t.remove_tag(T::Bha);
                    t.remove_tag(T::Sarvanamasthana);
                });
            }
        });
    }
}

/// Joins the two halves of a word that was doubled before `qAc` (`pawat paw A` -> `pawapawA`).
fn try_amredita_before_qac(p: &mut Prakriya) -> Option<()> {
    let i_qac = p.find_last_where(|t| t.is(crate::args::Taddhita::qAc))?;
    // The doubled word is the two terms before `qAc`. A word that is not doubled has one.
    let i_first = i_qac.checked_sub(2)?;
    // The last sound of the first half and the first sound of the second are replaced by the
    // second one alone. Our first half ends in `t`, so this drops it.
    if p.has(i_first, |t| t.has_antya('t')) {
        p.run_at("6.1.100", i_first, |t| t.set_antya(""));
    }
    // A word that begins with a vowel now has a vowel on each side (`ana an A`). Each half is a
    // pada, so 6.1.97 (`apadAntAt`) does not apply between them.
    p.set(i_first, |t| t.add_tag(Tag::Pada));
    ac_sandhi::apply_general_ac_sandhi(p, i_first, i_first + 1);
    Some(())
}

/// Derives `stem` with the pratyaya `taddhita` as the gati of a dhatu, such as `SuklI` or
/// `duHKA`. `is_kr_yoga` says whether the dhatu is `kf`. The result is a fork of `p` that holds
/// only the terms and history of the gati.
pub(crate) fn derive_gati_stem(
    p: &Prakriya,
    stem: &str,
    taddhita: crate::args::Taddhita,
    is_kr_yoga: bool,
) -> Result<Prakriya> {
    let args = Taddhitanta::builder()
        .pratipadika(Pratipadika::basic(crate::args::Slp1String::from(stem)?))
        .taddhita(taddhita)
        .build()?;
    let mut sub = p.fork_for_gati();
    sub.add_tag(PT::FlagKrBvastiYoga);
    if is_kr_yoga {
        sub.add_tag(PT::FlagKrYogaOnly);
    }
    prepare_taddhitanta(&mut sub, &args)?;
    run_base_rules(
        &mut sub,
        MainArgs {
            is_base: true,
            defer_sandhi: true,
            ..MainArgs::default()
        },
    );
    try_amredita_before_qac(&mut sub);
    Ok(sub)
}

/// Adds the basic terms necessary to create a krdanta.
fn prepare_taddhitanta(p: &mut Prakriya, args: &Taddhitanta) -> Result<()> {
    let taddhita = args.taddhita();

    prepare_pratipadika(p, args.pratipadika())?;
    if matches!(
        args.pratipadika(),
        Pratipadika::Samasa(s) if s.samasa_type() == crate::args::SamasaType::Avyayibhava
    ) {
        remove_base_sup(p);
    }
    samjna::run(p);

    // If defined, set the meaning condition that this prakriya must follow.
    //
    // Set `artha` *after* `prepare_pratipadika` to avoid clobbering `artha` when dealing with
    // nested taddhitantas.
    if let Some(artha) = args.artha() {
        p.set_artha(Artha::Taddhita(artha));
    }

    let added = taddhita::run(p, taddhita);
    if !added {
        return Err(Error::Abort(p.rule_choices().to_vec()));
    }

    angasya::run_before_stritva(p);
    linganushasanam::run(p);
    stritva::run(p);
    samjna::run(p);

    Ok(())
}

fn prepare_samasa(p: &mut Prakriya, args: &Samasa) -> Result<()> {
    use crate::core::Tag as T;
    use crate::it_samjna;

    for pada in args.padas() {
        let pratipadika = pada.pratipadika();
        let samasa_type = p.samasa_type_tags();
        // Each member is derived on its own terms. The artha that a member records while it is
        // prepared (for example, `BAve` for a lyuw) must not restrict the next member, which would
        // then fail its own artha check. Give each member a clean artha, then restore ours.
        let artha = p.artha();
        p.clear_artha();
        prepare_pratipadika(p, pratipadika)?;
        match artha {
            Some(a) => p.set_artha(a),
            None => p.clear_artha(),
        }
        // A member that is itself a samasa must not decide the type of this samasa.
        p.set_samasa_type_tags(samasa_type);

        // The vacana of a member matters to rules such as 5.4.151, and its sup is later removed or
        // elided, so keep it on the member's pratipadika.
        let vacana_tag = match pada.vacana() {
            Vacana::Eka => T::Ekavacana,
            Vacana::Dvi => T::Dvivacana,
            Vacana::Bahu => T::Bahuvacana,
        };
        if let Some(i) = p.find_last_where(|t| t.is_pratipadika_or_nyapu()) {
            p.set(i, |t| t.add_tag(vacana_tag));
        }

        // The linga of a member is needed while its sup is still there (1.1.43). A member that is
        // itself a samasa already has the linga that its own sutras gave it, so keep that.
        if let Some(i) = p.find_last_where(|t| t.is_pratipadika_or_nyapu()) {
            if p.get(i).is_some_and(|t| t.pada_is_napumsaka().is_none()) {
                p.set(i, |t| t.set_pada_linga(pada.linga()));
            }
        }

        if pada.linga() == crate::args::Linga::Stri {
            if let Some(i) = p.find_last_where(|t| t.is_pratipadika_or_nyapu()) {
                let is_nadi = p
                    .get(i)
                    .is_some_and(|t| t.has_antya('I') || t.has_antya('U'))
                    && !p
                        .get(i)
                        .is_some_and(|t| t.has_text_in(&["strI", "BrU"]) || t.is_dhatu());
                if is_nadi {
                    p.add_tag_at("1.4.3", i, T::Nadi);
                }
            }
        }

        if pada.is_avyaya() {
            let i = p.terms().len() - 1;
            p.set(i, |t| t.add_tag(T::Avyaya));
            if p.has(i, |t| t.has_u("naY")) {
                it_samjna::run(p, i).expect("ok");
            }
        }
        p.run("4.1.2", |p| {
            p.push(make_sup_pratyaya(pada.vibhakti(), pada.vacana()))
        });
    }

    // The samasa is a pratipadika, so the sup-pratyaya of its last member is removed (2.4.71).
    // Log the step so that the history shows the vigraha with that sup-pratyaya.
    p.run("2.4.71", |p| {
        p.terms_mut().pop();
    });

    samjna::run(p);
    if args.stri() {
        p.add_tag(PT::Stri);
    }
    if args.anushatikadi() {
        // 7.3.20 needs to know the uttarapada, so mark the last member.
        if let Some(i) = p.find_last_where(|t| t.is_pratipadika_or_nyapu()) {
            p.set(i, |t| t.add_tag(crate::core::Tag::FlagAnushatikadiUttara));
        }
    }
    // Set `artha` *after* preparing the members to avoid clobbering the artha of a member.
    if let Some(artha) = args.artha() {
        p.set_artha(Artha::Samasa(artha));
    }
    let added = samasa::run(p, args);
    if !added {
        return Err(Error::Abort(p.rule_choices().to_vec()));
    }

    pratipadika_karya::run_gostriyor_upasarjanasya(p);

    // Run the samasanta rules first. A samasanta pratyaya (paYcagava, from paYcagu) changes the
    // end of the samasa, which is what the neuter rules look at.
    taddhita::run_for_samasas(p);
    pratipadika_karya::run_napumsaka_rules(p);

    // The tag is also set by a samasa that is always feminine (4.1.21.1).
    if p.has_tag(PT::Stri) {
        stritva::run(p);
        p.remove_tag(PT::Stri);
    }

    Ok(())
}

/// Adds a lakara to the prakriya and decides which pada it is allowed to use.
///
/// Scope: tinantas and certain krdantas (gacCat, jagmivas, gamyamAna, ...)
fn add_lakara_and_decide_pada(p: &mut Prakriya, lakara: Lakara) {
    la_karya::run(p, lakara);
    // Constraints:
    // - must come after `la_karya`, which affects the choice of cakz -> KyAY.
    ardhadhatuka::dhatu_adesha_before_pada(p, lakara);
    // Constraints:
    // - must come after `dhatu_adesha_before_pada` to allow parasmaipada for cakz -> KyAY.
    atmanepada::run(p);
    // Try adding am-pratyaya and the corresponding dhatu before tin-adesha, since doing so affects
    // which tin-pratyaya we use with bhU and kR.
    vikarana::try_add_am_pratyaya_for_lit(p);
}

/// Scope: all prakriyas
///
/// This function is responsible for around 50% of runtime.
fn run_main_rules(p: &mut Prakriya, dhatu_args: Option<&Dhatu>, args: MainArgs) {
    let lakara = args.lakara;
    let is_ardhadhatuka = args.is_ardhadhatuka;
    let skip_at_agama = args.skip_at_agama;

    // A dhatu that belongs to a finished base (a krdanta or taddhitanta built in its own
    // sub-prakriya) has already had its own rules applied.
    let has_open_dhatu = |p: &Prakriya| {
        p.find_first_where(|t| t.is_dhatu() && !t.has_tag(Tag::Siddha))
            .is_some()
    };

    let is_tinanta = p.terms().last().is_some_and(|t| t.is_tin());
    let is_lit_or_ashirlin = matches!(lakara, Some(Lakara::Lit) | Some(Lakara::AshirLin));
    let is_lun = lakara == Some(Lakara::Lun);

    if is_tinanta {
        p.debug("== tiN sidDi ==");
    }
    // Do lit-siddhi and AzIrlin-siddhi first to support the valAdi vArttika for aj -> vi.
    if is_tinanta && is_lit_or_ashirlin {
        if let Some(lakara) = lakara {
            tin_pratyaya::try_general_siddhi(p, lakara);
            tin_pratyaya::try_siddhi_for_jhi(p, lakara);
        }
    }

    if has_open_dhatu(p) {
        p.debug("==== Vikaranas ====");
        ardhadhatuka::run_before_vikarana(p, dhatu_args, is_ardhadhatuka, is_lun, lakara);
        vikarana::run(p);
        samjna::run(p);

        if is_tinanta && !is_lit_or_ashirlin {
            if let Some(lakara) = lakara {
                tin_pratyaya::try_general_siddhi(p, lakara);
            }
        }
    }

    // Constraints:
    // - should run before atidesha rules because of Rittva.
    // - should also run for subantas.
    angasya::try_add_or_remove_nit(p);

    // Needed transitively for dhatu-samprasarana.
    angasya::try_pratyaya_adesha(p);
    if has_open_dhatu(p) {
        // p.debug("==== Dhatu tasks ====");
        // Must run before it-Agama.
        angasya::try_cinvat_for_bhave_and_karmani_prayoga(p);

        // Must run before guna for saYcaskaratuH, etc.
        // Must also run before it-agama since it changes it behavior.
        ac_sandhi::try_sut_kat_purva(p);
    }

    // Must run before it_agama rules since it affects how those rules are applied.
    atidesha::run_before_it_agama(p);
    // Depends on jha_adesha since it conditions on the first sound.
    it_agama::run_general_rules(p);
    // Depends on it_agama for certain rules.
    atidesha::run_before_attva(p);

    if has_open_dhatu(p) {
        let is_sani_or_cani = is_sani_or_cani(p, dhatu_args, is_lun);
        // Samprasarana of the dhatu is conditioned on several other operations, which we must execute
        // first:
        //
        // 1. jha_adesha (affects it-Agama).
        // 2. it_agama (affects kit-Nit)
        // 3. atidesha (for kit-Nit)
        samprasarana::run_for_dhatu_after_atidesha(p, is_sani_or_cani);
        // For suzuzupatuH -- must run after samprasarana but before dvitva.
        tripadi::run_before_dvitva(p);
        // Ad-Adeza and other special tasks for Ardhadhatuka
        ardhadhatuka::run_before_dvitva(p);
    }

    // Now finish it_agama
    it_agama::run_after_attva(p);

    let used_dvirvacane_aci = p.find_last_where(Term::is_abhyasta).is_some();
    if has_open_dhatu(p) {
        // Must follow tin-siddhi and it-Agama, which could change the first sound of the pratyaya.
        ardhadhatuka::try_add_am_agama(p);

        p.debug("==== Dvitva (dvirvacane 'ci) ====");
        dvitva::try_dvirvacane_aci(p);

        if used_dvirvacane_aci {
            samprasarana::run_for_abhyasa(p);
        }

        // If Ji causes dvitva, that dvitva will be performed in `try_dvirvacane_aci` above.
        // So by this point, it's safe to replace Ji. (See 3.4.109, which replaces Ji if it follows a
        // term called `abhyasta`.)
        if is_tinanta && !is_lit_or_ashirlin {
            if let Some(lakara) = lakara {
                tin_pratyaya::try_siddhi_for_jhi(p, lakara);
            }
        }
    }
    // Samasa rules.
    // TODO: can these be put somewhere more sensible?
    uttarapade::run(p);
    samasa::try_sup_luk(p);
    misc::run_pad_adi(p);

    if p.stage != Stage::Vakya && !args.is_base {
        // Add strI-pratyayas. This should be done after adding the sup-pratyaya so that we satisfy the
        // following constraints:
        //
        // - su~ must be added before sup-luk (7.1.23)
        // - sup-luk must be checked before changing adas to ada (7.2.102)
        // - ada must be in place before running stritva (4.1.4)
        angasya::run_before_stritva(p);
        stritva::run(p);
    }

    angasya::maybe_do_jha_adesha(p);

    // A base leaves sandhi to the derivation that completes the pada. Otherwise, a vowel sandhi
    // such as `ha + at` -> `hat` would apply before a following pratyaya (here `NIp`, which
    // gives `ha + ant + I` by 7.1.80) could change the base.
    if !args.defer_sandhi {
        p.allowing_settled_changes(|p| {
            ac_sandhi::try_sup_sandhi_before_angasya(p);
        });
    }
    angasya::run_before_dvitva(p, is_lun, skip_at_agama);
    // 7.3.44 again, in case the `ka` of the stem only took its final shape in the anga rules
    // above (yuvoranAkau, 7.1.1). Idempotent.
    stritva::try_ittva_before_aap(p);

    if has_open_dhatu(p) {
        p.debug("==== Dvitva (default) ====");
        dvitva::run(p);
        if !used_dvirvacane_aci {
            samprasarana::run_for_abhyasa(p);
        }
        p.debug("==== After dvitva ====");
    }
    angasya::run_after_dvitva(p);
    uttarapade::run_after_guna_and_bhasya(p);

    if !args.defer_sandhi {
        p.allowing_settled_changes(|p| {
            if p.terms().iter().any(|t| t.is_samasa()) {
                // The `n` of an n-stem member of a samasa is deleted by 8.2.7 before vowel sandhi,
                // as if the rule were siddha: rAjan + indra -> rAjendra, not *rAjaindra.
                // (Otherwise, the `n` would stand between the two vowels until the tripadi.)
                tripadi::try_na_lopa(p);
            }
            ac_sandhi::try_sup_sandhi_after_angasya(p);
            ac_sandhi::run_common(p);
            ac_sandhi::try_khyatyat(p);
        });
    }

    if p.use_svaras() {
        p.debug("==== Svaras ====");
        svara::run(p);
    }

    if !args.is_base {
        pada_8_1::run(p);
    }
    // Run tripadi rules separately.
}

// Scope: Preparing dhatu-only by applying pratyayas for dhatu-siddhi
//        Any dvittvam (for yaN, san etc.) and associated karyam is done
//        here. As far as possible, the intent is to avoid Lakara or Krdanta
//        modifications
fn run_prepare_dhatu_rules(p: &mut Prakriya, dhatu_args: Option<&Dhatu>, args: MainArgs) {
    let lakara = args.lakara;
    let is_ardhadhatuka = args.is_ardhadhatuka;
    let skip_at_agama = args.skip_at_agama;
    let is_lun = lakara == Some(Lakara::Lun);
    let is_sani_or_cani = is_sani_or_cani(p, dhatu_args, is_lun);

    // A couple of examples below (atidesha dhatu siddhi part only)
    // 1. Lun-lakara : "a\\da~ + san" --> "Ji + Gat + sa" [2.4.37]
    // 2. "i\\N" adesha : "i\\N + san" --> "aDi + ji + gAm + sa" [2.4.48]
    ardhadhatuka::run_before_vikarana(p, dhatu_args, is_ardhadhatuka, is_lun, lakara);

    // Try to assign whether parasmaipada or atmanepada if possible
    // (for Krdantas this is needed)
    match dhatu_args {
        Some(Dhatu::Mula(d)) => match d.sanadi().last() {
            Some(&Sanadi::yaNluk) => {
                if p.has_tag(PT::Kartari) {
                    p.add_tag(PT::Parasmaipada)
                }
            }
            Some(&Sanadi::yaN) => p.add_tag(PT::Atmanepada),
            Some(&Sanadi::Ric) => {}
            Some(_) => {
                // This should set the "pada" tag even if lakara is absent
                atmanepada::run(p);
            }
            None => {}
        },
        Some(Dhatu::Nama(_)) => {
            // 6.4.155.1: the pratipadika behaves as if iSWan follows when Ric follows it directly.
            //
            // Look at the prakriya, not `nama_sanadi`: the sanadi may have been chosen by a rule in
            // 3.1 (so `nama_sanadi` is `None`). The first sanadi term follows the pratipadika
            // directly; any `other_sanadi` come after it. Anchor on that term, not on the first
            // pratipadika: 1.2.45 also gives prefixes like `pra` the pratipadika-samjna.
            let i_sanadi = p.find_first_where(|t| matches!(t.morph, Morph::Sanadi(_)));
            if let Some(i_sanadi) = i_sanadi {
                if p.has(i_sanadi, |t| t.is_nic()) {
                    if let Some(i) = p.prev_not_empty(i_sanadi) {
                        angasya::run_ishtavat_for_namadhatu(p, i);
                    }
                }
            }
        }
        None => {}
    };

    // Depends on jha_adesha since it conditions on the first sound.
    // Prior step may have "san" and that could necessitate "iw" agama [7.2.49]
    it_agama::run_general_rules(p);

    // Should come before atidesha rules for ju[hve --> hU]zati (san is kit).
    // Seems to be only needed for "hve" to "hu" [6.1.33]
    samprasarana::run_for_dhatu_before_atidesha(p);

    // Depends on it_agama for certain rules and
    atidesha::run_before_attva(p);

    // Samprasarana of the dhatu is conditioned on several other operations, which we must execute
    // first:
    //
    // 1. jha_adesha (affects it-Agama).
    // 2. it_agama (affects kit-Nit)
    // 3. atidesha (for kit-Nit)
    samprasarana::run_for_dhatu_after_atidesha(p, is_sani_or_cani);

    // Ad-Adeza and other special tasks for Ardhadhatuka
    ardhadhatuka::run_before_dvitva(p);

    // Must follow it-Agama, which could change the first sound of the pratyaya.
    ardhadhatuka::try_add_am_agama(p);

    angasya::run_before_dvitva(p, is_lun, skip_at_agama);

    // After guna
    ardhadhatuka::try_aa_adesha_for_sedhayati(p);
    dvitva::run(p);
    angasya::run_after_dvitva(p);
    ac_sandhi::run_common(p);
}

/// Derives a single dhatu from the given conditions.
pub fn derive_dhatu(mut prakriya: Prakriya, dhatu: &Dhatu) -> Result<Prakriya> {
    let p = &mut prakriya;
    prepare_dhatu(p, dhatu, MainArgs::dhatu_args(dhatu, false, None))?;
    run_main_rules(
        p,
        Some(dhatu),
        MainArgs {
            lakara: None,
            is_ardhadhatuka: false,
            needs_dhatu_pada: true,
            skip_at_agama: false,
            is_base: false,
            defer_sandhi: false,
        },
    );
    tripadi::run(p);

    Ok(prakriya)
}

/// Derives a single tinanta from the given conditions.
pub fn derive_tinanta(mut prakriya: Prakriya, args: &Tinanta) -> Result<Prakriya> {
    let p = &mut prakriya;
    let prayoga = args.prayoga();
    let lakara = args.lakara();
    let purusha = args.purusha();
    let vacana = args.vacana();

    // Prayogas other than kartari will never be sarvadhatuka, since yak-vikarana is not
    // sarvadhatuka.
    let is_ardhadhatuka = match prayoga {
        Prayoga::Kartari => lakara.is_ardhadhatuka(),
        _ => true,
    };
    p.add_tag(prayoga.as_tag());
    prepare_dhatu(
        p,
        args.dhatu(),
        MainArgs::dhatu_args(args.dhatu(), is_ardhadhatuka, Some(lakara)),
    )?;
    // Add these AFTER `prepare_dhatu` for better caching.
    p.add_tags(&[purusha.as_tag().into(), vacana.as_tag().into()]);

    // Record the leṬ stem choice (Lun/Lit). Default (Lat) is left unflagged.
    if lakara == Lakara::Let {
        match args.let_stem() {
            Some(LetStem::Lun) => p.add_tag(PT::FlagLetStemLun),
            Some(LetStem::Lit) => p.add_tag(PT::FlagLetStemLit),
            Some(LetStem::Lat) | None => {}
        }
    }

    add_lakara_and_decide_pada(p, lakara);
    tin_pratyaya::adesha(p, purusha, vacana);

    run_main_rules(
        p,
        None,
        MainArgs {
            lakara: Some(lakara),
            is_ardhadhatuka,
            needs_dhatu_pada: true,
            skip_at_agama: args.skip_at_agama(),
            is_base: false,
            defer_sandhi: false,
        },
    );
    tripadi::run(p);

    Ok(prakriya)
}

/// Returns whether a sup with this vibhakti and vacana starts with an `ac` and is from the
/// instrumental onward (7.1.74): the instrumental, dative, ablative and genitive singular, the
/// genitive dual and plural, the locative singular and the locative dual.
fn is_tritiyadi_ajadi(vibhakti: Vibhakti, vacana: Vacana) -> bool {
    use Vibhakti::*;
    match vacana {
        Vacana::Eka => matches!(vibhakti, Trtiya | Caturthi | Panchami | Sasthi | Saptami),
        Vacana::Dvi => matches!(vibhakti, Sasthi | Saptami),
        Vacana::Bahu => matches!(vibhakti, Sasthi),
    }
}

/// Derives a single subanta from the given conditions.
pub fn derive_subanta(mut prakriya: Prakriya, args: &Subanta) -> Result<Prakriya> {
    let p = &mut prakriya;
    prepare_pratipadika(p, args.pratipadika())?;

    // An avyayibhava is neuter (2.4.17) and indeclinable. Its base already carries the sup it
    // needs when it stands alone, so drop that sup: the sup of `args` takes its place below.
    let is_avyayibhava_base = matches!(
        args.pratipadika(),
        Pratipadika::Samasa(s) if s.samasa_type() == crate::args::SamasaType::Avyayibhava
    );
    if is_avyayibhava_base && p.terms().last().is_some_and(|t| t.is_sup()) {
        p.terms_mut().pop();
    }

    if args.is_avyaya() && p.len() > 0 {
        let i_last = p.len() - 1;
        p.set(i_last, |t| t.add_tag(Tag::Avyaya));
    }

    // A samahara dvigu is neuter (2.4.17) and singular (2.4.1).
    let is_samahara_dvigu = p.has_tag(PT::Dvigu) && p.has_tag(PT::Samahara);
    if is_samahara_dvigu && args.vacana() != Vacana::Eka {
        return Err(Error::Abort(p.rule_choices().to_vec()));
    }
    // The numeral `dvi` names two things, so it is dual only.
    if matches!(args.pratipadika(), Pratipadika::Basic(b) if b.text() == "dvi")
        && args.vacana() != Vacana::Dvi
    {
        return Err(Error::Abort(p.rule_choices().to_vec()));
    }
    // A samahara dvigu that took `NIp` (4.1.21) is feminine instead.
    let has_stri_pratyaya = p.terms().iter().any(|t| t.is_stri_pratyaya());
    // A dvigu with `rAtra` is neuter whether it is a samahara or not (4.1.21.2).
    let is_neuter_dvigu = p.has_tag(PT::Dvigu) && p.has_tag(PT::Napumsaka);
    let linga = if is_avyayibhava_base {
        Linga::Napumsaka
    } else if is_samahara_dvigu && has_stri_pratyaya {
        Linga::Stri
    } else if is_samahara_dvigu || is_neuter_dvigu {
        Linga::Napumsaka
    } else {
        args.linga()
    };

    // tftIyAdizu BAzitapuMskam puMvat gAlavasya (7.1.74): optionally, a BAzitapuMska neuter
    // ik-stem acts like a masculine before an ac-initial vibhakti from the instrumental onward.
    // Deriving it as a masculine skips 1.2.47 (hrasva), 7.1.73 (num) and so on.
    //
    // For a hrasva stem, the genitive plural is the same either way: `nuw` (7.1.54) applies to
    // both. A long stem has no `nuw`, so the puMvat form is `praDyAm`.
    let linga = if linga == Linga::Napumsaka
        && args.is_bhashita_pumska()
        && is_tritiyadi_ajadi(args.vibhakti(), args.vacana())
        && p.terms()
            .iter()
            .rfind(|t| !t.is_empty() && !t.is_sup())
            .is_some_and(|t| t.has_antya(IK))
        && p.optionally("7.1.74", |_, _| {})
    {
        Linga::Pum
    } else {
        linga
    };

    p.add_tag(linga.as_tag().into());
    pratipadika_karya::run_napumsaka_rules(p);

    sup_karya::run(p, linga, args.vibhakti(), args.vacana());
    samjna::run(p);

    samasa::run_avyaya_sup_lopa(p);

    run_main_rules(p, None, MainArgs::default());
    tripadi::run(p);

    Ok(prakriya)
}

/// Derives a basic pratipadika from the given conditions.
pub fn derive_basic_pratipadika(
    mut prakriya: Prakriya,
    args: &BasicPratipadika,
) -> Result<Prakriya> {
    let p = &mut prakriya;
    prepare_pratipadika(p, &args.into())?;
    tripadi::run(p);
    Ok(prakriya)
}

fn krdanta_main_args(p: &Prakriya, is_base: bool, defer_sandhi: bool) -> MainArgs {
    let is_ardhadhatuka = p.terms().last().is_some_and(|t| t.is_ardhadhatuka());
    MainArgs {
        lakara: None,
        is_ardhadhatuka,
        needs_dhatu_pada: true,
        skip_at_agama: false,
        is_base,
        defer_sandhi,
    }
}

/// Runs the rules that complete a base (a krdanta or taddhitanta) but not the rules of tripadi.
fn run_base_rules(p: &mut Prakriya, args: MainArgs) {
    run_main_rules(p, None, args);
}

/// Derives a krdanta without running tripadi, so that it can be used as a base.
///
/// If `defer_sandhi` is set, the result also has no sandhi. We use that for a base that another
/// derivation will complete. We do not use it for a pinned base, which must have its final text
/// so that we can compare it.
fn derive_krdanta_base(
    mut prakriya: Prakriya,
    args: &Krdanta,
    defer_sandhi: bool,
) -> Result<Prakriya> {
    let p = &mut prakriya;
    prepare_krdanta(p, args)?;
    run_base_rules(p, krdanta_main_args(p, true, defer_sandhi));
    Ok(prakriya)
}

/// Derives a taddhitanta without running tripadi, so that it can be used as a base.
///
/// See `derive_krdanta_base` for `defer_sandhi`.
fn derive_taddhitanta_base(
    mut prakriya: Prakriya,
    args: &Taddhitanta,
    defer_sandhi: bool,
) -> Result<Prakriya> {
    let p = &mut prakriya;
    prepare_taddhitanta(p, args)?;
    run_base_rules(
        p,
        MainArgs {
            is_base: true,
            defer_sandhi,
            ..MainArgs::default()
        },
    );
    Ok(prakriya)
}

/// Derives a single krdanta from the given conditions.
pub fn derive_krdanta(mut prakriya: Prakriya, args: &Krdanta) -> Result<Prakriya> {
    let p = &mut prakriya;
    prepare_krdanta(p, args)?;
    run_main_rules(p, None, krdanta_main_args(p, false, false));
    tripadi::run(p);

    Ok(prakriya)
}

pub fn derive_taddhitanta(mut prakriya: Prakriya, args: &Taddhitanta) -> Result<Prakriya> {
    let p = &mut prakriya;
    prepare_taddhitanta(p, args)?;

    run_main_rules(p, None, MainArgs::default());
    tripadi::run(p);

    Ok(prakriya)
}

pub fn derive_stryanta(mut prakriya: Prakriya, stryanta: &Stryanta) -> Result<Prakriya> {
    let p = &mut prakriya;
    prepare_pratipadika(p, stryanta.pratipadika())?;
    if let Some(artha) = stryanta.artha() {
        p.set_artha(Artha::Stri(artha));
    }

    p.add_tag(PT::Stri);

    // `run_main_rules` adds the strI-pratyaya (see `stritva::run` there), so we do not run
    // `stritva::run` here as well. Doing so applied e.g. 4.1.6 twice.
    samjna::run(p);
    run_main_rules(p, None, MainArgs::default());
    tripadi::run(p);

    Ok(prakriya)
}

/// Creates a dummy sup-pratyaya.
///
/// Scope: samasas
fn make_sup_pratyaya(vibhakti: crate::args::Vibhakti, vacana: Vacana) -> Term {
    use crate::core::Tag as T;
    let u = Sup::from_args(vibhakti, vacana);
    let mut su: Term = u.into();
    su.add_tags(&[T::Pada, vibhakti.as_tag(), vacana.as_tag()]);
    su
}

pub fn derive_samasa(mut prakriya: Prakriya, args: &Samasa) -> Result<Prakriya> {
    use crate::args::SamasaType;

    let p = &mut prakriya;
    prepare_samasa(p, args)?;

    if args.samasa_type() == SamasaType::Avyayibhava {
        samjna::run(p);
        samasa::run_avyaya_sup_lopa(p);
        // 2.4.17 makes the samasa neuter only now.
        pratipadika_karya::run_napumsaka_rules(p);
    }

    samjna::try_decide_pratipadika(p);

    run_main_rules(p, None, MainArgs::default());
    tripadi::run(p);

    Ok(prakriya)
}

/// A pada of a vakya, derived on its own.
#[derive(Clone, Debug)]
pub(crate) struct VakyaPada {
    /// The terms of the pada.
    terms: Vec<Term>,
    /// The prakriya that derived the pada, if it was derived (a text or nipata pada is not).
    prakriya: Option<Prakriya>,
}

/// Returns each distinct form of `pada` (by text).
///
/// Subantas and tinantas are derived in `nlp_mode` (as `new_stack` should create), which leaves
/// the final `s` or `r` alone. A pada that is followed by another pada is not in pausa, so its
/// final `s` or `r` must reach the sandhi rules of the whole vakya (8.2.66, 6.1.113, 8.3.15, etc.)
/// instead of becoming a visarga on its own. The last pada gets its pausa from those rules.
pub(crate) fn derive_vakya_pada_forms(
    pada: &Pada,
    new_stack: &dyn Fn() -> PrakriyaStack,
) -> Vec<VakyaPada> {
    fn distinct(prakriyas: Vec<Prakriya>) -> Vec<VakyaPada> {
        let mut seen: Vec<String> = Vec::new();
        let mut ret = Vec::new();
        for p in prakriyas {
            let text = p.text();
            if !seen.contains(&text) {
                seen.push(text);
                ret.push(VakyaPada {
                    terms: p.terms().to_vec(),
                    prakriya: Some(p),
                });
            }
        }
        ret
    }

    match pada {
        Pada::Subanta(s) => {
            let mut stack = new_stack();
            stack.find_all(|p| derive_subanta(p, s));
            distinct(stack.prakriyas())
        }
        Pada::Tinanta(t) => {
            let mut stack = new_stack();
            stack.find_all(|p| derive_tinanta(p, t));
            distinct(stack.prakriyas())
        }
        Pada::Unknown(s) => {
            let mut pada = Term::make_upadesha(s);
            pada.add_tags(&[Tag::Pada]);
            vec![VakyaPada {
                terms: vec![pada],
                prakriya: None,
            }]
        }
        Pada::Nipata(s) => {
            let mut pada = match s.parse::<Upasarga>() {
                Ok(u) => u.into(),
                _ => Term::make_upadesha(s),
            };
            pada.add_tags(&[Tag::Pada, Tag::Avyaya, Tag::Nipata]);
            if pada.has_antya('N') || pada.has_antya('Y') {
                pada.set_antya("");
            }
            vec![VakyaPada {
                terms: vec![pada],
                prakriya: None,
            }]
        }
    }
}

/// Derives a vakya from padas that have already been derived (see `derive_vakya_pada_forms`).
pub(crate) fn derive_vakya(mut prakriya: Prakriya, padas: &[VakyaPada]) -> Result<Prakriya> {
    for pada in padas {
        let start = prakriya.terms().len();
        prakriya.extend(&pada.terms);
        if pada.prakriya.is_some() {
            // The pada is finished, so only its edges take part in the sandhi of the vakya.
            for t in &mut prakriya.terms_mut()[start..] {
                t.add_tag(Tag::FlagInDerivedPada);
            }
        }
        prakriya.mark_pada_end();
        if let Some(p) = &pada.prakriya {
            prakriya.add_pada_prakriya(p.clone());
        }
    }

    let p = &mut prakriya;
    p.stage = Stage::Vakya;
    run_vakya_rules(p);

    Ok(prakriya)
}

/// Runs the rules that apply between the padas of a vakya.
///
/// Each pada is already complete, so none of the rules that build a pada (vikaraṇa, aṅga, dvitva,
/// sup, samāsa, strī-pratyaya, etc.) run again. Running them again would change a finished pada,
/// as when 7.3.102 lengthens the `a` of a neuter nominative `vana + m` before `udaka`.
///
/// - `try_pragrhya_rules` marks the pragṛhya padas, which block the sandhi that follows.
/// - Vowel sandhi runs only at the boundaries between padas.
/// - `tripadi` handles the final `s` and `r` of a pada (8.2.66, 6.1.113, 8.3.x) and the rest of
///   8.2 - 8.4.
fn run_vakya_rules(p: &mut Prakriya) {
    samjna::try_pragrhya_rules(p);

    // The padas were derived without their final sandhi, so the boundaries are the last
    // non-empty term of each pada and the first non-empty term of the next.
    let pada_ends: Vec<usize> = p.pada_ends().to_vec();
    p.allowing_settled_changes(|p| {
        for i_end in pada_ends {
            let i_start = (0..=i_end).rev().find(|&i| p.has(i, |t| !t.is_empty()));
            let i_next = (i_end + 1..p.terms().len()).find(|&i| p.has(i, |t| !t.is_empty()));
            if let (Some(i_start), Some(i_next)) = (i_start, i_next) {
                ac_sandhi::apply_general_ac_sandhi(p, i_start, i_next);
            }
        }
    });

    tripadi::run(p);
}

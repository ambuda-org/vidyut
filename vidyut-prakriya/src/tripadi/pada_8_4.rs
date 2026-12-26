use std::sync::OnceLock;

use crate::args::BaseKrt::lyuw;
use crate::args::Gana;
use crate::args::Lakara::*;
use crate::args::Sanadi as S;
use crate::args::Sup;
use crate::args::Upasarga as U;
use crate::args::Vikarana as V;
use crate::args::{Aupadeshika as Au, Aupadeshika};
use crate::core::char_view::{CharIndex, IndexPrakriya};
use crate::core::Rule::Varttika;
use crate::core::{operators as op, Tag};
use crate::core::{Prakriya, Rule, Stage, Tag as T, Term};
use crate::sounds as al;
use crate::sounds::{map, s, Map, Set, AC, HAL, JHAL};

const AT_KU_PU_M: Set = s(&["aw", "ku~", "pu~", "M"]);
const AA: Set = s(&["a"]);
const AN: Set = s(&["aR"]);
const TU: Set = s(&["tu~"]);
const JHAR: Set = s(&["Jar"]);
const JHASH: Set = s(&["JaS"]);
const KHAR: Set = s(&["Kar"]);
const YAM: Set = s(&["yam"]);
const YAR: Set = s(&["yar"]);
const ANUNASIKA: Set = s(&["Yam"]);
const JASH_CAR: Set = s(&["jaS", "car"]);
const YAY: Set = s(&["yay"]);
const JHAY: Set = s(&["Jay"]);
const AT: Set = s(&["aw"]);
const IC: Set = s(&["ic"]);

static JHAL_TO_CAR: OnceLock<Map> = OnceLock::new();
static JHAL_TO_JASH: OnceLock<Map> = OnceLock::new();
static JHAL_TO_JASH_CAR: OnceLock<Map> = OnceLock::new();

/// Runs rules that change `n` to `R`.
/// Example: krInAti -> krIRAti.
///
/// `i_rs` is the index of the `r`/`z` sound that triggers the change, and `i_n` is the index of
/// the `n` sound that we might change.
fn try_natva_for_span(
    ip: &mut IndexPrakriya,
    i_rs: &CharIndex,
    i_n: &CharIndex,
    is_last: bool,
) -> Option<()> {
    let i_x = i_rs.i_term;
    let i_y = i_n.i_term;

    // ip.p.debug("Ratva rules attempt Context"); ip.p.dump();
    // Exceptions to Ratva.
    if let Some(i) = ip.p.find_first_with_tag(T::Dhatu) {
        let dhatu = ip.p.get(i)?;
        if let Some(next) = ip.p.get(i + 1) {
            if (dhatu.has_u("kzuBa~") && (next.is(V::SnA) || next.has_u("SAnac")))
                || (dhatu.has_u("skanBu~") && (next.is(V::SnA) || next.is(V::Snu)))
                || (dhatu.has_u("tfpa~") && next.is(V::Snu))
                || (dhatu.has_u("nftI~") && next.is_yan())
            {
                ip.p.step("8.4.39");
                return None;
            }
        }
    }

    let x = ip.p.get(i_x)?;
    let y = ip.p.get(i_y)?;

    // The two members of the compound are different padas, even though they share a term
    // (dOrBAgineya). This is a HACK for words like "durBaga" from kalyanAdi gana
    // They are actually samasas but present themselves as single terms.
    if i_x == i_y && x.has_tag(T::FlagDvipadaVrddhi) {
        return None;
    }

    /*
    if y.is_samasa() {
        if x.has_text_in(&["puragA", "miSrakA", "siDrakA", "SArikA", "kowarA", "agre"])
            && y.has_u("vana")
        {

        }
    }
    */

    if (i_y > 0 && ip.p.get(i_y - 1)?.has_dhatu_u_in(&["va\\ha~^"]) && x.is_pada())
        || (x.is_pratipadika() && y.has_u("vAhana"))
    {
        // Some shortcircuit rules for 8.4.8  vAhanam
        // Two cases here
        // 1. (Chandasi Yyuw)        3.2.65
        // 2. (nipAtana vriddhi)     8.4.8 in case of vAhana
        //     Ratva applicability ONLY in Ahita artha
        // NOTE: implementation interprets as being applicable ONLY if Ratva is
        //       applicable i.e. it will produce "goDUmavahana" as Ratva is inapplicable
        //       for pada goDUma

        if x.has_text("purIza") && ip.p.is_chandasi() {
            ip.run_for_char("8.4.8", i_n, "R"); // Special case for 3.2.65 ...
        } else if (ip.p.get(i_y - 1)?.has_text("vah")) && y.is_any_krt(&[lyuw]) {
            // nipAtana vridDi always happens
            ip.p.run_at("8.4.8", i_y - 1, |t| t.set_text("vAh"));
            // Ratva happens if applicable
            ip.p.optional_run("8.4.8.1", |p| {
                p.set(i_y, |t| t.set_text("aRa"));
            });
        } else if y.has_u("vAhana") {
            ip.p.optional_run("8.4.8.1", |p| {
                p.set(i_y, |t| t.set_text("vAhaRa"));
            });
        }
    } else if i_x != i_y && ip.p.is_pada(i_x) && x.has_antya('z') {
        // nizpAna, ...
        ip.p.step("8.4.35");
    } else if i_x != i_y && x.has_u("antar") && y.has_u("ayana") {
        // antarayaRam on "adesha" i.e not desha
        ip.p.optional_run("8.4.25", |p| {
            p.set(i_y, |t| t.set_text("ayaRa"));
        });
    } else if i_x != i_y && y.has_tag(T::Samasa) && y.has_u("nas") {
        ip.p.run("8.4.28", |p| p.set(i_y, |t| t.set_adi("R")));
    } else if y.has_u("Ra\\Sa~") && (y.has_antya('z') || y.has_antya('k')) {
        // pranazwa, ...
        ip.p.step("8.4.36");
    } else if is_last {
        // akurvan, caran, ...
        ip.p.step("8.4.37");
    } else if x.is_upasarga() || x.has_u("antar") {
        // Allow "antar" per 1.4.65.v1.
        // Check !is_pratyaya to allow nirvAna -> nirvARa
        const GAD_ADI: &[(&str, Gana)] = &[
            ("gada~", Gana::Bhvadi),
            ("Rada~", Gana::Bhvadi),
            ("patx~", Gana::Bhvadi),
            ("pa\\da~\\", Gana::Divadi),
            ("qudA\\Y", Gana::Juhotyadi),
            ("quDA\\Y", Gana::Juhotyadi),
            ("mA\\N", Gana::Juhotyadi),
            ("me\\N", Gana::Bhvadi),
            ("zo\\", Gana::Divadi),
            ("ha\\na~", Gana::Adadi),
            ("yA\\", Gana::Adadi),
            ("vA\\", Gana::Adadi),
            ("drA\\", Gana::Adadi),
            ("psA\\", Gana::Adadi),
            ("quva\\pa~^", Gana::Bhvadi),
            ("va\\ha~^", Gana::Bhvadi),
            ("Samu~", Gana::Divadi),
            ("ci\\Y", Gana::Svadi),
            ("di\\ha~^", Gana::Adadi),
        ];
        let dhatu_in = |d: &Term, items: &[(&str, Gana)]| {
            items.iter().any(|(u, g)| d.has_gana(*g) && d.has_u(u))
        };

        let i_dhatu =
            ip.p.find_next_where(i_x, |t| t.is_dhatu() && !t.is_empty())?;
        let dhatu = ip.p.get(i_dhatu)?;

        let is_hinu = || (dhatu.has_text("hi") && y.is(V::Snu));
        let is_mina = || (dhatu.has_text("mI") && y.is(V::SnA));

        if y.has_adi('n') && y.has_tag(T::FlagNaAdeshadi) {
            let has_krt =
                ip.p.find_next_where(i_dhatu, |t| t.is_krt() && !t.is_empty())
                    .is_some();
            if (has_krt) && dhatu.has_u_in(&["Risi~\\", "Rikza~", "Ridi~"]) {
                // Note: ONLY for krt pratyaya (and not for Tin pratyaya)
                ip.optional_run_for_char("8.4.33", i_n, "R");
            } else {
                ip.run_for_char("8.4.14", i_n, "R");
            }
        } else if is_hinu() || is_mina() {
            // prahiRoti
            ip.run_for_char("8.4.15", i_n, "R");
        } else if y.has_lakara(Lot) && y.has_u("ni") {
            if x.is(U::dur) {
                // TODO: extend
                ip.p.step(Varttika("1.4.60.3"));
            } else if x.has_u("antar") {
                // TODO: extend
                ip.p.step(Varttika("1.4.65.1"));
            } else {
                // pravapARi
                ip.run_for_char("8.4.16", i_n, "R");
            }
        } else if y.is(U::ni) {
            if dhatu_in(dhatu, GAD_ADI) || dhatu.has_tag(T::Ghu) {
                ip.run_for_char("8.4.17", i_n, "R");
            } else if !(dhatu.has_adi('k') || dhatu.has_adi('K') || dhatu.has_tag(T::FlagShanta)) {
                ip.p.optional_run("8.4.18", |p| p.set(i_y, |t| t.set_adi("R")));
            } else {
                // pranikaroti, pranikhAdati
            }
        } else if dhatu.has_u("ana~") {
            ip.run_for_char("8.4.19", i_n, "R");

            let dhatu = ip.p.get(i_dhatu)?;
            if dhatu.has_tag(T::Abhyasta) {
                ip.p.run_at("8.4.21", i_dhatu, |t| t.set_adi("R"));
            }
        } else if dhatu.is_u(Au::hana) && dhatu.has_upadha('a') {
            let i_z = ip.p.find_next_where(i_y, |t| !t.is_empty())?;
            if ip.p.has(i_z, |t| t.has_adi('v') || t.has_adi('m')) {
                ip.p.optional_run("8.4.23", |p| p.set(i_y, |t| t.set_antya("R")));
            } else if x.has_u("antar") {
                // Apply Ratva only in "adesh" context (when not referring to a place/country).
                ip.p.optional_run("8.4.24", |p| p.set(i_y, |t| t.set_antya("R")));
            } else {
                ip.p.run_at("8.4.22", i_dhatu, |t| t.set_antya("R"));
            }
        } else if y.is_krt() {
            // SC Vasu: the change takes place, even where the कृत् affix does not follow directly after the affix णि
            // So check if there is a णिच् after the dhatu in some position. This takes care of पुक् Agama also
            let dhatu_pratayaya_is_nic = ip.p.find_next_where(i_dhatu, |t| t.is_nic()).is_some();
            let prev_is_ac = if let Some(i) = ip.prev(i_n) {
                AC.contains(ip.char_at(&i))
            } else {
                false
            };

            if dhatu.has_u_in(&[
                "BU",
                "BA\\",
                "pUY",
                Aupadeshika::opyAyI.as_str(),
                "ga\\mx~",
                "kamu~\\",
                "wuvepf~\\",
            ]) {
                ip.p.step("8.4.34");
            } else if dhatu.has_antya(HAL) && dhatu.has_tag(T::idit) {
                if dhatu.has_u_adi(IC) {
                    ip.p.run_at("8.4.32", i_y, |t| t.find_and_replace_text("n", "R"));
                } else {
                    // This is the case for परिमङ्गनम् and प्राङ्गनम्
                    ip.p.step("8.4.32");
                }
            } else if prev_is_ac {
                if dhatu.has_adi(HAL) && dhatu.has_upadha(IC) {
                    // Optional for ijupaDa for halAdi dhatu
                    ip.p.optional_run_at("8.4.31", i_y, |t| t.find_and_replace_text("n", "R"));
                } else if dhatu_pratayaya_is_nic {
                    // Optional for Ric prataya
                    ip.p.optional_run_at("8.4.30", i_y, |t| t.find_and_replace_text("n", "R"));
                } else {
                    // This should fall under कृत्यच:
                    ip.p.run_at("8.4.29", i_y, |t| t.find_and_replace_text("n", "R"));
                }
            }
        } else if x.is_any_upasarga(&[U::nir, U::nis]) && y.has_dhatu_u_in(&["vi\\da~\\"]) {
            // 8.4.29.1  nirviRRasyopasaNKyAnam
            //           parasya Ratvam -> hence next term
            let i_next = ip.p.find_next_where(i_y, |t| t.is_krt())?;
            // The `n` is the first sound of the krt. Its vowel might already have been lengthened
            // by 7.3.102 (`nirviRRAya`), so do not search for `na`.
            ip.p.run_at(Varttika("8.4.29.1"), i_next, |t| t.set_adi("R"));
        }
    } else {
        // 8.4.1 states *samAna-pade*, which means that the span must not cross a pada.
        // 8.4.12 is for non-samAna-pade ekAc
        let is_samana_pada = !(i_x..i_y).any(|k| {
            let t = &ip.p.terms()[k];
            // The sup that was elided before the sanadi of a nama-dhatu does not split the pada.
            // `kyaz` (3.1.13) is not a `Sanadi`, so match it by its upadesha.
            let before_sanadi = t.is_sup()
                && t.is_empty()
                && ip.p.has(k + 1, |x| {
                    x.is_any_sanadi(&[S::kyac, S::kyaN, S::kAmyac, S::Ric]) || x.has_u("kyaz")
                });
            !before_sanadi
                && (t.has_tag_in(&[T::Sup, T::Tin])
                    || (t.has_tag(T::Pada) && !t.is_pratipadika() && !t.is_nyap_pratyaya()))
        });
        // Allow "carman -> carmaRA" but disallow "sruGna -> *sruGRa"
        let is_within_basic_phit = ip.p.has(i_x, |t| {
            i_x == i_y // within same term
                && t.is_basic_pratipadika() // is basic pratipadika
                && i_n.i_char + 1 < t.text.len() // n is within pratipadika and not final
            || t.starts_with("srOGn") // special exception for srOGna from sruGna
        });
        // The non samAna-pada case. This is for the members of a samasa. In a vakya, `x` and `y`
        // belong to different padas that were derived separately, so this does not apply.
        if !is_samana_pada && i_x != i_y && ip.p.is_pada(i_x) && ip.p.stage != Stage::Vakya {
            if x.has_text_in(&["grAma", "agra"]) && y.has_u("RI\\Y") {
                // See Kashika on 3.2.61 and SK 2975.
                ip.run_for_char(Rule::Kaumudi("2975"), i_n, "R");
            } else {
                let i_z = ip.p.find_prev_where(i_y, |t| !t.is_empty())?;
                let z = ip.p.get(i_z)?;

                if is_ekac_uttarapada(ip.p, i_x, i_y) && i_z == i_x
                    || (z.text.len() == 1
                        && (y.is_vibhakti() || y.is_pratyaya() || y.has_tag(T::FlagNum))
                        && i_z != i_x)
                {
                    ip.run_for_char("8.4.12", i_n, "R");
                } else if z.text.len() > 2
                    && (y.is_vibhakti() || y.is_pratyaya() || y.has_tag(T::FlagNum))
                    && i_z != i_x
                {
                    ip.optional_run_for_char("8.4.11", i_n, "R");
                }
            }
        } else if is_samana_pada && !is_within_basic_phit {
            if ip.next(i_rs) == Some(i_n.clone()) {
                // When R immediately follows r/z
                ip.run_for_char("8.4.1", i_n, "R");
            } else {
                // When r/z and R are intervened by at, ku, etc.
                ip.run_for_char("8.4.2", i_n, "R");
            }
        }
    }

    Some(())
}

/// Returns whether the uttarapada that follows the purvapada at `i_x` has exactly one vowel
/// (8.4.12). `i_y` is the term that contains the `n`.
///
/// The uttarapada can have several terms (`ni + vAs`), so we must check all of them and not
/// just the term that contains the `n`. The upasarga, the dhatu and the krt pratyayas before the
/// `n` are counted. If the `n` is in the upasarga, a krt that follows is counted too, since it is
/// part of the same uttarapada: `ni + sT + a` (`nizWa`) is not ekAc, so `vyaktimAtra + nizWa` has
/// no Natva. In any other case, a pratyaya after the `n` is not counted (`Slezma + Gn + a` is still
/// ekAc in the code, as the Kashika has `SlezmaGna`). A sup, tin or taddhita (such as the samasanta
/// `kap`) is never part of the uttarapada, so it ends the count. An upapada is a purvapada
/// (`kzIra` in `kzIrapa`), so it comes before `i_x` and is not counted.
fn is_ekac_uttarapada(p: &Prakriya, i_x: usize, i_y: usize) -> bool {
    let n_in_upasarga = p.get(i_y).is_some_and(|t| t.is_upasarga());
    let mut num_vowels = 0;
    for (i, t) in p.terms().iter().enumerate().skip(i_x + 1) {
        if t.is_empty() {
            let had_vowel =
                t.u.as_ref()
                    .is_some_and(|u| u.chars().any(|c| AC.contains(c)));
            if i < i_y && !t.is_pratyaya() && had_vowel {
                num_vowels += 1;
            }
            continue;
        }
        if i > i_y && (t.is_pratyaya() || t.has_tag_in(&[T::Sup, T::Tin])) {
            // A krt of the same krdanta, after the `n` of its upasarga, is part of the uttarapada.
            let krt_after_upasarga =
                n_in_upasarga && t.is_krt() && !t.has_tag_in(&[T::Sup, T::Tin]);
            if !krt_after_upasarga {
                break;
            }
        }
        num_vowels += t.num_vowels();
    }
    num_vowels == 1
}

/*
 * 8.4.14
 * 8.4.15
 * 8.4.16
 */

/// (8.4.1 - 8.4.39)
fn run_natva_rules(ip: &mut IndexPrakriya) {
    const RS: Set = Set::from("rzfF");

    let mut index = ip.first();
    let mut i_rs = None;
    while let Some(i) = index {
        let c = ip.char_at(&i);

        if RS.contains(c) {
            i_rs = Some(i.clone());
        } else if c == 'n' && ip.p.is_in_derived_pada(i.i_term) {
            // By 8.4.1 the `r` or `z` and the `n` must be in the same pada, and a pada of a vakya
            // that was derived on its own had its natva rules in its own derivation.
            i_rs = None;
        } else if c == 'n' {
            if let Some(i_rasha) = i_rs {
                // `n` is also last if it ends a pada that is followed by another pada or by an
                // augment of the pada (such as the `tuk` of 8.3.31), but not by a pratyaya.
                let t = ip.term_at(&i);
                let ends_pada = ip.p.is_pada(i.i_term)
                    && i.i_char + 1 == t.len()
                    && ip
                        .p
                        .get(i.i_term + 1)
                        .is_some_and(|y| y.is_agama() || (!y.is_pratyaya() && y.is_pada()));
                let is_last = ip.next(&i).is_none() || ends_pada;
                try_natva_for_span(ip, &i_rasha, &i, is_last);
            }
            i_rs = None;
        } else if c == '~' {
            // Ignore nasal vowel markings.
        } else if !AT_KU_PU_M.contains(c) {
            // By 8.4.2, reset if we see a sound that is not in at-ku-pu-AN-num.
            i_rs = None;
        }

        index = ip.next(&i);
    }
}

fn stu_to_scu(c: char) -> Option<&'static str> {
    // FIXME: use char map?
    let res = match c {
        's' => "S",
        't' => "c",
        'T' => "C",
        'd' => "j",
        'D' => "J",
        'n' => "Y",
        _ => return None,
    };
    Some(res)
}

fn stu_to_swu(c: char) -> Option<&'static str> {
    // FIXME: use char map?
    let res = match c {
        's' => "z",
        't' => "w",
        'T' => "W",
        'd' => "q",
        'D' => "Q",
        'n' => "R",
        _ => return None,
    };
    Some(res)
}

fn try_change_stu_to_parasavarna(ip: &mut IndexPrakriya) {
    const SCU: Set = s(&["S", "cu~"]);
    const SWU: Set = s(&["z", "wu~"]);
    const STU: Set = s(&["s", "tu~"]);
    const TU: Set = s(&["tu~"]);
    const WU: Set = s(&["wu~"]);

    ip.iter(|ip, i_x| {
        let x = ip.char_at(i_x);
        let i_y = ip.next(i_x)?;
        let y = ip.char_at(&i_y);

        let stu_x = STU.contains(x);
        if (stu_x && SCU.contains(y)) || (SCU.contains(x) && STU.contains(y)) {
            if x == 'S' {
                ip.p.step("8.4.44");
                ip.next(&i_y)
            } else {
                if STU.contains(x) {
                    let sub = stu_to_scu(x).expect("");
                    ip.set_char_at(i_x, sub);
                    // The sound before `x` is now also in contact with a scu sound. Example:
                    // `n + t + S` -> `n + c + S` -> `Y + c + S` (8.3.31).
                    let mut i_prev = ip.prev(i_x);
                    while let Some(i_p) = i_prev {
                        let c = ip.char_at(&i_p);
                        match stu_to_scu(c) {
                            Some(sub) if STU.contains(c) => {
                                ip.set_char_at(&i_p, sub);
                                i_prev = ip.prev(&i_p);
                            }
                            _ => break,
                        }
                    }
                } else {
                    let sub = stu_to_scu(y).expect("");
                    ip.set_char_at(&i_y, sub);
                }
                ip.p.step("8.4.40");
                ip.next(&i_y)
            }
        } else if (stu_x && SWU.contains(y)) || (SWU.contains(x) && STU.contains(y)) {
            let t_x = ip.term_at(i_x);
            if ip.p.is_pada(i_x.i_term)
                && t_x.has_antya(WU)
                && !ip.p.has(i_x.i_term + 1, |t| t.is(Sup::Am))
            {
                ip.p.step("8.4.42");
                ip.next(&i_y)
            } else if TU.contains(x) && y == 'z' {
                ip.p.step("8.4.43");
                ip.next(&i_y)
            } else {
                if stu_x {
                    let sub = stu_to_swu(x).expect("ok");
                    ip.set_char_at(i_x, sub);
                } else {
                    let sub = stu_to_swu(y).expect("ok");
                    ip.set_char_at(&i_y, sub);
                }
                ip.p.step("8.4.41");
                Some(i_y)
            }
        } else {
            Some(i_y)
        }
    });
}

/// Runs rules for retroflex Dha.
///
/// This rule is in section 8.3, but it has scope to apply only if it follows 8.4.41.
fn try_dha_lopa(ip: &mut IndexPrakriya) {
    ip.for_non_empty_terms(|ip, i, j| {
        let x = &ip.p.terms()[i];
        let y = &ip.p.terms()[j];

        if x.has_antya('Q') && y.has_adi('Q') {
            ip.p.run_at("8.3.13", i, op::antya(""));

            // Placed here, otherwise this is vyartha
            let x = &ip.p.terms()[i];
            // matches aN (no f, x)
            if x.has_antya(AN) {
                if x.has_u_in(&["zaha~\\", "va\\ha~^"]) && x.has_antya(AA) {
                    // soQA, voQA, ...
                    ip.p.run_at("6.3.112", i, |t| t.set_antya_char('o'));
                } else {
                    let sub = al::to_dirgha(x.antya().expect("ok")).expect("ok");
                    ip.p.run_at("6.3.111", i, |t| t.set_antya_char(sub));
                }
            }
        }

        Some(j)
    });
}

fn try_to_anunasika(ip: &mut IndexPrakriya) {
    ip.for_non_empty_terms(|ip, i, j| {
        let x = ip.p.get(i)?;
        let y = ip.p.get(j)?;

        if ip.p.is_pada(i) && x.has_antya(YAR) && y.has_adi(ANUNASIKA) {
            // For now, apply the rule to just these sounds.
            let sub = match x.antya().expect("ok") {
                'k' | 'g' => Some('N'),
                'c' | 'j' => Some('Y'),
                'w' | 'q' => Some('R'),
                't' | 'd' => Some('n'),
                'p' | 'b' => Some('m'),
                // TODO: support others.
                _ => None,
            };
            if let Some(sub) = sub {
                // By convention, this rule is always applied in classical Sanskrit.
                ip.p.run_at("8.4.45", i, |t| t.set_antya_char(sub));
            }
        }

        Some(j)
    });
}

fn try_jhal_adesha(ip: &mut IndexPrakriya) -> Option<()> {
    ip.iter_rev(|ip, i_y| {
        let i_x = ip.prev(i_y)?;
        let x = ip.char_at(&i_x);
        let y = ip.char_at(i_y);

        let sub = JHAL_TO_JASH.get_or_init(|| map("Jal", "jaS")).get(x);
        if sub.is_some() && JHASH.contains(y) {
            let sub = sub.expect("present");
            if x != sub {
                ip.run_for_char("8.4.53", &i_x, &sub.to_string());
            }
        }
        Some(i_x)
    });

    ip.for_non_empty_terms(|ip, i, _j| {
        let x = &ip.p.terms()[i];

        // Check for jaz-car to avoid applying a rule that causes no changee.
        if x.is_abhyasa() && x.has_adi(JHAL) && !x.has_adi(JASH_CAR) {
            let sub = JHAL_TO_JASH_CAR
                .get_or_init(|| map("Jal", "jaS car"))
                .get(x.adi().expect("ok"))
                .expect("ok");
            ip.p.run_at("8.4.54", i, |t| t.set_adi_char(sub));
        }

        Some(i)
    });

    // 8.2.38, but indicated here by use of "dadhas" in the rule.
    ip.for_non_empty_terms(|ip, i, j| {
        let x = &ip.p.terms()[i];
        let y = &ip.p.terms()[j];

        if i > 0
            && x.is_u(Au::quDAY)
            && x.has_text_in(&["D", "d"])
            && (y.has_adi('t')
                || y.has_adi('T')
                || y.has_adi('s')
                || (y.is_pratyaya() && y.starts_with("Dv")))
        {
            ip.p.set(i - 1, |t| t.set_text("Da"));
            ip.p.set(i, |t| t.set_text("d"));
            ip.p.step("8.2.38")
        }

        Some(i)
    });

    ip.iter_rev(|ip, i_y| {
        let i_x = ip.prev(i_y)?;
        let x = ip.char_at(&i_x);
        let y = ip.char_at(i_y);
        let sub = JHAL_TO_CAR.get_or_init(|| map("Jal", "car")).get(x);

        if let Some(sub) = sub {

            if KHAR.contains(y) && x != sub {
                // The aspirate of the varttika 8.3.28.1 is not changed back.
                let is_pozkarasade = ip.term_at(&i_x).has_tag(T::FlagpOzkarasAde);
                if !is_pozkarasade {
                    ip.run_for_char("8.4.55", &i_x, &sub.to_string());
                } else {
                    ip.p.step(Rule::Anyatra("pOzkarasAdeH vivakzA, Kari ca 8.4.55 ❌, https://ashtadhyayi.com/sutraani/8.3.28"));
                }
            }
        }
        Some(i_x)
    });

    ip.iter(|ip, i_x| {
        let x = ip.char_at(i_x);
        let sub = JHAL_TO_CAR.get_or_init(|| map("Jal", "car")).get(x);

        if let Some(sub) = sub {
            let last = ip.p.terms().last()?;
            if x != sub && ip.next(i_x).is_none() && last.is_pada() {
                ip.optional_run_for_char("8.4.56", i_x, &sub.to_string());
            }
        }
        ip.next(i_x)
    });

    Some(())
}

/// Runs rules that convert sounds to their savarna version.
fn try_to_savarna(ip: &mut IndexPrakriya) {
    ip.iter(|ip, i_x| {
        let x = ip.char_at(i_x);
        let i_y = ip.next(i_x)?;
        let y = ip.char_at(&i_y);

        if x == 'M'
            && YAY.contains(y)
            && !ip.p.is_inside_derived_pada(i_x.i_term, ip.is_term_end(i_x))
        {
            let sub = match y {
                'k' | 'K' | 'g' | 'G' | 'N' => "N",
                'c' | 'C' | 'j' | 'J' | 'Y' => "Y",
                'w' | 'W' | 'q' | 'Q' | 'R' => "R",
                't' | 'T' | 'd' | 'D' | 'n' => "n",
                'p' | 'P' | 'b' | 'B' | 'm' => "m",
                _ => "M",
            };
            let blocked = if ip.is_term_end(i_x) && ip.p.is_pada(i_x.i_term) {
                ip.p.optional_run("8.4.59", |_| {})
            } else {
                false
            };
            if !blocked {
                ip.run_for_char("8.4.58", i_x, sub);
            }
        } else if TU.contains(x) && y == 'l' {
            if x == 'n' {
                ip.set_char_at(i_x, "~l")
            } else {
                ip.set_char_at(i_x, "l")
            }
            ip.p.step("8.4.60");
        }

        Some(i_y)
    });

    ip.for_non_empty_terms(
        // TODO: which stanbh-dhAtus should we include?
        |ip, i, j| {
            let x = &ip.p.terms()[i];
            let y = &ip.p.terms()[j];

            if x.is_upasarga()
                && x.is(U::ud)
                && y.has_adi('s')
                && y.has_u_in(&["zWA\\", "zwaBi~\\", "stanBu~"])
            {
                // "atrāghoṣasya sasya tādṛśa eva thakāraḥ" (SK)
                ip.p.run_at("8.4.61", j, |t| t.set_adi("T"));
            }
            Some(j)
        },
    );

    ip.iter(|ip, i_x| {
        let x = ip.char_at(i_x);
        let i_y = ip.next(i_x)?;
        let y = ip.char_at(&i_y);

        if JHAY.contains(x) && y == 'h' {
            let sub = match x {
                'k' => Some("G"),
                'g' => Some("G"),
                'c' => Some("J"),
                'j' => Some("J"),
                'w' => Some("Q"),
                'q' => Some("Q"),
                't' => Some("D"),
                'd' => Some("D"),
                'p' => Some("B"),
                'b' => Some("B"),
                _ => None,
            };

            if let Some(sub) = sub {
                ip.optional_run_for_char("8.4.62", &i_y, sub);
            };
            return Some(i_y);
        }

        let i_z = match ip.next(&i_y) {
            Some(i_z) => i_z,
            None => return Some(i_y),
        };
        let z = ip.char_at(&i_z);

        if JHAY.contains(x) && y == 'S' && AT.contains(z) {
            let term = ip.term_at(i_x);
            // Exception for akSAsIt, etc
            let mut deleted_x = false;
            if !term.has_u("kSAY") && ip.optional_run_for_char("8.4.63", &i_y, "C") {
                // `x` is now in front of a `C`, so 8.4.65 can delete it when a hal precedes it.
                // Example: `Y + c + C` -> `Y + C` (8.3.31).
                if let Some(i_w) = ip.prev(i_x) {
                    if HAL.contains(ip.char_at(&i_w)) && JHAR.contains(x) && al::is_savarna(x, 'C')
                    {
                        deleted_x = ip.optional_run_for_char("8.4.65", i_x, "");
                    }
                }
            }
            // After the deletion, the `C` is at the index of `x`, and `i_y` is out of range.
            if deleted_x {
                // `update` moves on to the next term if `x` was the only char of its term.
                ip.update(i_x)
            } else {
                Some(i_y)
            }
        } else if HAL.contains(x) && YAM.contains(y) && y == z {
            if ip.optional_run_for_char("8.4.64", &i_y, "") {
                Some(i_x.clone())
            } else {
                Some(i_y)
            }
        } else if HAL.contains(x) && JHAR.contains(y) && JHAR.contains(z) && al::is_savarna(y, z) {
            if ip.optional_run_for_char("8.4.65", &i_y, "") {
                Some(i_x.clone())
            } else {
                Some(i_y)
            }
        } else {
            Some(i_y)
        }
    });
}

pub fn run(p: &mut Prakriya) {
    let mut ip = IndexPrakriya::new(p);

    run_natva_rules(&mut ip);
    try_change_stu_to_parasavarna(&mut ip);
    try_dha_lopa(&mut ip);
    try_to_anunasika(&mut ip);
    try_jhal_adesha(&mut ip);
    try_to_savarna(&mut ip);

    let p = ip.into_p();

    // This is an indicator of a 1.4.14 Pada samjna
    let Some(last_term) = p.terms().last() else {
        return;
    };
    if last_term.has_all_tags(&[Tag::Pada, Tag::Tin])
        || last_term.has_all_tags(&[Tag::Pada, Tag::Sup])
    {
        p.step("1.4.14");
    } else if last_term.is_krt() || last_term.is_taddhita() || last_term.is_samasa() {
        // Pratipadika samjna
        p.step("1.2.46");
    }
    // a a iti
    // Note: devO,devAH,devAn,devEH etc. do not trigger the following rule
    if p.terms().iter().any(|t| t.text.contains('a')) {
        p.step("8.4.68");
    }
}

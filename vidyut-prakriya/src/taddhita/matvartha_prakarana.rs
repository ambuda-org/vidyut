use crate::args::Agama as A;
use crate::args::Artha;
use crate::args::Taddhita;
use crate::args::Taddhita::*;
use crate::args::TaddhitaArtha;
use crate::args::TaddhitaArtha::*;
use crate::core::operators as op;
use crate::core::Rule;
use crate::core::Rule::Varttika;
use crate::ganapatha as gana;
use crate::taddhita::utils::TaddhitaPrakriya;

/// Words after which `tamaw` is optional (5.2.56).
const VIMSATI_ADI: &[&str] = &["viMSati", "triMSat", "catvAriMSat", "pAYcASat"];

/// Words after which `tamaw` is required (5.2.57).
const SATADI: &[&str] = &["Sata", "sahasra", "mAsa", "arDamAsa", "saMvatsara"];

/// Words after which `tamaw` is required if they do not start with a sankhya (5.2.58).
const SASHTI_ADI: &[&str] = &["zazwi", "saptati", "aSIti", "navati"];

/// Returns whether `text` is a compound that starts with a sankhya (ekAdaSan, ...).
fn is_sankhyadi(text: &str) -> bool {
    text.len() > "daSan".len() && text.ends_with("daSan")
}

/// Shorthand for contexts that model simple one-time rules.
fn with_context_simple(
    tp: &mut TaddhitaPrakriya,
    rule: impl Into<Rule>,
    values: &[&str],
    artha: TaddhitaArtha,
    taddhita: Taddhita,
) {
    let rule = rule.into();
    tp.with_context(artha, move |tp| {
        let prati = tp.prati();
        if prati.has_text_in(values) {
            tp.try_add(rule, taddhita);
        }
    });
}

pub fn run(tp: &mut TaddhitaPrakriya) {
    // Read this first: adding a pratyaya replaces the caller's artha with that of its rule.
    let is_gunavacana = tp.p.artha() == Some(Artha::Taddhita(GunavacanaMatup));

    tp.with_context(Nimana, |tp| {
        let prati = tp.prati();
        if prati.is_sankhya() {
            // dvimaya, ...
            tp.try_add("5.2.47", mayaw);
        }
    });

    tp.with_context(Adhika, |tp| {
        let prati = tp.prati();
        if prati.is_sankhya() {
            if prati.ends_with("daSan") {
                // ekAdaSa (Satam), dvAdaSa (Satam), ...
                tp.try_add("5.2.45", qa);
            } else if prati.ends_with("Sat") || prati.has_text("viMSati") {
                // triMSa (Satam), catvAriMSa (Satam), viMSa (Satam), ...
                tp.try_add("5.2.46", qa);
            }
        }
    });

    tp.with_context(Purana, |tp| {
        let prati = tp.prati();
        // `pUga` and `saMGa` are not sankhya by 1.1.23, but 5.2.52 lets them take `qaw`.
        let is_sankhya = prati.is_sankhya()
            || prati.has_text_in(&["katipaya", "pUga", "saMGa"])
            || prati.has_text_in(SATADI)
            || prati.has_text_in(&["tAvat", "yAvat", "etAvat"]);
        if is_sankhya {
            let i_prati = tp.i_prati;
            if prati.has_text("dvi") {
                // dvitIya
                tp.try_add("5.2.54", tIya);
            } else if prati.has_text("tri") {
                // tftIya
                tp.try_add_with("5.2.55", tIya, |p| p.set(i_prati, |t| t.set_text("tf")));
            } else if prati.has_text_in(SATADI) {
                // SatatamaH, sahasratamaH, ...
                tp.try_add("5.2.57", tamaw);
            } else if prati.has_text_in(SASHTI_ADI) {
                // zazwitamaH, saptatitamaH, ...
                tp.try_add("5.2.58", tamaw);
            } else {
                let is_nanta_asankhyadi = prati.ends_with("n") && !is_sankhyadi(&prati.text);
                if prati.has_text_in(VIMSATI_ADI) {
                    // viMSatitamaH (or viMSaH below), ...
                    tp.try_add("5.2.56", tamaw);
                }

                // ekAdaSaH, ...
                let added = tp.try_add("5.2.48", qaw);
                if added {
                    let i_prati = tp.i_prati;
                    if is_nanta_asankhyadi {
                        // paYcama, ...
                        op::insert_before("5.2.49", tp.p, i_prati + 1, A::maw);
                    }
                    let prati = tp.p.get(i_prati).expect("present");
                    if prati.has_text_in(&["zaz", "kati", "katipaya", "catur"]) {
                        // zazWa, katiTa, katipayaTa, caturTa
                        op::insert_after("5.2.51", tp.p, i_prati, A::Tuk);
                    } else if prati.has_text_in(&["bahu", "pUga", "gaRa", "saMGa"]) {
                        // bahutiTa, pUgatiTa, ...
                        op::insert_after("5.2.52", tp.p, i_prati, A::tiTuk);
                    } else if prati.has_text_in(&["tAvat", "yAvat", "etAvat"]) {
                        // tAvatiTa, ...
                        op::insert_after("5.2.53", tp.p, i_prati, A::iTuk);
                    }
                }
            }
        }
    });

    tp.with_context(TadAsyaAstiAsmin, |tp| {
        let prati = tp.prati();
        // TODO: do these block matup?
        if prati.has_text_in(gana::VIMUKTADI) {
            tp.try_add("5.2.61", aR);
        } else if prati.has_text_in(gana::GOSHADADI) {
            tp.try_add("5.2.62", vun);
        }
    });

    tp.with_context(TatraKushala, |tp| {
        let prati = tp.prati();
        if prati.has_text("paTin") {
            tp.try_add("5.2.63", vun);
        } else if prati.has_text_in(gana::AKARSHADI) {
            tp.try_add("5.2.64", kan);
        }
    });

    with_context_simple(tp, "5.2.65", &["Dana", "hiraRya"], TatraKama, kan);
    with_context_simple(tp, "5.2.67", &["udara"], TatraAdyuna, Wak);
    with_context_simple(tp, "5.2.68", &["sasya"], TatraParijata, kan);
    with_context_simple(tp, "5.2.69", &["aMSa"], Hari, kan);
    with_context_simple(tp, "5.2.70", &["tantra"], AciraApahrta, kan);
    with_context_simple(tp, "5.2.72", &["SIta", "uzRa"], Karin, kan);
    with_context_simple(tp, "5.2.75", &["pArSva"], Anvicchati, kan);
    with_context_simple(tp, "5.2.80", &["ut", "ud", "utsU"], Unmanah, kan);

    // sAkzin, ...
    with_context_simple(tp, "5.2.91", &["sAkzAt"], Drashtari, ini);

    tp.with_context(TadAsyaAstiAsmin, |tp| {
        // tapasvin, sahasrin
        // (This is before the rules below so that they do not take `ini` first.)
        let prati = tp.prati();
        if prati.has_text("tapas") {
            tp.try_add("5.2.102", vini);
        } else if prati.has_text("sahasra") {
            tp.try_add("5.2.102", ini);
        }

        // sEkata, SArkara, sikatila, Sarkarila, and sikatA, SarkarA with lup.
        if tp.prati().has_text_in(&["sikatA", "SarkarA"]) {
            let i_prati = tp.i_prati;
            let added = tp.try_add("5.2.104", aR)
                || tp.try_add("5.2.105", ilac)
                || tp.try_add("5.2.94", matup);
            if added {
                // 5.2.105: lup of the pratyaya (optional, so it may also stay).
                // TODO: restrict this to a name of a place (`deSe`).
                tp.p.optional_run_at("5.2.105", i_prati + 1, op::lup);
            }
        }

        // dantura
        // `unnata` ("projecting") describes the word, not the taddhita artha, so it is not checked.
        if tp.prati().has_text("danta") {
            tp.try_add("5.2.106", urac);
        }

        // tApasa, sAhasra
        if tp.prati().has_text_in(&["tapas", "sahasra"]) {
            tp.try_add("5.2.103", aR);
        }

        // jyOtsna, ...
        if tp.prati().has_text_in(gana::JYOTSNADI) {
            tp.try_add(Varttika("5.2.103.1"), aR);
        }

        let prati = tp.prati();
        if prati.has_text_in(gana::RASADI) {
            tp.try_add("5.2.95", matup);
        } else if prati.has_antya('A') {
            tp.optional_try_add("5.2.96", lac);
        } else if prati.has_text_in(gana::SIDHMADI) {
            tp.optional_try_add("5.2.97", lac);
        } else if prati.has_text_in(&["vatsa", "aMsa"]) {
            tp.optional_try_add("5.2.98", lac);
        } else if prati.has_text("Pena") {
            let code = "5.2.99";
            tp.try_add(code, lac);
            tp.try_add(code, ilac);
        } else if prati.has_text_in(gana::LOMADI)
            || prati.has_text_in(gana::PAMADI)
            || prati.has_text_in(gana::PICCHADI)
        {
            let sub = if prati.has_text_in(gana::LOMADI) {
                Sa
            } else if prati.has_text_in(gana::PAMADI) {
                na
            } else {
                ilac
            };
            tp.try_add("5.2.100", sub);
        } else if prati.has_text_in(&["rajas", "kfzi", "Asuti", "parizad"]) {
            // rajasvala, ...
            tp.try_add("5.2.112", valac);
        } else if prati.has_text_in(gana::TUNDADI) {
            let code = "5.2.117";
            tp.optional_try_add(code, ini);
            tp.optional_try_add(code, Wan);
            tp.optional_try_add(code, ilac);
        } else if prati.has_antya('a') {
            let code = "5.2.115";
            tp.optional_try_add(code, ini);
            tp.optional_try_add(code, Wan);
        }

        // prAjYa, SrAdDa, Arca
        if tp.prati().has_text_in(&["prajYA", "SradDA", "arcA"]) {
            tp.try_add("5.2.101", Ra);
        }

        // Uzara, suzira, muzkara, maDura
        if tp.prati().has_text_in(&["Uza", "suzi", "muzka", "maDu"]) {
            tp.try_add("5.2.107", ra);
        }

        // dyuma, druma
        if tp.prati().has_text_in(&["dyu", "dru"]) {
            tp.try_add("5.2.108", ma);
        }

        // gARqIva, ajagava
        // TODO: restrict this to names (`saMjYAyAm`).
        if tp.prati().has_text_in(&["gARqI", "ajaga"]) {
            tp.try_add("5.2.110", va);
        }

        // keSava, ...
        if tp.prati().has_text("keSa") {
            tp.optional_try_add("5.2.109", va);
        }

        // BrAtfvala, ...
        tp.try_add(Varttika("5.2.112.1"), valac);

        let prati = tp.prati();
        if prati.ends_with("as") || prati.has_text_in(&["mAyA", "meDA", "sraj"]) {
            tp.try_add("5.2.121", vini);
        } else if prati.has_text("UrRA") {
            tp.try_add("5.2.123", yus);
        }

        // Base case.
        tp.try_add("5.2.94", matup);
    });

    if is_gunavacana {
        try_gunavacana_luk(tp);
    }
}

/// 5.2.94.1: after a *guṇavacana*, the matup pratyaya takes luk (`SuklaH paTaH`). It is compulsory
/// if the caller asks for this artha.
///
/// The varttika names only matup. We also apply it to the other pratyayas of the same meaning
/// (`ini`, `Wan`, ...).
fn try_gunavacana_luk(tp: &mut TaddhitaPrakriya) {
    let i_taddhita = tp.i_prati + 1;
    if tp.p.has(i_taddhita, |t| t.is_taddhita() && !t.is_empty()) {
        tp.p.run_at(Varttika("5.2.94.1"), i_taddhita, op::luk);
        // Nothing of the pratyaya remains in the stem (1.1.63), so drop its empty term. The
        // stem is then an ordinary a-stem, etc.: SuklA, Suklam.
        tp.p.terms_mut().remove(i_taddhita);
    }
}

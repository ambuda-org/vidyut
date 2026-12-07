use crate::args::BaseKrt;
use crate::core::PrakriyaTag as PT;
use crate::args::Taddhita::*;
use crate::args::TaddhitaArtha::*;
use crate::core::Rule;
use crate::core::Rule::{Ashtadhyayi, Varttika};
use crate::core::Tag as T;
use crate::ganapatha as gana;
use crate::sounds::AC;
use crate::taddhita::utils::TaddhitaPrakriya;

/// Runs 5.4.14, which a Rac base always takes. It must run before the rules that would add `aY` to
/// such a base because of its sounds (4.1.168).
pub fn run_for_rac(tp: &mut TaddhitaPrakriya) {
    if tp.prati().is(BaseKrt::Rac) {
        // vyAvakroSI
        tp.try_add("5.4.14", aY);
    }
}

pub fn run(tp: &mut TaddhitaPrakriya) {
    let i_prati = tp.i_prati;

    tp.with_context(IvePratikrtau, |tp| {
        let prati = tp.prati();
        if prati.has_text("vasti") {
            // vAsteya
            tp.try_add("5.3.101", QaY);
        } else if prati.has_text("SilA") {
            tp.try_add("5.3.102", Qa);
        } else if prati.has_text_in(gana::SHAKHADI) {
            // SAKya, ...
            tp.try_add("5.3.103", yat);
        } else if prati.has_text("kuSAgra") {
            // kuSAgrIya
            tp.try_add("5.3.105", Ca);
        } else if prati.has_text_in(gana::SHARKARADI) {
            tp.try_add("5.3.107", aR);
        } else if prati.has_text_in(gana::ANGULYADI) {
            tp.try_add("5.3.108", Wak);
        } else if prati.has_text("ekaSAlA") {
            // ekaSAlikaH, EkaSAlikaH
            let code = "5.3.109";
            tp.try_add(code, Wac);
            tp.try_add(code, Wak);
        } else if prati.has_text_in(&["karka", "lohita"]) {
            tp.try_add("5.3.110", Ikak);
        } else if tp.p.is_chandasi() && prati.has_text_in(&["pratna", "pUrva", "viSva", "ima"]) {
            tp.try_add("5.3.111", TAl);
        } else {
            tp.try_add("5.3.96", kan);
        }
    });

    tp.with_context(AyudhaJiviSangha, |tp| {
        let prati = tp.prati();
        if prati.has_text("vfka") {
            // vArkeRya
            tp.try_add("5.3.115", weRyaR);
        } else if prati.has_text_in(gana::DAMANYADI)
            || prati.has_text_in(&[
                "kORqoparaTa",
                "dARqaki",
                "kOzWika",
                "jAlamAni",
                "brahmagupta",
                "jAnaki",
            ])
        {
            tp.try_add("5.3.116", Ca);
        } else {
            tp.try_add("5.3.114", Yyaw);
        }
    });

    tp.with_context(Svarthe, |tp| {
        let prati = tp.prati();
        if prati.has_text_in(gana::DAMANYADI) {
            // TODO: others
            tp.try_add("5.3.116", Ca);
        } else if prati.has_text_in(gana::PARSHVADI) || prati.has_text_in(gana::YAUDHEYADI) {
            let sub = if prati.has_text_in(gana::YAUDHEYADI) {
                aY
            } else {
                aR
            };
            tp.try_add("5.3.117", sub);
        } else if prati.has_text_in(&[
            "ABijita", "vEdaBfta", "SAlAvata", "SEKAvata", "SAmIvata", "SrOmata",
        ]) {
            tp.try_add("5.3.118", yaY);
        }
    });

    tp.with_context(PrakaraVacane, |tp| {
        let prati = tp.prati();
        if prati.has_text_in(gana::STHULADI) {
            tp.try_add("5.4.3", kan);
        } else if prati.has_text_in(&["caYcat", "bfhat"]) {
            tp.try_add(Varttika("5.4.3.1"), kan);
        } else {
            // 5.4.3 is an apavAda to 5.3.69.
            tp.try_add("5.3.69", jAtIyar);
        }
    });

    tp.with_context(AnatyantaGati, |tp| {
        let prati = tp.prati();
        if prati.has_u("kta") {
            tp.try_add("5.4.4", kan);
        }
    });

    tp.with_context(Acchadana, |tp| {
        let prati = tp.prati();
        if prati.has_text("bfhatI") {
            tp.try_add("5.4.6", kan);
        }
    });

    tp.with_context(Svarthe, |tp| {
        let prati = tp.prati();
        if prati.has_text_in(&["azaqakza", "ASitaNgu", "alaNkarman", "alampuruza"]) {
            // TOOD: adhy-uttara
            tp.try_add("5.4.7", Ka);
        } else if prati.has_text("anugAdin") {
            tp.try_add("5.4.13", Wak);
        }
    });

    tp.with_context(Matsye, |tp| {
        let prati = tp.prati();
        if prati.has_text("visArin") {
            tp.try_add("5.4.16", aR);
        }
    });

    tp.with_context(KriyaAbhyavrttiGanana, |tp| {
        let prati = tp.prati();
        if prati.has_tag(T::Sankhya) {
            if prati.has_u_in(&["dvi", "tri", "catur"]) {
                tp.try_add("5.4.18", suc);
            } else if prati.has_u("eka") {
                tp.try_add_with("5.4.19", suc, |p| p.set(i_prati, |t| t.set_text("sakft")));
            } else if prati.has_u("bahu") {
                tp.optional_try_add("5.4.20", DA);
            }
            if !tp.had_match {
                tp.try_add("5.4.17", kftvasuc);
            }
        }
    });

    tp.with_context(TatPrakrtaVacane, |tp| {
        tp.try_add("5.4.21", mayaw);
    });

    tp.with_context(Svarthe, |tp| {
        let prati = tp.prati();
        if prati.has_u_in(&["ananta", "AvasaTa", "itiha", "Bezaja"]) {
            tp.try_add("5.4.23", Yya);
        }
    });

    tp.with_context(Tadarthye, |tp| {
        let prati = tp.prati();
        if prati.ends_with("devatA") {
            tp.try_add("5.4.24", yat);
        } else if prati.has_text_in(&["pAda", "arGa"]) {
            tp.try_add("5.4.25", yat);
        } else if prati.has_u("atiTi") {
            tp.try_add("5.4.26", Yya);
        }
    });

    let prati = tp.prati();
    if prati.has_text("deva") {
        // devatA
        tp.try_add("5.4.27", tal);
    } else if prati.has_text("avi") {
        // avika
        tp.try_add("5.4.28", ka);
    } else if prati.has_text_in(gana::YAVADI) {
        // yAvaka
        tp.try_add("5.4.29", kan);
    } else if prati.has_text("lohita") {
        // lohitaka
        tp.try_add("5.4.30", kan);
        tp.try_add("5.4.31", kan);
        tp.try_add("5.4.32", kan);
    } else if prati.has_text("kAla") {
        // kAlaka
        tp.try_add("5.4.33", kan);
    } else if prati.has_text_in(gana::VINAYADI) {
        tp.try_add_with("5.4.34", Wak, |p| {
            p.set(i_prati, |t| {
                if t.has_text("upAya") {
                    t.set_text("upaya");
                }
            });
        });
    } else if prati.has_text("vAc") {
        // vAcika
        tp.try_add("5.4.35", Wak);
    } else if prati.has_text("mfd") {
        tp.try_add("5.4.39", tikan);
    }

    tp.with_context(Prashamsa, |tp| {
        let prati = tp.prati();
        if prati.has_text("mfd") {
            let code = "5.4.41";
            tp.try_add(code, sa);
            tp.try_add(code, sna);
        } else {
            // 5.4.41 is an apavAda to 5.3.66.
            tp.try_add("5.3.66", rUpap);
        }
    });

    // Condition is "sankhya" or ekavacana. So, just accept everything.
    tp.try_add("5.4.43", Sas);
    tp.try_add("5.4.44", tasi);

    tp.with_context(AbhutaTadbhava, |tp| {
        tp.optional_try_add("5.4.52", sAti);
        tp.optional_try_add("5.4.55", trA);

        let prati = tp.prati();
        if prati.has_suffix_in(&["arus", "manas", "cakzus", "cetas", "rahas", "rajas"]) {
            tp.try_add_with("5.4.51", cvi, |p| p.set(i_prati, |t| t.set_antya("")));
        }

        if !tp.had_match {
            tp.try_add("5.4.50", cvi);
        }
    });

    try_qac(tp);

    // 5.4.68 starts the samAsAnta-prakarana.
}

/// The words that 5.4.58 - 5.4.67 and the varttika on 5.4.67 name, each with its rule. These rules
/// are only for `kf`.
pub(crate) const QAC_KR_WORDS: &[(&str, Rule)] = &[
    // kfzau
    ("dvitIya", Ashtadhyayi("5.4.58")),
    ("tftIya", Ashtadhyayi("5.4.58")),
    ("Samba", Ashtadhyayi("5.4.58")),
    ("bIja", Ashtadhyayi("5.4.58")),
    // kfzau, a number word before `guRa`
    ("dviguRa", Ashtadhyayi("5.4.59")),
    ("triguRa", Ashtadhyayi("5.4.59")),
    ("caturguRa", Ashtadhyayi("5.4.59")),
    ("paYcaguRa", Ashtadhyayi("5.4.59")),
    ("zaqguRa", Ashtadhyayi("5.4.59")),
    ("saptaguRa", Ashtadhyayi("5.4.59")),
    ("azwaguRa", Ashtadhyayi("5.4.59")),
    ("navaguRa", Ashtadhyayi("5.4.59")),
    ("daSaguRa", Ashtadhyayi("5.4.59")),
    ("SataguRa", Ashtadhyayi("5.4.59")),
    ("sahasraguRa", Ashtadhyayi("5.4.59")),
    // yApanAyAm
    ("samaya", Ashtadhyayi("5.4.60")),
    // ativyaTane
    ("sapatra", Ashtadhyayi("5.4.61")),
    ("nizpatra", Ashtadhyayi("5.4.61")),
    // nizkozaRe
    ("nizkula", Ashtadhyayi("5.4.62")),
    // Anulomye
    ("suKa", Ashtadhyayi("5.4.63")),
    ("priya", Ashtadhyayi("5.4.63")),
    // prAtilomye
    ("duHKa", Ashtadhyayi("5.4.64")),
    // pAke
    ("SUla", Ashtadhyayi("5.4.65")),
    // aSapaTe
    ("satya", Ashtadhyayi("5.4.66")),
    // parivApaRe
    ("madra", Ashtadhyayi("5.4.67")),
    ("Badra", Varttika("5.4.67.1")),
];

/// Applies the rules that add `qAc` (5.4.57 - 5.4.67 and 5.4.67.1). They need the dhatu that
/// follows, so they run only while a gati is derived. If none of them applies, the derivation is
/// aborted.
///
/// The sense of each rule is not checked: asking for a `qAc` gati asks for that sense.
fn try_qac(tp: &mut TaddhitaPrakriya) {
    if !tp.p.has_tag(PT::FlagKrBvastiYoga) || tp.taddhita != qAc || tp.has_taddhita {
        return;
    }

    // The rules for named words are only for `kf`.
    if tp.p.has_tag(PT::FlagKrYogaOnly) {
        let prati = tp.prati();
        let named = QAC_KR_WORDS.iter().find(|(word, _)| prati.has_text(word));
        if let Some((_, rule)) = named {
            tp.try_add(*rule, qAc);
            return;
        }
    }

    try_avyaktanukarana_qac(tp);
}

/// Applies 5.4.57, which adds `qAc` to an imitative word (avyaktAnukaraRa) with `kf`, `BU` or
/// `as`. The word is then doubled, and a half must have two or more vowels (`pawat`, not `gat`).
/// We accept only a word that ends in `t`. That the word imitates a sound and that `iti` does not
/// follow it are not checked.
fn try_avyaktanukarana_qac(tp: &mut TaddhitaPrakriya) {
    let text = &tp.prati().text;
    let num_vowels = text.chars().filter(|c| AC.contains(*c)).count();
    if !text.ends_with('t') || num_vowels < 2 {
        return;
    }

    tp.try_add_and_then("5.4.57", qAc, |_| {}, double_before_qac);
}

/// Doubles the word that `qAc` was added to (`pawat qAc` -> `pawat pawat qAc`). By the varttika,
/// the doubling is due as soon as `qAc` is intended, so it comes before any other operation.
fn double_before_qac(tp: &mut TaddhitaPrakriya) {
    let i = tp.i_prati;
    let copy = match tp.p.get(i) {
        Some(t) => t.clone(),
        None => return,
    };
    tp.p.run(Varttika("8.1.12.1"), |p| p.insert(i + 1, copy.clone()));
    // The second one is the amredita.
    tp.p.step("8.1.2");
    tp.i_prati = i + 1;
}

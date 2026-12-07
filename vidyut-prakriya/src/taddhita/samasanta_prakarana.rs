/*
Implements the taddhita rules in the "samAsAntAH" section of pada 5.4.

(5.4.68 - 5.4.160)
*/
use crate::args::Taddhita;
use crate::args::{Artha, SamasaArtha};
use crate::args::Taddhita::*;
use crate::core::Rule::Varttika;
use crate::core::Tag::Nadi;
use crate::core::{Prakriya, Rule, Term};
use crate::core::{PrakriyaTag as PT, PrakriyaTag};
use crate::ganapatha as gana;
use crate::it_samjna;
use crate::sounds::{s, Set};

const CU: Set = s(&["cu~"]);
const JHAY: Set = s(&["Jay"]);

impl Prakriya {
    pub(crate) fn is_bahuvrihi(&self) -> bool {
        self.has_tag(PT::Bahuvrihi)
    }

    pub(crate) fn is_tatpurusha(&self) -> bool {
        self.has_tag(PT::Tatpurusha)
    }

    pub(crate) fn is_avyayibhava(&self) -> bool {
        self.has_tag(PT::Avyayibhava)
    }

    fn is_samahara_dvandva(&self) -> bool {
        self.has_tag(PT::Dvandva) && self.has_tag(PT::Samahara)
    }
}

fn add(rule: impl Into<Rule>, p: &mut Prakriya, taddhita: Taddhita) -> bool {
    let i_antya = p
        .find_last_where(|t| t.is_pratipadika_or_nyapu())
        .expect("ok");
    let rule = rule.into();
    // Insert after pratipadika but before any subantas
    p.run(rule, |p| p.insert_after(i_antya, taddhita));
    it_samjna::run(p, i_antya + 1).expect("should never fail");

    true
}

fn optional_add(rule: impl Into<Rule>, p: &mut Prakriya, taddhita: Taddhita) -> bool {
    p.optionally(rule.into(), |rule, p| {
        add(rule, p, taddhita);
    })
}

/// Adds `kap` by one of the rules 5.4.151 - 5.4.154, unless 5.4.155 *na saṃjñāyām* blocks it.
fn add_kap(rule: &'static str, p: &mut Prakriya, optional: bool) {
    if p.has_artha(Artha::Samasa(SamasaArtha::Samjnayam)) {
        // vyUQoraska, padmanABa, ...: the samasa is a name.
        p.step("5.4.155");
    } else if optional {
        optional_add(rule, p, kap);
    } else {
        add(rule, p, kap);
    }
}

/// Stems of the *uraḥprabhṛti* entries that the gana lists only in a particular singular form
/// (pumān, anaḍvān, payaḥ, nauḥ, lakṣmīḥ, śāliḥ). These take *kap* only when the uttarapada is
/// ekavacana.
const URAH_EKAVACANA_STEMS: &[&str] = &["pums", "anaquh", "payas", "nO", "lakzmI", "SAli"];

/// The (purva, uttara) pairs that take `ac` by 5.4.77 *acaturavicaturasucatura...*.
///
/// Some of the sutra's items are listed as single words (e.g. `strIpuMsa`). Here we model each as
/// the samasa that produces it.
///
/// TODO: the other items: `upaSuna`, `goszWa`, and `Sva`.
const AC_5_4_77: &[(&[&str], &[&str])] = &[
    (&["a", "vi", "su"], &["catur"]),
    (&["strI"], &["pums"]),
    (&["fk"], &["sAman", "yajus"]),
    (&["vAc"], &["manas"]),
    (&["naktam", "rAtrim", "ahar"], &["divA"]),
    (&["akzi"], &["BrU"]),
    (&["dAra"], &["go"]),
    (&["Uru", "pAda", "pad"], &["azWIvat"]),
    (&["sa"], &["rajas"]),
    (&["nis"], &["Sreyas"]),
    (&["puruza", "dvi", "tri"], &["Ayus"]),
    (&["jAta", "mahat", "vfdDa"], &["ukzan"]),
];

fn takes_ac_by_5_4_77(purva: &Term, uttara: &Term) -> bool {
    AC_5_4_77
        .iter()
        .any(|(ps, us)| purva.has_text_in(*ps) && uttara.has_text_in(*us))
}

/// Returns the text of the uttarapada that ends at `i_uttara`.
///
/// The uttarapada can have several terms (a dhatu and its krt, for example), so this joins every
/// term after the previous sup.
fn uttarapada_text(p: &Prakriya, i_uttara: usize) -> String {
    let start = (0..i_uttara)
        .rev()
        .find(|&i| p.terms()[i].is_sup())
        .map_or(0, |i| i + 1);
    p.terms()[start..=i_uttara]
        .iter()
        .map(|t| t.text.as_str())
        .collect()
}

pub fn run(p: &mut Prakriya) -> Option<()> {
    let i_uttara = p.find_last_where(|t| t.is_pratipadika_or_nyapu())?;
    let i_purva = p.find_prev_where(i_uttara, |t| t.is_pratipadika_or_nyapu())?;

    let purva = p.get(i_purva)?;
    let uttara = p.get(i_uttara)?;

    if takes_ac_by_5_4_77(purva, uttara) {
        // acatura, strIpuMsa, ...
        add("5.4.77", p, ac);
        // The sutra lists these items as complete words, so the `s` of `Ayus` and `yajus` is `z`
        // (puruzAyuza, fgyajuza) and `pums` is `puMs` (strIpuMsa).
        let uttara = p.get(i_uttara)?;
        let purva = p.get(i_purva)?;
        if uttara.has_text_in(&["Ayus", "yajus"]) {
            p.set(i_uttara, |t| t.set_antya("z"));
        } else if uttara.has_text("pums") {
            p.set(i_uttara, |t| t.set_text("puMs"));
        } else if purva.has_text("pAda") {
            p.set(i_purva, |t| t.set_text("pad"));
            p.set(i_uttara, |t| t.set_text("azWIv"));
        } else if uttara.has_text("azWIvat") {
            p.set(i_uttara, |t| t.set_text("azWIv"));
        }
    } else if uttara.has_text("varcas") {
        if purva.has_text_in(&["brahman", "hastin"]) {
            // brahmavarcasa, ...
            add("5.4.78", p, ac);
        } else if purva.has_text_in(&["pallya", "rAjan"]) {
            // pallyavarcasa, ...
            add(Varttika("5.4.78.1"), p, ac);
        }
    } else if purva.has_text_in(&["ava", "sam", "anDa"]) && uttara.has_text("tamas") {
        // avatamasam, ...
        add("5.4.79", p, ac);
    } else if purva.has_text("Svas") && uttara.has_text_in(&["vasIya", "Sreyas"]) {
        // SvovasIyam, ...
        add("5.4.80", p, ac);
    } else if purva.has_text_in(&["anu", "ava", "tapta"]) && uttara.has_text("rahas") {
        // anurahasam, ...
        add("5.4.81", p, ac);
    } else if p.is_tatpurusha() {
        if uttara.has_text("go") {
            // paramagava, paYcagava, ...
            // TODO: the sutra excludes a samasa that has lost a taddhita (paYcagu from `paYcaBiH
            // goBiH krItaH`, 5.1.37 and 5.1.28).
            add("5.4.92", p, wac);
        } else if uttara.has_text_in(&["rAjan", "ahan", "saKi"]) {
            // mahArAja, ...
            add("5.4.91", p, wac);
        } else if purva.has_text_in(&["grAma", "kOwa"]) && uttara.has_text("takzan") {
            // grAmatakza, ...
            add("5.4.95", p, wac);
        } else if purva.has_text("ati") && uttara.has_text("Svan") {
            // atiSva
            add("5.4.96", p, wac);
        } else if uttara.has_text("sakTi") {
            // Ignore "uttama-mfga-pUrva" because by "ca" we can accept most words here.
            add("5.4.98", p, wac);
        } else if purva.has_text("arDa") && uttara.has_text("nO") {
            // arDanAvam
            add("5.4.100", p, wac);
        }
    } else if p.is_samahara_dvandva() {
        let antya = uttara.antya()?;
        if CU.contains(antya) || matches!(antya, 'd' | 'z' | 'h') {
            add("5.4.106", p, wac);
        }
    } else if p.is_avyayibhava() {
        if purva.has_text_in(&["prati", "anu", "ava"]) && uttara.has_text_in(&["sAman", "loman"]) {
            // pratisAmam, anuloma, ...
            add("5.4.75", p, ac);
        } else if uttara.ends_with("an") {
            // uparAjam, ...
            add("5.4.108", p, wac);
        } else if uttara.has_antya(JHAY) {
            // upasamiDa, upasamit, ...
            optional_add("5.4.111", p, wac);
        } else if uttara.has_text("giri") {
            // antargiram, antargiri, ...
            optional_add("5.4.112", p, wac);
        }
    } else if p.is_bahuvrihi() {
        if uttara.has_text("akzan") {
            // puzkarAkza, ...
            // TODO: the sutra excludes the sense of "seeing" (adarSanAt).
            add("5.4.76", p, ac);
        } else if uttara.has_text_in(&["akzi", "sakTi"]) {
            // lohitAkza, dIrGasakTa, ...
            // TODO: restrict `purva` to svAGga words (the sutra says "svAGgAt").
            add("5.4.113", p, zac);
        } else if purva.has_text_in(&["dvi", "tri"]) && uttara.has_text("mUrDan") {
            // dvimUrDa, trimUrDa
            add("5.4.115", p, za);
        } else if purva.has_text_in(&["antar", "bahis"]) && uttara.has_text("loman") {
            // antarloma, bahirloma
            add("5.4.117", p, ap);
        } else if purva.is_upasarga() && uttara.has_text("nas") {
            // unnasa, ...
            add("5.4.119", p, ac);
        } else if purva.has_text_in(&["a", "dus", "su"]) && uttara.has_text_in(&["hali", "sakTi"]) {
            // ahala, ahali, ...
            optional_add("5.4.121", p, ac);
        } else if purva.has_text_in(&["a", "dus", "su"]) && uttara.has_text_in(&["prajA", "meDas"])
        {
            // aprajAH, ...
            add("5.4.122", p, asic);
        } else if uttarapada_text(p, i_uttara) == "Darma" {
            // kalyARaDarmA, ...
            // The uttarapada can be a krdanta (`Dar` + `ma`), so compare its whole text.
            // TODO: kevala
            add("5.4.124", p, anic);
        } else if purva.has_text_in(&["su", "harita", "tfRa", "soma"]) && uttara.has_text("jamBa") {
            // sujamBA, ...
            p.run_at("5.4.125", i_uttara, |t| t.set_text("jamBan"));
        } else if uttara.has_text("jAnu") {
            if purva.has_text_in(&["pra", "sam"]) {
                // prajYuH, samYjuH
                p.run_at("5.4.129", i_uttara, |t| t.set_text("jYu"));
            } else if purva.has_text("UrDva") {
                // UrDvajAnuH, UrDvajYuH
                p.optional_run_at("5.4.130", i_uttara, |t| t.set_text("jYu"));
            }
        } else if uttara.has_text("Danus") {
            // SArNgaDanvA, ...
            p.run_at("5.4.132", i_uttara, |t| t.set_antya("an"));
        } else if uttara.has_text("jAyA") {
            // yuvajAni, ...
            p.run_at("5.4.134", i_uttara, |t| t.set_antya("ni"));
        } else if purva.has_text_in(&["ud", "pUti", "su", "suraBi"]) && uttara.has_text("ganDa") {
            // udganDi, ...
            p.run_at("5.4.135", i_uttara, |t| t.set_antya("i"));
        } else if (purva.is_sankhya() || purva.has_text("su")) && uttara.has_text("pAda") {
            // dvipAt, ...
            p.run_at("5.4.140", i_uttara, |t| t.set_text("pAd"));
        } else if uttara.has_text("kAkuda") {
            if purva.has_text_in(&["ud", "vi"]) {
                // utkAkut, ...
                p.run_at("5.4.148", i_uttara, |t| t.set_antya(""));
            } else if purva.has_text("pUrRa") {
                // pUrRakAkut, pUrRakAkuda
                p.optional_run_at("5.4.149", i_uttara, |t| t.set_antya(""));
            }
        } else if purva.has_text_in(&["su", "dur", "dus"]) && uttara.has_text("hfdaya") {
            // suhfd, durhfd
            p.optional_run_at("5.4.150", i_uttara, |t| t.set_text("hfd"));
        } else if p.nyapu_pratipadika(i_uttara).is_some_and(|base| {
            base.has_text_in(gana::URAHPRABHRTAYAH)
                || (base.has_text_in(URAH_EKAVACANA_STEMS) && uttara.is_ekavacana())
        }) {
            // vyUQoraska, ...
            add_kap("5.4.151", p, false);
        } else if p.has_tag(PrakriyaTag::Stri)
            && p.nyapu_pratipadika(i_uttara)
                .is_some_and(|base| base.text().ends_with("in"))
        {
            // Note: This bahuvrihi samasa has a Stri prakriya because the anya pada is Strilinga
            add_kap("5.4.152", p, false);
        } else if p
            .nyapu_pratipadika(i_uttara)
            .is_some_and(|base| base.has_tag(Nadi) && base.slice().iter().any(|t| t.is(Iyasun)))
        {
            // A base that has `Iyasun` (SreyasI, ...) is an exception: it does not get kap.
            // Log the rule in the prakriya though
            p.step("5.4.156");
        } else if p
            .nyapu_pratipadika(i_uttara)
            .is_some_and(|base| base.has_tag(Nadi) || base.text().ends_with("f"))
        {
            // Note: The anuvritti is intention-only i.e. a Stri Prakriya is not intended.
            // Here uttarapada is नदी-संज्ञक or word ending in ऋ
            add_kap("5.4.153", p, false);
        } else {
            add_kap("5.4.154", p, true);
        }
    }

    Some(())
}

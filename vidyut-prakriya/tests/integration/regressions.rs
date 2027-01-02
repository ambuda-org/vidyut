//! Bug fixes that aren't captured in other tests.
//!
//! The tests here are responses to bug fixes that users have filed. Each should show that the bug
//! has been fixed and help ensure that the bug does not reappear.
extern crate test_utils;
use test_utils::*;
use vidyut_prakriya::args::Gana::*;
use vidyut_prakriya::args::Lakara::*;
use vidyut_prakriya::args::Linga::*;
use vidyut_prakriya::args::{
    BaseKrt as Krt, Dhatu, Lakara, Pratipadika, Prayoga, Purusha, Sanadi, Taddhita, Tinanta,
    Vacana, Vibhakti,
};
use vidyut_prakriya::args::{Krdanta, SamasaArtha, Unadi};
use vidyut_prakriya::{Rule, Vyakarana};

#[test]
fn ambibat() {
    assert_has_tip(&[], &nic(&d("abi~", Bhvadi)), Lun, &["Ambibat"]);
}

#[test]
fn aucicchat() {
    assert_has_tip(&[], &nic(&d("uCI~", Tudadi)), Lun, &["OcicCat"]);
}

#[test]
fn urjijiayizati() {
    // Given as Urj in sk.
    assert_has_tip(&[], &san(&d("Urja~", Curadi)), Lat, &["Urjijayizati"]);
}

#[test]
fn titikzizati() {
    assert_has_ta(&[], &san(&d("tija~\\", Bhvadi)), Lat, &["titikzizate"]);
}

#[test]
fn praipsat() {
    // Not a real regression, just want to make sure this works consistently.
    let aap = d("A\\px~", Svadi);
    assert_has_tip(&["pra"], &san(&aap), Lan, &["prEpsat"]);
}

#[test]
fn irshy_san_lan() {
    assert_has_tip(
        &[],
        &san(&d("Irzya~", Bhvadi)),
        Lan,
        &["Erzyiyizat", "Erzyizizat"],
    );
}

// Fixes https://github.com/ambuda-org/vidyut/issues/120
#[test]
fn ayiyat() {
    assert_has_tip(&[], &nic(&d("I\\N", Divadi)), Lun, &["Ayiyat"]);
}

// Fixes https://github.com/ambuda-org/vidyut/issues/121
#[test]
fn adhyajigapat_adhyapipat() {
    assert_has_tip(
        &["aDi"],
        &nic(&d("i\\N", Adadi)),
        Lun,
        &["aDyajIgapat", "aDyApipat"],
    );
}

// Verifies that Sap-pratyaya is added when Satf follows.
#[test]
fn shap_shatr() {
    let bhavat = krdanta(&[], &d("BU", Bhvadi), Krt::Satf);
    assert_has_sup_1s(&bhavat, Pum, &["Bavan"]);
    assert_has_sup_1d(&bhavat, Pum, &["BavantO"]);
    assert_has_sup_1p(&bhavat, Pum, &["BavantaH"]);
}

// Broken during refactor.
#[test]
fn tfmhyat() {
    assert_has_tip(&[], &d("tfha~", Rudhadi), VidhiLin, &["tfMhyAt"])
}

// Broken during refactor.
#[test]
fn acikat() {
    assert_has_tip(&[], &nic(&d_ghatadi("aka~", Bhvadi)), Lun, &["Acikat"])
}

// Broken during refactor.
#[test]
fn ahidi() {
    assert_has_ta_k(
        &[],
        &nic(&d_ghatadi("heqa~", Bhvadi)),
        Lun,
        &["ahIqi", "ahiqi"],
    )
}

#[test]
fn arpipat() {
    assert_has_tip(&[], &nic(&d("f\\", Bhvadi)), Lun, &["Arpipat"]);
}

#[test]
fn adhayishata() {
    assert_has_jha_k(
        &[],
        &d("De\\w", Bhvadi),
        Lun,
        &["aDAyizata", "aDizata", "adaDanta"],
    );
}

#[test]
fn aninivat() {
    assert_has_tip(&[], &nic(&d("RIva~", Bhvadi)), Lun, &["anInivat"]);
}

#[test]
fn vavati() {
    assert_has_tip(
        &[],
        &yan_luk(&d("vaya~\\", Bhvadi)),
        Lat,
        &["vAvati", "vAvayIti"],
    );
}
#[test]
fn vavayize() {
    // The derivations for Lit are very different for "vaya~" if invoked directly
    // versus as a replacement Adesh for "ve\\Y" via 6.1.16
    // This test is for the direct case
    assert_has_thaas(&[], &d("vaya~\\", Bhvadi), Lit, &["vavayize"]);
    assert_has_dhvam(&[], &d("vaya~\\", Bhvadi), Lit, &["vavayiDve", "vavayiQve"])
}

#[test]
fn rnjitva() {
    assert_has_krdanta(&[], &d("fji~\\", Bhvadi), Krt::ktvA, &["fYjitvA"]);
}

#[test]
fn bibhavaizitavya() {
    let krt = Krdanta::builder()
        .dhatu(nic_san(&d("BU", Bhvadi)))
        .krt(Krt::tavya)
        .build()
        .unwrap();
    assert_has_sup_1s(&krt, Stri, &["biBAvayizitavyA"]);
}

// Breaks if we process the wrong terms when doing ac sandhi for 6.4.51.
#[test]
fn bhavaniya_nic_sup_stri() {
    let krt = Krdanta::builder()
        .dhatu(nic(&d("BU", Bhvadi)))
        .krt(Krt::anIyar)
        .build()
        .unwrap();
    assert_has_sup_1p(&krt, Pum, &["BAvanIyAH"]);

    assert_has_sup_1d(&krt, Stri, &["BAvanIye"]);
    assert_has_sup_2d(&krt, Stri, &["BAvanIye"]);
    assert_has_sup_3p(&krt, Stri, &["BAvanIyABiH"]);
    assert_has_sup_4p(&krt, Stri, &["BAvanIyAByaH"]);
    assert_has_sup_5s(&krt, Stri, &["BAvanIyAyAH"]);
    assert_has_sup_6s(&krt, Stri, &["BAvanIyAyAH"]);
    assert_has_sup_6d(&krt, Stri, &["BAvanIyayoH"]);
    assert_has_sup_7p(&krt, Stri, &["BAvanIyAsu"]);
}

#[test]
fn ajighasam() {
    assert_has_mip(&[], &nic(&d("Gasx~", Bhvadi)), Lun, &["ajIGasam"]);
}

// Breaks if we process the wrong terms when doing ac sandhi for 6.4.51.
#[test]
fn adhyapidhvam() {
    assert_has_dhvam_k(
        &["aDi"],
        &nic(&d("i\\N", Adadi)),
        Lun,
        &[
            "aDyApayiDvam",
            "aDyApayiQvam",
            "aDyApiDvam",
            "aDyagApayiDvam",
            "aDyagApayiQvam",
            "aDyagApiDvam",
        ],
    );
}

#[test]
fn bhavakanam() {
    let krt = Krdanta::builder()
        .dhatu(nic(&d("BU", Bhvadi)))
        .krt(Krt::Rvul)
        .build()
        .unwrap();
    assert_has_sup_6p(&krt, Pum, &["BAvakAnAm"]);
}

// Cache-dependent test.
#[test]
fn pampanyamanan() {
    let krt = Krdanta::builder()
        .dhatu(yan(&d("paRa~\\", Bhvadi)))
        .krt(Krt::Satf)
        .build()
        .unwrap();
    assert_has_sup_1s(&krt, Pum, &[]);

    let krt = Krdanta::builder()
        .dhatu(yan(&d("paRa~\\", Bhvadi)))
        .krt(Krt::SAnac)
        .build()
        .unwrap();
    assert_has_sup_1s(&krt, Pum, &["pampaRyamAnaH"]);
    assert_has_sup_1d(&krt, Pum, &["pampaRyamAnO"]);
}

#[test]
fn kr_sat() {
    use Prayoga::*;

    fn assert_has_sat(
        dhatu: &Dhatu,
        krt: Krt,
        lakara: Lakara,
        prayoga: Prayoga,
        expected: &[&str],
    ) {
        let v = Vyakarana::new();
        let args = Krdanta::builder()
            .lakara(Lrt)
            .dhatu(dhatu.clone())
            .lakara(lakara)
            .prayoga(prayoga)
            .krt(krt)
            .build()
            .unwrap();
        let prakriyas = v.derive_krdantas(&args);
        assert_has_results(prakriyas, expected)
    }

    let kr = &d("qukf\\Y", Tanadi);

    // Check the subanta form since 6.4.100 was previously buggy.
    let kurvat = krdanta(&[], &kr, Krt::Satf);
    assert_has_sup_1s(kurvat, Pum, &["kurvan"]);

    assert_has_sat(&kr, Krt::Satf, Lat, Kartari, &["kurvat"]);
    assert_has_sat(&kr, Krt::SAnac, Lat, Kartari, &["kurvARa"]);
    assert_has_sat(&kr, Krt::Satf, Lat, Karmani, &[]);
    assert_has_sat(&kr, Krt::SAnac, Lat, Karmani, &["kriyamARa"]);
    assert_has_sat(&kr, Krt::Satf, Lrt, Kartari, &["karizyat"]);
    assert_has_sat(&kr, Krt::SAnac, Lrt, Kartari, &["karizyamARa"]);
    assert_has_sat(&kr, Krt::Satf, Lrt, Karmani, &[]);
    assert_has_sat(
        &kr,
        Krt::SAnac,
        Lrt,
        Karmani,
        &["karizyamARa", "kArizyamARa"],
    );
}

#[test]
fn ay_kvip() {
    let u = krdanta(&[], &d("aya~", Bhvadi), Krt::kvip);
    assert_has_sup_1s(&u, Pum, &[]);
}

// Tests that nipatana of izu + Sa is not overgenerating.
#[test]
fn iccha_nipatana() {
    assert_has_krdanta(&[], &d("izu~", Tudadi), Krt::Sa, &["icCA"]);
    assert_has_krdanta(&[], &d("izu~", Tudadi), Krt::vuY, &[]);
}

// Tests (Bas -> Bs) + (hi -> Di) for asiddhavat rules.
#[test]
fn babdhi() {
    assert_has_sip(&[], &d("Basa~", Juhotyadi), Lot, &["babDi", "babDAt"]);
}

// Tests that sup-luk occurs after avyayas, regardless of which sup we try adding.
#[test]
fn gantum_sup() {
    let gantum = krdanta(&[], &d("ga\\mx~", Bhvadi), Krt::tumun);
    assert_has_sup_1s(&gantum, Pum, &["gantum"]);
    assert_has_sup_1d(&gantum, Pum, &["gantum"]);
    assert_has_sup_1p(&gantum, Pum, &["gantum"]);
    assert_has_sup_1s(&gantum, Stri, &["gantum"]);

    let gatva = krdanta(&[], &d("ga\\mx~", Bhvadi), Krt::ktvA);
    assert_has_sup_1s(&gatva, Pum, &["gatvA"]);
    assert_has_sup_4s(&gatva, Napumsaka, &["gatvA"]);
}

// Simultaneous derivation of taddhita + sup
#[test]
fn hanumataa() {
    let hanumat = taddhitanta("hanu", Taddhita::matup);
    assert_has_sup_3s(&hanumat, Pum, &["hanumatA"]);
}

// Match againt vAh + Rvi, not general vAh.
#[test]
fn vahakena() {
    let vahaka = krdanta(&[], &d("va\\ha~^", Bhvadi), Krt::Rvul);
    assert_has_sup_3s(&vahaka, Pum, &["vAhakena"]);
}

// Fixes bug around nuw-Agama for anc.
#[test]
fn anancanas() {
    // TODO: is AYcAnaH allowed too?
    let anancana = krdanta(&[], &d("ancu~", Bhvadi), Krt::kAnac);
    assert_has_sup_1s(&anancana, Pum, &["AnaYcAnaH", "AYcAnaH"]);
}

// Fixes bug around n --> R for basic pratipadikas.
#[test]
fn prabhinnavish() {
    assert_has_sup_1p("praBinnaviz", Pum, &["praBinnavizaH"]);
}

// Fixes bug with "nizWAyAM seti" for nAma-dhATus
#[test]
fn spastitah() {
    let spastaya = Dhatu::nama(phit("spazwa"), Some(Sanadi::Ric));
    let spastita = krdanta(&[], &spastaya, Krt::kta);
    assert_has_sup_1s(spastita, Pum, &["spazwitaH"]);
}

// Fixes bug with "apa" being treated like "ap" ("ApaH").
#[test]
fn apombhyat() {
    let unbhaya = d("unBa~", Tudadi).with_sanadi(&[Sanadi::Ric]);
    assert_has_tip(&["apa"], &unbhaya, AshirLin, &["apomByAt"]);
}

#[test]
fn abhut_no_vuk() {
    let bhu = d("BU", Bhvadi);
    let abhut = Tinanta::new(bhu, Prayoga::Kartari, Lun, Purusha::Prathama, Vacana::Eka);
    let v = Vyakarana::new();
    let prakriyas = v.derive_tinantas(&abhut);
    let p = prakriyas.iter().find(|p| p.text() == "aBUt").unwrap();

    let has_vuk_rule = p
        .history()
        .iter()
        .any(|r| r.rule() == Rule::Ashtadhyayi("6.4.88"));
    assert_eq!(has_vuk_rule, false);
}

#[test]
fn ratva_8_4_14() {
    // These are for testing णत्व with Dvitvam with Upsarga
    // The tests are for validating whether the "abhyasa" gets
    // णत्व'd in the presence of an upasarga. There are no such examples
    // from the usual ashtadhyayi commentaries.
    // Ref: https://github.com/ambuda-org/vidyut/pull/200#issuecomment-2756768540
    let ni = d("RI\\Y", Bhvadi);
    let nam = d("Rama~", Bhvadi);
    assert_has_tip(&["pra"], &ni, Lit, &["praRinAya"]);
    assert_has_ta(&["pra"], &ni, Lit, &["praRinye"]);
    assert_has_tip(&["pari"], &ni, Lit, &["pariRinAya"]);
    assert_has_tip(&["pari"], &san(&ni), Lat, &["pariRinIzati"]);
    assert_has_ta(&["pra"], &yan(&ni), Lat, &["praRenIyate"]);
    assert_has_tip(&["pra"], &yan_luk(&ni), Lat, &["praRenayIti", "praReneti"]);
    assert_has_mip(&["pra"], &nam, Lit, &["praRanAma", "praRanama"]);
    // -ive test: Two upasarga with ni to validate not being णत्व'd
    assert_has_tip(&["dus", "ni"], &ni, Lit, &["durRininAya", "durnininAya"]);
}

#[test]
#[allow(non_snake_case)]
fn zta_with_upsarga() {
    let zWA = d("zWA\\", Bhvadi);
    // Without upsarga  "ष्ठा" has both atmanepadi and parasmaipadi forms
    assert_has_krdanta(&[], &san(&zWA), Krt::Satf, &["tizWAsat"]);
    assert_has_krdanta(&[], &san(&zWA), Krt::SAnac, &["tizWAsamAna"]);
    // "pra" upasarga is always atmanepadi
    assert_has_krdanta(&["pra"], &san(&zWA), Krt::SAnac, &["pratizWAsamAna"]);
    // The following upasargas only have Atmanepadi forms. i.e. don't have parasmaipadi forms
    // as per 1.3.22
    for upasarga in &["pra", "sam", "ava", "vi"] {
        assert_has_krdanta(&[upasarga], &san(&zWA), Krt::Satf, &[]);
    }
    // Prior to this fix, the "paramaipadi"-only upasargas would also produce
    // atmanepadi forms.  "pari" + "ष्ठा" is only parasmaipadi
    assert_has_krdanta(&["pari"], &san(&zWA), Krt::Satf, &["paritizWAsat"]);
    // The following upasargas don't have atmanepadi
    for upasarga in &["pari", "para", "prati", "api", "ni", "apa", "nis"] {
        assert_has_krdanta(&[upasarga], &san(&zWA), Krt::SAnac, &[]);
    }
}

#[test]
#[allow(non_snake_case)]
fn bru_with_yanluk() {
    // Assert that both forms are produced (previously only "bobravIti")
    assert_has_lat(&[], &yan_luk(&d("brUY", Adadi)), &["bobravIti", "bobroti"]);
}

#[test]
#[allow(non_snake_case)]
fn bru_with_upsarga_lit() {
    // This validates the ordering of prioritizing of "upasarga + dhatu + pratyaya" forms.
    // Essentially evaluate (dhatu + pratyaya) first and then "upasarga + (dhatu + pratyaya)"
    // as illustrated below.
    // BEFORE                                    AFTER
    // pra + u  + uc + ire                       pra + (u + uc + ire)
    // (pr + o) + uc + ire (Adgunah)             pra + (U + c + ire)    (savarRe dirGaH)
    // pr  + av + uc + ire  (ecoyavAyAvaH)       (pr  + o) + c + ire    (Adgunah)
    // pravuchire ❌                             procire ✅
    assert_has_tinantas!(
        &["pra", "ava"],
        &d("brUY", Adadi),
        Lit,
        Purusha::Prathama,
        Vacana::Bahu,
        &["prAvocire", "prAvocuH"]
    );
}

#[test]
#[allow(non_snake_case)]
fn natva_8_4_29_1() {
    // Similar words from sanskritkosha.com for "*nirviRRa" varttika
    assert_has_krdanta(
        &["a", "nir"],
        &d("vi\\da~\\", Divadi),
        Krt::kta,
        &["anirviRRa"],
    );
    assert_has_krdanta(
        &["su", "nir"],
        &d("vi\\da~\\", Divadi),
        Krt::kta,
        &["sunirviRRa"],
    );
}
#[test]
#[allow(non_snake_case)]
fn natva_8_4_29_1_with_a_sup() {
    // 7.3.102 lengthens the `a` of `ta` before `ya`, so the krt is `nA` when 8.4.29.1 applies.
    let nirviRRa = krdanta(&["nir"], &d("vi\\da~\\", Divadi), Krt::kta);
    assert_has_sup_1s(&nirviRRa, Pum, &["nirviRRaH"]);
    assert_has_sup_4s(&nirviRRa, Pum, &["nirviRRAya"]);
    assert_has_sup_4s(&nirviRRa, Napumsaka, &["nirviRRAya"]);
    assert_has_avyaya_tatpurusha("naY", &nirviRRa, &["anirviRRa"]);
}

#[test]
#[allow(non_snake_case)]
fn nan_tatpurusha_adds_n_before_a_krdanta_with_an_upasarga() {
    // 6.3.74 puts `n` before the vowel-initial `ud` even though `ud + Cid + ktin` is a finished
    // base.
    let ucCitti = krdanta(&["ud"], &d("Ci\\di~^r", Rudhadi), Krt::ktin);
    assert_has_sup_1s(&ucCitti, Stri, &["ucCittiH"]);
    assert_has_avyaya_tatpurusha("naY", &ucCitti, &["anucCitti"]);
}

#[test]
#[allow(non_snake_case)]
fn sutra_5_4_124_with_a_krdanta_uttarapada() {
    // `Darma` here is `Df + man`, so the uttarapada has two terms.
    let Darma = krdanta(&[], &d("Df\\Y", Bhvadi), Unadi::man);
    let ucCitti = krdanta(&["ud"], &d("Ci\\di~^r", Rudhadi), Krt::ktin);
    assert_has_artha_bahuvrihi(
        &ucCitti,
        &Darma,
        SamasaArtha::Samjnayam,
        // 2.2.24.1 may delete the dhatu and the krt after the prAdi `ud`.
        &["ucCittiDarman", "udDarman"],
    );
}

#[test]
#[allow(non_snake_case)]
fn kvip_sup_tests() {
    // This validates that after applying kvip pratyaya on
    // 3.2.178 varttika cases that the "sup" forms are as expected
    // 3.2.178 - DI (not nadI-samjna)
    let DyE = krdanta(&[], &d("DyE\\", Divadi), Krt::kvip);
    assert_has_sup_1p(&DyE, Stri, &["DiyaH"]);
    assert_has_sup_1d(&DyE, Stri, &["DiyO"]);
    assert_has_sup_2p(&DyE, Stri, &["DiyaH"]);
    assert_has_sup_4s(&DyE, Stri, &["DiyE", "Diye"]);
    assert_has_sup_5s(&DyE, Stri, &["DiyAH", "DiyaH"]);
    assert_has_sup_6s(&DyE, Stri, &["DiyAH", "DiyaH"]);
    assert_has_sup_6p(&DyE, Stri, &["DInAm", "DiyAm"]);
    assert_has_sup_7s(&DyE, Stri, &["DiyAm", "Diyi"]);

    // 3.2.178 - jagat
    let gam = krdanta(&[], &d("ga\\mx~", Bhvadi), Krt::kvip);
    assert_has_sup_1d(&gam, Napumsaka, &["jagatI"]);
    assert_has_sup_1p(&gam, Napumsaka, &["jaganti"]);
    assert_has_sup_6p(&gam, Napumsaka, &["jagatAm"]);
    assert_has_sup_7s(&gam, Napumsaka, &["jagati"]);

    // Forms for sena+nI+kvip (upapada_krdanta)
    let ni = d("RI\\Y", Bhvadi);
    let senani = upapada_krdanta("senA", &[], &ni, Krt::kvip);
    assert_has_sup_1d(&senani, Pum, &["senAnyO"]);
    assert_has_sup_6p(&senani, Pum, &["senAnyAm"]);
    assert_has_sup_7s(&senani, Pum, &["senAnyAm"]);
}

#[test]
fn eka_dvi_as_sarvanama() {
    assert_has_sup_4s("eka", Pum, &["ekasmE"]);
    assert_has_sup_4s("eka", Stri, &["ekasyE"]);
    assert_has_sup_4d("dvi", Pum, &["dvAByAm"]);
    assert_has_sup_1d("dvi", Pum, &["dvO"]);
    assert_has_sup_1d("dvi", Stri, &["dve"]);
    assert_has_sup_1d("dvi", Napumsaka, &["dve"]);
    assert_has_sup_2p("tri", Napumsaka, &["trIRi"]);
    assert_has_sup_1p("tri", Napumsaka, &["trIRi"]);
}

#[test]
fn eka_sarvanama_trace_uses_1_1_27() {
    let args = pada("eka", Pum, Vibhakti::Caturthi, Vacana::Eka);
    let prakriyas = Vyakarana::new().derive_subantas(&args);
    let p = prakriyas
        .iter()
        .find(|p| p.text() == "ekasmE")
        .expect("ekasmE should be generated");
    let count = |code| {
        p.history()
            .iter()
            .filter(|s| s.rule().code() == code)
            .count()
    };
    assert_eq!(count("1.1.23"), 1);
    assert_eq!(count("1.1.27"), 1);
}

#[test]
fn kvip_bru() {
    let br_u = create_krdanta("vAc", &[], &d("brUY", Adadi), Krt::kvip);
    assert_has_sup_1s(&br_u, Stri, &["vAk"]);
}

#[test]
fn kvip_stha() {
    let br_u = create_krdanta("sTA", &[], &d("zWA\\", Bhvadi), Krt::kvip);
    assert_has_sup_1s(&br_u, Stri, &["sTAH"]);
}
#[test]
fn vadha_adesha_ashirlin_only_2_4_42() {
    let han = d("ha\\na~", Adadi);
    assert_has_ta_k(&["vi"], &han, VidhiLin, &["vihanyeta"]); // No replacement
    assert_has_ta_k(&["vi"], &han, AshirLin, &["vivaDizIzwa"]); // vadha-adesha
}
#[test]
fn gam_pra_sam_in_sani() {
    let sani_pra_gam = create_krdanta("prajigamizu", &["pra"], &san(&d("ga\\mx~", Bhvadi)), Krt::u);
    let sani_sam_gam = krdanta(&["sam"], &san(&d("ga\\mx~", Bhvadi)), Krt::u);
    assert_has_sup_1s(&sani_pra_gam, Pum, &["prajigamizuH"]);
    assert_has_sup_1s(&sani_sam_gam, Pum, &["saYjigaMsuH", "saYjigamizuH"]);
}
#[test]
fn gupa_yanluk_satf_sanac() {
    let gupa_satf = krdanta(&[], &yan_luk(&d("gupa~\\", Bhvadi)), Krt::Satf);
    assert_has_sup_1s(&gupa_satf, Pum, &["jugupsan"]);
    let gupa_sanach = krdanta(&[], &yan_luk(&d("gupa~\\", Bhvadi)), Krt::SAnac);
    assert_has_sup_1s(&gupa_sanach, Pum, &[]);
}
// AN + han + kvip
//
// 6.4.15 would normally lengthen the upadha of an anunasika-final dhatu.
// But per varttika (modeled as 6.4.15.1 in the implementation), `han` is
// exempt here, so we expect Ahan (not AhAn).
#[test]
fn aa_han_kvip_dirgha() {
    let han = d("ha\\na~", Adadi);
    assert_has_krdanta(&["AN"], &han, Krt::kvip, &["Ahan"]);
}

#[test]
fn han_kvip_test() {
    let vftrahan = upapada_krdanta("vftra", &[], &d("ha\\na~", Adadi), Krt::kvip);
    // prathamA
    assert_has_sup_1s(&vftrahan, Pum, &["vftrahA"]);
    assert_has_sup_1d(&vftrahan, Pum, &["vftrahaRO"]);
    assert_has_sup_1p(&vftrahan, Pum, &["vftrahaRaH"]);
    // dvitIyA
    assert_has_sup_2s(&vftrahan, Pum, &["vftrahaRam"]);
    assert_has_sup_2d(&vftrahan, Pum, &["vftrahaRO"]);
    assert_has_sup_2p(&vftrahan, Pum, &["vftraGnaH"]);
    // tftIyA
    assert_has_sup_3s(&vftrahan, Pum, &["vftraGnA"]);
    assert_has_sup_3d(&vftrahan, Pum, &["vftrahaByAm"]);
    assert_has_sup_3p(&vftrahan, Pum, &["vftrahaBiH"]);
    // caturTI
    assert_has_sup_4s(&vftrahan, Pum, &["vftraGne"]);
    assert_has_sup_4d(&vftrahan, Pum, &["vftrahaByAm"]);
    assert_has_sup_4p(&vftrahan, Pum, &["vftrahaByaH"]);
    // paYcamI
    assert_has_sup_5s(&vftrahan, Pum, &["vftraGnaH"]);
    assert_has_sup_5d(&vftrahan, Pum, &["vftrahaByAm"]);
    assert_has_sup_5p(&vftrahan, Pum, &["vftrahaByaH"]);
    // zazWI
    assert_has_sup_6s(&vftrahan, Pum, &["vftraGnaH"]);
    assert_has_sup_6d(&vftrahan, Pum, &["vftraGnoH"]);
    assert_has_sup_6p(&vftrahan, Pum, &["vftraGnAm"]);
    // saptamI
    assert_has_sup_7s(&vftrahan, Pum, &["vftraGni", "vftrahaRi"]);
    assert_has_sup_7d(&vftrahan, Pum, &["vftraGnoH"]);
    assert_has_sup_7p(&vftrahan, Pum, &["vftrahasu"]);
    // samboDana
    assert_has_sup_ss(&vftrahan, Pum, &["vftrahan"]);
    assert_has_sup_sd(&vftrahan, Pum, &["vftrahaRO"]);
    assert_has_sup_sp(&vftrahan, Pum, &["vftrahaRaH"]);
}

#[test]
fn kvip_han_stem() {
    let han = create_krdanta("han", &[], &d("ha\\na~", Adadi), Krt::kvip);
    assert_has_sup_ss(&han, Pum, &["han"]);
}

#[test]
fn satf_yanluk_mat_voc() {
    let ma = d("mA\\", Adadi).with_sanadi(&[Sanadi::yaNluk]);
    let mamat = krdanta(&[], &ma, Krt::Satf);
    assert_has_sup_ss(&mamat, Pum, &["mAmat"]);
}

#[test]
fn satf_yanluk_hat_voc() {
    let mah = d("ma\\ha~", Bhvadi).with_sanadi(&[Sanadi::yaNluk]);
    let mamahat = krdanta(&[], &mah, Krt::Satf);
    assert_has_sup_ss(&mamahat, Pum, &["mAmahat"]);
}

#[test]
fn likhitva() {
    assert_has_krdanta(
        &[],
        &d("liKa~\\", Tudadi),
        Krt::ktvA,
        &["leKitvA", "liKitvA"],
    );
}

#[test]
#[allow(non_snake_case)]
fn test_can_skip_at_agama_for_eDa() {
    assert_has_tinantas!(
        &[],
        &nic(&d("eDa~\\", Bhvadi)),
        Lun,
        Purusha::Prathama,
        Vacana::Eka,
        true, // skip_at_agama = true for mAN
        &["idiDat", "idiData"]
    );
}

#[test]
#[allow(non_snake_case)]
fn test_asa_nic_lun() {
    let i = d("asa~^", Bhvadi);
    assert_has_tinantas!(
        &[],
        &nic(&i),
        Lun,
        Purusha::Prathama,
        Vacana::Eka,
        &["Asisat", "Asisata"]
    );
    assert_has_tinantas!(
        &[],
        &nic(&d("UrRuY", Adadi)),
        Lun,
        Purusha::Prathama,
        Vacana::Eka,
        true, // skip_at_agama = true for mAN
        &["urRInavat", "urRInavata"]
    );
}

#[test]
fn dhan_usi() {
    let dhanus = krdanta(&[], &d("Dana~", Juhotyadi), Unadi::usi);
    assert_has_sup_1p(&dhanus, Napumsaka, &["DanUMzi"]);
}

#[test]
#[allow(non_snake_case)]
fn kyac_aSana_test() {
    // assert_has_krdanta(&[], &d("aSa~", Bhvadi), Krt::lyuw, &["aSana"]);
    let x = krdanta(&[], &d("aSa~", Bhvadi), Krt::lyuw);
    let y = Box::from(x);
    // assert_has_tip(&[], &kyac(Pratipadika::Krdanta(Box::from(x))), Lat, &["aSanIyati"]);
    assert_has_krdanta(
        &[],
        &kyac(Pratipadika::Krdanta(y.clone())),
        Krt::kvip,
        &["aSanI", "aSanA"],
    );
    assert_has_krdanta(
        &[],
        &kyac(Pratipadika::Krdanta(y.clone())),
        Krt::a,
        &["aSanIyA", "aSanAyA"],
    );
}

#[test]
#[allow(non_snake_case)]
fn test_nama_dhatu_Ric() {
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("dfQa"), Some(Sanadi::Ric)),
        Lat,
        &["draQayati"],
    );
    let bahu = Dhatu::nama(phit("bahu"), Some(Sanadi::Ric));
    assert_has_tip(&[], &bahu, Lat, &["bahayati", "BAvayati"]);
    assert_has_tip(&["pra"], &bahu, Lat, &["prabahayati", "praBAvayati"]);
    let krta = Dhatu::nama(phit("kfta"), Some(Sanadi::Ric));
    assert_has_tip(&[], &krta, Lat, &["kftayati"]);
}

#[test]
#[allow(non_snake_case)]
fn kaumudi_2677__test() {
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("priya"), Some(Sanadi::Ric)),
        Lat,
        &["prApayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("sTira"), Some(Sanadi::Ric)),
        Lat,
        &["sTApayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("sTUla"), Some(Sanadi::Ric)),
        Lat,
        &["sTavayati"],
    );
    // 6.4.156: forms follow the izWan forms (davizWa, yavizWa, ...) by vA 6.4.155.1.
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("dUra"), Some(Sanadi::Ric)),
        Lat,
        &["davayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("yuvan"), Some(Sanadi::Ric)),
        Lat,
        &["yavayati", "kanayati"],
    );
    // 5.3.64 applies to `alpa` as well as `yuvan`.
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("alpa"), Some(Sanadi::Ric)),
        Lat,
        &["alpayati", "kanayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("hrasva"), Some(Sanadi::Ric)),
        Lat,
        &["hrasayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("kzipra"), Some(Sanadi::Ric)),
        Lat,
        &["kzepayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("kzudra"), Some(Sanadi::Ric)),
        Lat,
        &["kzodayati"],
    );

    assert_has_tip(
        &[],
        &Dhatu::nama(phit("tvam"), Some(Sanadi::Ric)),
        Lat,
        &["tvApayati", "tvAdayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("aham"), Some(Sanadi::Ric)),
        Lat,
        &["mApayati", "mAdayati"],
    );

    // Balamanorama on 3.1.21 (nama-dhatu with Ric, via vA 6.4.155.1): Lat forms.
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("sPira"), Some(Sanadi::Ric)),
        Lat,
        &["sPApayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("bahula"), Some(Sanadi::Ric)),
        Lat,
        &["baMhayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("dIrGa"), Some(Sanadi::Ric)),
        Lat,
        &["drAGayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("vfndAraka"), Some(Sanadi::Ric)),
        Lat,
        &["vfndayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("pfTu"), Some(Sanadi::Ric)),
        Lat,
        &["praTayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("mfdu"), Some(Sanadi::Ric)),
        Lat,
        &["mradayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("BfSa"), Some(Sanadi::Ric)),
        Lat,
        &["BraSayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("kfSa"), Some(Sanadi::Ric)),
        Lat,
        &["kraSayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("dfQa"), Some(Sanadi::Ric)),
        Lat,
        &["draQayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("bAQa"), Some(Sanadi::Ric)),
        Lat,
        &["sADayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("antika"), Some(Sanadi::Ric)),
        Lat,
        &["nedayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("guru"), Some(Sanadi::Ric)),
        Lat,
        &["garayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("tfpra"), Some(Sanadi::Ric)),
        Lat,
        &["trapayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("uru"), Some(Sanadi::Ric)),
        Lat,
        &["varayati", "vArayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("vfdDa"), Some(Sanadi::Ric)),
        Lat,
        &["varzayati", "jyApayati"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("bahu"), Some(Sanadi::Ric)),
        Lat,
        &["bahayati", "BAvayati"],
    );

    // Tattvabodhini on 3.1.21: Lun forms.
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("sTUla"), Some(Sanadi::Ric)),
        Lun,
        &["atusTavat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("dUra"), Some(Sanadi::Ric)),
        Lun,
        &["adUdavat"],
    );
    // TODO(3.1.21): the engine gives `ayIyavat` for the `yav` stem, not the text's `ayUyavat`.
    // at https://sanskritdocuments.org/learning_tools/ashtadhyayi/vyakhya/3/3.1.21.htm
    // assert_has_tip(&[], &Dhatu::nama(phit("yuvan"), Some(Sanadi::Ric)), Lun, &["ayUyavat", "acIkanat"]);
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("antika"), Some(Sanadi::Ric)),
        Lun,
        &["aninedat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("bAQa"), Some(Sanadi::Ric)),
        Lun,
        &["asasADat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("vfdDa"), Some(Sanadi::Ric)),
        Lun,
        &["ajijyapat", "avavarzat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("priya"), Some(Sanadi::Ric)),
        Lun,
        &["apiprapat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("sTira"), Some(Sanadi::Ric)),
        Lun,
        &["atisTapat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("sPira"), Some(Sanadi::Ric)),
        Lun,
        &["apisPapat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("uru"), Some(Sanadi::Ric)),
        Lun,
        &["avIvarat"],
    );
    // The text prints `ababahat`; the anusvara of `baMh` is kept here.
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("bahula"), Some(Sanadi::Ric)),
        Lun,
        &["ababaMhat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("guru"), Some(Sanadi::Ric)),
        Lun,
        &["ajIgarat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("tfpra"), Some(Sanadi::Ric)),
        Lun,
        &["atitrapat"],
    );
    // TODO(3.1.21): the engine gives `adidraGat`; the text has `adadrAGat` (7.4.1 should not
    // shorten the `A` of `drAG`) at https://sanskritdocuments.org/learning_tools/ashtadhyayi/vyakhya/3/3.1.21.htm
    // assert_has_tip(&[], &Dhatu::nama(phit("dIrGa"), Some(Sanadi::Ric)), Lun, &["adadrAGat"]);
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("vfndAraka"), Some(Sanadi::Ric)),
        Lun,
        &["avavfndat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("pfTu"), Some(Sanadi::Ric)),
        Lun,
        &["apipraTat", "apapraTat"],
    );
    assert_has_tip(
        &[],
        &Dhatu::nama(phit("BfSa"), Some(Sanadi::Ric)),
        Lun,
        &["abaBraSat"],
    );
}

#[test]
#[allow(non_snake_case)]
fn sutra_3_3_104_zidBidadi() {
    let laBa = krdanta(&[], &d("qula\\Ba~\\z", Bhvadi), Krt::aN);
    assert_has_sup_1s(&laBa, Stri, &["lamBA"]);
    let bhidA = krdanta(&[], &d("Bi\\di~^r", Rudhadi), Krt::aN);
    assert_has_sup_1s(&bhidA, Stri, &["BidA"]);
    let kzipA = krdanta(&[], &d("kzi\\pa~", Tudadi), Krt::aN);
    assert_has_sup_1s(&kzipA, Stri, &["kzipA"]);
    let meDA = krdanta(&[], &d("meDf~^", Bhvadi), Krt::aN);
    assert_has_sup_1s(&meDA, Stri, &["meDA"]);
    let vidA = krdanta(&[], &d("vida~", Adadi), Krt::aN);
    assert_has_sup_1s(&vidA, Stri, &["vidA"]);
    let cUqA = krdanta(&[], &d("cula~", Curadi), Krt::aN);
    assert_has_sup_1s(&cUqA, Stri, &["cUqA"]);
}

/// A mit dhatu before Ric: 6.4.92 shortens the vrddhi of 7.2.116 (kzapayati, jijYapayizati), and
/// a Rit pratyaya after the Ric gives vrddhi again once the Ric is removed (yAmI, kzApI).
#[test]
fn mit_dhatu_with_nic_hrasva_and_vrddhi() {
    let yamin = krdanta(
        &[],
        &d("ya\\ma~", Bhvadi).with_sanadi(&[Sanadi::Ric]),
        Krt::Rini,
    );
    assert_has_sup_1s(&yamin, Pum, &["yAmI"]);
    assert_has_tip(
        &[],
        &san(&d("jYapa~", Curadi)),
        Lat,
        &["jYIpsati", "jijYapayizati"],
    );
    // kzE takes `pu~k` before the Ric: 6.4.92 shortens `kzA + p` and 7.2.116 lengthens it again
    // for `Rini` after the Ric is removed.
    #[allow(non_snake_case)]
    let kzE = d("kzE\\", Bhvadi).with_sanadi(&[Sanadi::Ric]);
    let kzapin = krdanta(&[], &kzE, Krt::Rini);
    assert_has_sup_1s(&kzapin, Pum, &["kzApI"]);
    assert_has_tip(&[], &kzE, Lat, &["kzapayati"]);
}

#[test]
#[allow(non_snake_case)]
fn nistha_is_asiddha_in_a_namadhatu() {
    // `na` of 8.2.44 is asiddha for 7.4.33, which must see `lUta` and give `lUtI`.
    let lUna = Pratipadika::from(krdanta(&[], &d("lUY", Kryadi), Krt::kta));
    assert_has_tip(&[], &kyac(lUna.clone()), Lat, &["lUnIyati"]);

    let tinanta = Tinanta::builder()
        .dhatu(kyac(lUna))
        .lakara(Lakara::Lat)
        .prayoga(Prayoga::Kartari)
        .purusha(Purusha::Prathama)
        .vacana(Vacana::Eka)
        .build()
        .expect("ok");
    let prakriyas = Vyakarana::new().derive_tinantas(&tinanta);
    assert!(!prakriyas.is_empty());
    for p in prakriyas {
        let position = |code| p.history().iter().position(|s| s.rule().code() == code);
        assert!(position("7.4.33").expect("ok") < position("8.2.44").expect("ok"));
    }

    // Each optional form of the base reaches the namadhatu.
    let klishta = Pratipadika::from(krdanta(&[], &d("kliSU~", Kryadi), Krt::kta));
    assert_has_tip(&[], &kyac(klishta), Lat, &["kliSitIyati", "klizwIyati"]);
}

#[test]
#[allow(non_snake_case)]
fn namadhatu_of_a_krdanta_with_a_pada_or_no_derivation() {
    // `Satf` replaces a parasmaipada lakara, so the ubhayapada `lUY` still gives `lunan`.
    let lunat = Pratipadika::from(krdanta(&[], &d("lUY", Kryadi), Krt::Satf));
    assert_has_tip(&[], &kyac(lunat), Lat, &["lunatyati"]);

    // `Satf` cannot follow an atmanepada-only dhatu such as `eDa~\`, alone or in a namadhatu.
    let edh = d("eDa~\\", Bhvadi);
    assert_has_krdanta(&[], &edh, Krt::Satf, &[]);
    let edhat = Pratipadika::from(krdanta(&[], &edh, Krt::Satf));
    assert_has_tip(&[], &kyac(edhat), Lat, &[]);

    // `yat` does not follow a consonant-final dhatu, so there is nothing to derive. The
    // namadhatu must give no forms and must not panic.
    let pacya = Pratipadika::from(krdanta(&[], &d("qupa\\ca~^z", Bhvadi), Krt::yat));
    assert_has_tip(&[], &kyac(pacya), Lat, &[]);
}

#[test]
fn idam_neuter_plural() {
    // 7.2.109 applies even after 7.1.72 has added num.
    assert_has_sup_1p("idam", Napumsaka, &["imAni"]);
    assert_has_sup_2p("idam", Napumsaka, &["imAni"]);

    assert_has_sup_1s("idam", Napumsaka, &["idam"]);
    assert_has_sup_1d("idam", Napumsaka, &["ime"]);
    assert_has_sup_2d("idam", Napumsaka, &["ime"]);
    assert_has_sup_3p("idam", Napumsaka, &["eBiH"]);
    assert_has_sup_7p("idam", Napumsaka, &["ezu"]);
}

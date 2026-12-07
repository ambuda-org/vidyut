extern crate test_utils;
use test_utils::*;
use vidyut_prakriya::args::BaseKrt as Krt;
use vidyut_prakriya::args::Gana::*;
use vidyut_prakriya::args::Taddhita as T;
use vidyut_prakriya::args::{
    Linga, Pratipadika, Samasa, SamasaArtha, SamasaType, Slp1String, Subanta, Vacana, Vibhakti,
};

#[test]
fn sutra_2_2_6() {
    assert_has_avyaya_tatpurusha("naY", "brAhmaRa", &["abrAhmaRa"]);
    assert_has_avyaya_tatpurusha("naY", "vfzala", &["avfzala"]);
}

#[test]
fn sutra_2_2_8() {
    assert_has_sasthi_tatpurusha("rAjan", "puruza", &["rAjapuruza"]);
    assert_has_sasthi_tatpurusha("brAhmaRa", "kambala", &["brAhmaRakambala"]);
}

#[test]
fn krdanta_members_do_not_share_their_artha() {
    // A lyuw or GaY is in the sense of an action (3.3.115, 3.3.18). That artha must not stop the
    // next member from adding its own krt. Here, the varac of `ISa~\` has a different artha.
    let isvara = krdanta(&[], &d("ISa~\\", Adadi), Krt::varac);
    for (first, expected) in [(Krt::lyuw, "BavaneSvara"), (Krt::GaY, "BAveSvara")] {
        let bhu = krdanta(&[], &d("BU", Bhvadi), first);
        assert_has_samasas(&tatpurusha(&bhu, &isvara, Vibhakti::Sasthi), &[expected]);
    }

    // Krts that have no artha rule are not affected.
    let bhuta = krdanta(&[], &d("BU", Bhvadi), Krt::kta);
    assert_has_samasas(
        &tatpurusha(&bhuta, &isvara, Vibhakti::Sasthi),
        &["BUteSvara"],
    );
}

#[test]
fn sasthi_tatpurusha_with_a_tfc_first_member() {
    // The sup of the first member is elided, so there is no sup left for 6.1.111 to act on.
    let karty = krdanta(&[], &d("qukfY", Tanadi), Krt::tfc);
    let isvara = krdanta(&[], &d("ISa~\\", Adadi), Krt::varac);
    assert_has_samasas(
        &tatpurusha(&karty, "ISvara", Vibhakti::Sasthi),
        &["karitrISvara"],
    );
    assert_has_samasas(
        &tatpurusha(&karty, &isvara, Vibhakti::Sasthi),
        &["karitrISvara"],
    );
}

#[test]
fn bahuvrihi_keeps_the_s_of_sis_before_a_vowel_initial_member() {
    // 6.1.87 removes the `a` of `ta` before 8.3.60 can run. The `s` of `Sis` must still become
    // `z` (Sizwezwa), and must not be deleted by 8.2.29 as if `t` were pada-final.
    let shista = krdanta(&[], &d("SAsu~", Adadi), Krt::kta);
    let ishta = krdanta(&[], &d("izu~", Tudadi), Krt::kta);
    assert_has_samasas(
        &bahuvrihi(&shista, &ishta, false),
        &["Sizwezwa", "Sizwezwaka"],
    );
    assert_has_samasas(
        &bahuvrihi(&shista, "indra", false),
        &["Sizwendra", "Sizwendraka"],
    );
    assert_has_samasas(
        &bahuvrihi(&shista, "uzRa", false),
        &["SizwozRa", "SizwozRaka"],
    );
    // Unchanged cases.
    assert_has_samasas(
        &bahuvrihi(&shista, "rAma", false),
        &["SizwarAma", "SizwarAmaka"],
    );
    assert_has_samasas(
        &bahuvrihi(&shista, "agni", false),
        &["SizwAgni", "SizwAgnika"],
    );
}

#[test]
fn sasthi_tatpurusha_deletes_n_before_vowel_sandhi() {
    // 8.2.7 deletes the `n` before the vowel sandhi (6.1.87, 6.1.101) can apply.
    assert_has_sasthi_tatpurusha("rAjan", "indra", &["rAjendra"]);
    assert_has_sasthi_tatpurusha("rAjan", "fzi", &["rAjarzi"]);
    assert_has_sasthi_tatpurusha("yogin", "ISvara", &["yogISvara"]);
    assert_has_sasthi_tatpurusha("yogin", "indra", &["yogIndra"]);
    // No vowel follows, so only 8.2.7 applies.
    assert_has_sasthi_tatpurusha("rAjan", "puruza", &["rAjapuruza"]);
}

#[test]
fn sutra_2_2_24() {
    assert_has_bahuvrihi_no_kap("UQa", "raTa", &["UQaraTa"]);
    assert_has_bahuvrihi_no_kap("upagfta", "paSu", &["upagftapaSu"]);
    assert_has_bahuvrihi_no_kap("udDfta", "odana", &["udDftOdana"]);
    assert_has_bahuvrihi_no_kap("citra", "go", &["citragu"]);
    assert_has_bahuvrihi_no_kap("naY", "putra", &["aputra"]);
}

#[test]
fn sutra_2_2_24_v2() {
    // More than two members (*anekam*).
    assert_has_bahuvrihi_of_no_kap(&["dIrGa", "bAhu", "kuRqala"], &["dIrGabAhukuRqala"]);

    // 2.2.24.2: the astyartha member may be deleted after `naY`.
    assert_has_bahuvrihi_of_no_kap(
        &["naY", "vidyamAna", "putra"],
        &["aputra", "avidyamAnaputra"],
    );
    assert_has_bahuvrihi_of_no_kap(
        &["naY", "vidyamAna", "udara"],
        &["anudara", "avidyamAnodara"],
    );

    assert_has_bahuvrihi_of_no_kap(&["puzkara", "iva", "akzan"], &["puzkarAkza"]);
}

/// Returns a bahuvrihi with no *kap* whose members are in the prathama bahuvacana.
fn bahuvrihi_of_padas(padas: Vec<Subanta>) -> Samasa {
    Samasa::builder()
        .padas(padas)
        .samasa_type(SamasaType::Bahuvrihi)
        .build()
        .unwrap()
        .with_artha(SamasaArtha::Samjnayam)
}

fn prathama_bahu(p: impl Into<Pratipadika>, linga: Linga) -> Subanta {
    Subanta::new(p.into(), linga, Vibhakti::Prathama, Vacana::Bahu)
}

fn basic(text: &str) -> Pratipadika {
    Pratipadika::basic(Slp1String::from(text).expect("ok"))
}

#[test]
fn sutra_2_2_24_v1() {
    let pat = d("patx~", Bhvadi);

    // A dhatuja member after a prAdi member may be deleted: pra patita parRa.
    let patita = krdanta(&[], &pat, Krt::kta);
    let pra = Subanta::avyaya(basic("pra"));
    let samasa = bahuvrihi_of_padas(vec![
        pra.clone(),
        prathama_bahu(patita.clone(), Linga::Pum),
        prathama_bahu(basic("parRa"), Linga::Napumsaka),
    ]);
    assert_has_samasas(&samasa, &["praparRa", "prapatitaparRa"]);

    // The dhatu has the prAdi as an upasarga: only the dhatu and the krt are deleted.
    let prapatita = krdanta(&["pra"], &pat, Krt::kta);
    let samasa = bahuvrihi_of_padas(vec![
        prathama_bahu(prapatita, Linga::Pum),
        prathama_bahu(basic("parRa"), Linga::Napumsaka),
    ]);
    assert_has_samasas(&samasa, &["praparRa", "prapatitaparRa"]);

    // No prAdi first member.
    let samasa = bahuvrihi_of_padas(vec![
        prathama_bahu(basic("kumBa"), Linga::Pum),
        prathama_bahu(patita.clone(), Linga::Pum),
        prathama_bahu(basic("parRa"), Linga::Napumsaka),
    ]);
    assert_has_samasas(&samasa, &["kumBapatitaparRa"]);

    // The second member is not a krdanta.
    let samasa = bahuvrihi_of_padas(vec![
        pra,
        prathama_bahu(basic("kuRqala"), Linga::Napumsaka),
        prathama_bahu(basic("parRa"), Linga::Napumsaka),
    ]);
    assert_has_samasas(&samasa, &["prakuRqalaparRa"]);

    // A krdanta with no upasarga has nothing to keep.
    let samasa = bahuvrihi_of_padas(vec![
        prathama_bahu(patita, Linga::Pum),
        prathama_bahu(basic("parRa"), Linga::Napumsaka),
    ]);
    assert_has_samasas(&samasa, &["patitaparRa"]);
}

/// A bahuvrihi of `saha` and a pada in `vibhakti`.
fn saha_bahuvrihi(uttara: &str, vibhakti: Vibhakti) -> Samasa {
    Samasa::builder()
        .padas(vec![
            Subanta::avyaya(basic("saha")),
            Subanta::new(basic(uttara), Linga::Pum, vibhakti, Vacana::Eka),
        ])
        .samasa_type(SamasaType::Bahuvrihi)
        .build()
        .unwrap()
}

/// Checks that every derivation of `samasa` uses `used` and does not use `unused`.
fn assert_samasa_rules(samasa: &Samasa, used: &str, unused: &str) {
    let prakriyas = vidyut_prakriya::Vyakarana::new().derive_samasas(samasa);
    assert!(!prakriyas.is_empty());
    for p in &prakriyas {
        let has = |code: &str| p.history().iter().any(|s| s.rule().code() == code);
        assert!(has(used), "{} does not use {used}", p.text());
        assert!(!has(unused), "{} uses {unused}", p.text());
    }
}

#[test]
fn sutra_2_2_28() {
    let samasa = saha_bahuvrihi("putra", Vibhakti::Trtiya);
    assert_has_samasas(
        &samasa,
        &["saputra", "sahaputra", "saputraka", "sahaputraka"],
    );
    assert_samasa_rules(&samasa, "2.2.28", "2.2.24");

    let samasa = saha_bahuvrihi("CAtra", Vibhakti::Trtiya);
    assert_has_samasas(
        &samasa,
        &["sacCAtra", "sahacCAtra", "sacCAtraka", "sahacCAtraka"],
    );
    assert_samasa_rules(&samasa, "2.2.28", "2.2.24");

    // The second pada is not in the third vibhakti.
    let samasa = saha_bahuvrihi("putra", Vibhakti::Prathama);
    assert_samasa_rules(&samasa, "2.2.24", "2.2.28");
}

#[test]
fn sutra_2_2_29() {
    assert_has_dvandva(&["plakza", "nyagroDa"], &["plakzanyagroDa"]);
    assert_has_dvandva(&["Dava", "Kadira", "palASa"], &["DavaKadirapalASa"]);
    assert_has_samahara_dvandva(&["vAc", "tvac"], &["vAktvaca"]);
    assert_has_samahara_dvandva(&["vAc", "dfzad"], &["vAgdfzada"]);
}

/// Returns a tatpurusha of an avyaya pratipadika and a krdanta in `ktvA`.
fn gati_samasa(first: impl Into<SafePratipadika>, dhatu: &vidyut_prakriya::args::Dhatu) -> Samasa {
    Samasa::builder()
        .padas(vec![
            Subanta::avyaya(first.into().0),
            Subanta::avyaya(krdanta(&[], dhatu, Krt::ktvA)),
        ])
        .samasa_type(SamasaType::Tatpurusha)
        .build()
        .unwrap()
}

#[test]
fn sutra_2_2_18_with_gati_from_1_4_61() {
    let kr = d("qukf\\Y", Tanadi);
    let bhu = d("BU", Bhvadi);

    // cvi-anta
    let sukli = taddhitanta("Sukla", T::cvi);
    assert_has_samasas(&gati_samasa(&sukli, &kr), &["SuklIkftya"]);
    assert_has_samasas(&gati_samasa(&sukli, &bhu), &["SuklIBUya"]);

    // UryAdi
    let urikftya = gati_samasa(
        vidyut_prakriya::args::Pratipadika::avyaya("UrI".try_into().unwrap()),
        &kr,
    );
    assert_has_samasas(&urikftya, &["UrIkftya"]);

    // Upasargas are unchanged.
    let prakftya = gati_samasa(
        vidyut_prakriya::args::Pratipadika::avyaya("pra".try_into().unwrap()),
        &kr,
    );
    assert_has_samasas(&prakftya, &["prakftya"]);

    // Not a gati: no cvi.
    let shukla = vidyut_prakriya::args::Pratipadika::avyaya("Sukla".try_into().unwrap());
    assert_has_samasas(&gati_samasa(shukla, &bhu), &[]);
}

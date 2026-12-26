extern crate test_utils;
use test_utils::*;
use vidyut_prakriya::args::BaseKrt as Krt;
use vidyut_prakriya::args::Gana::*;
use vidyut_prakriya::args::Lakara::*;
use vidyut_prakriya::args::Linga::*;
use vidyut_prakriya::args::SamasaArtha;
use vidyut_prakriya::args::StriArtha;
use vidyut_prakriya::args::Taddhita as T;
use vidyut_prakriya::args::TaddhitaArtha::*;
use vidyut_prakriya::args::Vibhakti::{Saptami, Sasthi, Trtiya};
use vidyut_prakriya::args::{
    Krdanta, Pratipadika, Samasa, SamasaType, Slp1String, Stryanta, Subanta, Vacana, Vibhakti,
};

#[test]
fn skip_sutra_6_3_1() {}

#[test]
fn sutra_6_3_2() {
    let mukta = create_krdanta("mukta", &[], &d("mu\\cx~^", Tudadi), Krt::kta);
    let agata = create_krdanta("Agata", &["AN"], &d("ga\\mx~", Bhvadi), Krt::kta);
    assert_has_panchami_tatpurusha("stoka", &mukta, &["stokAnmukta"]);
    assert_has_panchami_tatpurusha("alpa", &mukta, &["alpAnmukta"]);
    assert_has_panchami_tatpurusha("antika", &agata, &["antikAdAgata"]);
    assert_has_panchami_tatpurusha("aByASa", &agata, &["aByASAdAgata"]);
    assert_has_panchami_tatpurusha("dUra", &agata, &["dUrAdAgata"]);
    assert_has_panchami_tatpurusha("viprakfzwa", &agata, &["viprakfzwAdAgata"]);
    assert_has_panchami_tatpurusha("kfcCra", &mukta, &["kfcCrAnmukta"]);
}

#[test]
fn sutra_6_3_3() {
    let krta = create_krdanta("kfta", &[], &d("qukf\\Y", Tanadi), Krt::kta);
    assert_has_trtiya_tatpurusha("ojas", &krta, &["ojasAkfta"]);
    assert_has_trtiya_tatpurusha("sahas", &krta, &["sahasAkfta"]);
    assert_has_trtiya_tatpurusha("amBas", &krta, &["amBasAkfta"]);
    assert_has_trtiya_tatpurusha("tamas", &krta, &["tamasAkfta"]);
}

#[test]
fn sutra_6_3_4() {
    let datta = create_krdanta("datta", &[], &d("qudA\\Y", Juhotyadi), Krt::kta);
    assert_has_artha_tatpurusha(
        "manas",
        &datta,
        Trtiya,
        SamasaArtha::Samjnayam,
        &["manasAdatta"],
    );
    // Without saMjYA, there is no aluk.
    assert_has_trtiya_tatpurusha("manas", &datta, &["manodatta"]);
}

#[test]
fn sutra_6_3_5() {
    assert_has_trtiya_tatpurusha("manas", "AjYAyin", &["manasAjYAyin"]);
}

#[test]
fn sutra_6_3_6() {
    let dvitiya = create_artha_taddhita("dvitIya", "dvi", Purana, T::tIya);
    assert_has_trtiya_tatpurusha("Atman", &dvitiya, &["AtmanAdvitIya"]);
    let pancama = create_artha_taddhita("paYcama", "paYcan", Purana, T::qaw);
    assert_has_trtiya_tatpurusha("Atman", &pancama, &["AtmanApaYcama"]);
    // Not before a non-purana word.
    assert_has_trtiya_tatpurusha("Atman", "kfta", &["Atmakfta"]);
}

#[test]
fn sutra_6_3_7() {
    assert_has_caturthi_tatpurusha("Atman", "pada", &["Atmanepada"]);
}

#[test]
fn sutra_6_3_8() {
    assert_has_caturthi_tatpurusha("para", "pada", &["parasmEpada"]);
}

#[test]
fn sutra_6_3_11() {
    assert_has_saptami_tatpurusha("maDya", "guru", &["maDyeguru"]);
}

#[test]
fn sutra_6_3_11_v1() {
    assert_has_saptami_tatpurusha("anta", "guru", &["anteguru"]);
}

#[test]
fn sutra_6_3_9() {
    let samjna = SamasaArtha::Samjnayam;
    assert_has_artha_tatpurusha("tvac", "sAra", Saptami, samjna, &["tvacisAra"]);
    assert_has_artha_tatpurusha("araRya", "tilaka", Saptami, samjna, &["araRyetilaka"]);
    assert_has_artha_tatpurusha("vana", "kiMSuka", Saptami, samjna, &["vanekiMSuka"]);
    assert_has_artha_tatpurusha("kUpa", "piSAcaka", Saptami, samjna, &["kUpepiSAcaka"]);
    // Not after a stem that ends in neither a consonant nor `a`.
    assert_has_artha_tatpurusha("nadI", "kukkuwika", Saptami, samjna, &["nadIkukkuwika"]);
    assert_has_artha_tatpurusha("BUmi", "pASa", Saptami, samjna, &["BUmipASa"]);
}

#[test]
fn sutra_6_3_9_v1() {
    let spfs = create_krdanta("spfS", &[], &d("spf\\Sa~", Tudadi), Krt::kvin);
    assert_has_saptami_tatpurusha("hfd", &spfs, &["hfdispfS"]);
    assert_has_saptami_tatpurusha("div", &spfs, &["divispfS"]);
}

#[test]
fn sutra_6_3_10() {
    let samjna = SamasaArtha::Samjnayam;
    assert_has_artha_tatpurusha("stUpa", "SARa", Saptami, samjna, &["stUpeSARa"]);
    assert_has_artha_tatpurusha("dfzad", "mAzaka", Saptami, samjna, &["dfzadimAzaka"]);
    assert_has_artha_tatpurusha("hala", "dvipadikA", Saptami, samjna, &["haledvipadikA"]);
    assert_has_artha_tatpurusha("hala", "tripadikA", Saptami, samjna, &["haletripadikA"]);
}

#[test]
fn sutra_6_3_12() {
    #[allow(non_snake_case)]
    let kaRWe = |purva: &str, uttara: &str| {
        let purva = Pratipadika::basic(Slp1String::from(purva).expect("ok"));
        let uttara = Pratipadika::basic(Slp1String::from(uttara).expect("ok"));
        Samasa::builder()
            .padas(vec![
                Subanta::new(purva, Pum, Vibhakti::Saptami, Vacana::Eka),
                Subanta::new(uttara, Pum, Vibhakti::Prathama, Vacana::Eka),
            ])
            .samasa_type(SamasaType::Bahuvrihi)
            .build()
            .unwrap()
    };
    assert_has_samasas(&kaRWe("kaRWa", "kAla"), &["kaRWekAla", "kaRWekAlaka"]);
    assert_has_samasas(&kaRWe("uras", "loma"), &["urasiloma", "urasilomaka"]);
    assert_has_samasas(&kaRWe("udara", "maRi"), &["udaremaRi", "udaremaRika"]);
    // Not before `kAma`, and not after `mUrDan`.
    assert_has_samasas(&kaRWe("muKa", "kAma"), &["muKakAma", "muKakAmaka"]);
}

#[test]
fn sutra_6_3_13() {
    let banda = create_krdanta("banDa", &[], &d("banDa~", Kryadi), Krt::GaY);
    assert_has_saptami_tatpurusha("hasta", &banda, &["hastebanDa", "hastabanDa"]);
    assert_has_saptami_tatpurusha("cakra", &banda, &["cakrebanDa", "cakrabanDa"]);
}

#[test]
fn sutra_6_3_14() {
    let rama = create_krdanta("rama", &[], &d("ra\\mu~\\", Bhvadi), Krt::ac);
    let japa = create_krdanta("japa", &[], &d("japa~", Bhvadi), Krt::ac);
    assert_has_saptami_tatpurusha("stamba", &rama, &["stamberama"]);
    assert_has_saptami_tatpurusha("karRa", &japa, &["karRejapa"]);
}

#[test]
fn sutra_6_3_17() {
    assert_has_saptami_tatpurusha("pUrvAhRa", "kAla", &["pUrvAhRekAla", "pUrvAhRakAla"]);
}

#[test]
fn sutra_6_3_17_gha_and_tana() {
    // The `Gha` pratyayas (tarap, tamap)
    assert_has_taddhita("pUrvAhRa", T::tarap, &["pUrvAhRetara", "pUrvAhRatara"]);
    assert_has_taddhita("pUrvAhRa", T::tamap, &["pUrvAhRetama", "pUrvAhRatama"]);
    // `tana` (wyu, wyul)
    assert_has_taddhita("pUrvAhRa", T::wyul, &["pUrvAhRetana", "pUrvAhRatana"]);
    assert_has_taddhita("aparAhRa", T::wyul, &["aparAhRetana", "aparAhRatana"]);
    // Not after a word that is not the name of a time.
    assert_has_taddhita("Sukla", T::tarap, &["Suklatara"]);
}

#[test]
fn sutra_6_3_18() {
    assert_has_saptami_tatpurusha("ga", "Saya", &["geSaya", "gaSaya"]);
    assert_has_saptami_tatpurusha("grAma", "vAsa", &["grAmevAsa", "grAmavAsa"]);
    assert_has_saptami_tatpurusha("grAma", "vAsin", &["grAmevAsin", "grAmavAsin"]);
    // Not for a kala-word.
    assert_has_saptami_tatpurusha("pUrvAhRa", "Saya", &["pUrvAhRaSaya"]);
}

#[test]
fn sutra_6_3_18_v1() {
    let apsu = |vacana: Vacana| {
        let ap = Pratipadika::basic(Slp1String::from("ap").expect("ok"));
        let yoni = Pratipadika::basic(Slp1String::from("yoni").expect("ok"));
        Samasa::builder()
            .padas(vec![
                Subanta::new(ap, Stri, Vibhakti::Saptami, vacana),
                Subanta::new(yoni, Pum, Vibhakti::Prathama, Vacana::Eka),
            ])
            .samasa_type(SamasaType::Tatpurusha)
            .build()
            .unwrap()
    };
    // The vartika keeps the plural `su~` of `ap` (`apsuyoni`).
    assert_has_samasas(&apsu(Vacana::Bahu), &["apsuyoni"]);
}

#[test]
fn sutra_6_3_18_v1_yat_and_matup() {
    assert_has_taddhita("ap", T::yat, &["apsavya"]);
    assert_has_taddhita("ap", T::matup, &["apsumat"]);
}

#[test]
fn sutra_6_3_19() {
    let prajavin = create_krdanta("prajavin", &["pra"], &d("ju", Bhvadi), Krt::ini);
    assert_has_saptami_tatpurusha("sTaRqila", &prajavin, &["sTaRqilaprajavin"]);
    assert_has_saptami_tatpurusha("sANkASya", "siddha", &["sANkASyasiddDa", "sANkASyasiddha"]);
}

#[test]
fn sutra_6_3_15() {
    assert_has_saptami_tatpurusha("prAvfz", "ja", &["prAvfzija"]);
    assert_has_saptami_tatpurusha("Sarad", "ja", &["Saradija"]);
    assert_has_saptami_tatpurusha("kAla", "ja", &["kAleja"]);
    assert_has_saptami_tatpurusha("div", "ja", &["divija"]);
}

#[test]
fn sutra_6_3_16() {
    assert_has_saptami_tatpurusha("varza", "ja", &["varzeja", "varzaja"]);
    assert_has_saptami_tatpurusha("kzara", "ja", &["kzareja", "kzaraja"]);
    assert_has_saptami_tatpurusha("Sara", "ja", &["Sareja", "Saraja"]);
    assert_has_saptami_tatpurusha("vara", "ja", &["vareja", "varaja"]);
}

fn stri_sasthi_tatpurusha(first: &str, second: &str) -> Samasa {
    let first = Pratipadika::basic(Slp1String::from(first).expect("ok"));
    let second = Pratipadika::basic(Slp1String::from(second).expect("ok"));
    Samasa::builder()
        .padas(vec![
            Subanta::new(first, Stri, Vibhakti::Sasthi, Vacana::Eka),
            Subanta::new(second, Pum, Vibhakti::Prathama, Vacana::Eka),
        ])
        .samasa_type(SamasaType::Tatpurusha)
        .build()
        .unwrap()
}

#[test]
fn sutra_6_3_21() {
    let akrosha = SamasaArtha::Akrosha;
    assert_has_artha_tatpurusha("cOra", "kula", Sasthi, akrosha, &["cOrasyakula"]);
    assert_has_artha_tatpurusha("vfzala", "kula", Sasthi, akrosha, &["vfzalasyakula"]);
    // Without ZAkroSa, there is no aluk.
    assert_has_sasthi_tatpurusha("brAhmaRa", "kula", &["brAhmaRakula"]);
}

#[test]
fn sutra_6_3_21_v1() {
    assert_has_sasthi_tatpurusha("vAc", "yukti", &["vAcoyukti"]);
    assert_has_sasthi_tatpurusha("diS", "daRqa", &["diSodaRqa"]);
    assert_has_sasthi_tatpurusha("paSyat", "hara", &["paSyatohara"]);
}

#[test]
fn sutra_6_3_21_v2() {
    // `amuzya` is the genitive of `adas`, which stays in the samasa.
    assert_has_sasthi_tatpurusha("adas", "putra", &["amuzyaputra"]);
    assert_has_sasthi_tatpurusha("adas", "kula", &["amuzyakula"]);
    // AmuzyAyaRa is a derivative of `amuzya` itself (naqAdi, 4.1.99).
    assert_has_artha_taddhita("amuzya", Gotra, T::Pak, &["AmuzyAyaRa"]);
    // AmuzyaputrikA, AmuzyakulikA (5.1.133)
    assert_has_artha_taddhita("amuzyaputra", TasyaBhava, T::vuY, &["Amuzyaputraka"]);
    assert_has_artha_taddhita("amuzyakula", TasyaBhava, T::vuY, &["Amuzyakulaka"]);
    let putrika = create_artha_taddhita("Amuzyaputraka", "amuzyaputra", TasyaBhava, T::vuY);
    assert_has_sup_1s(putrika, Stri, &["AmuzyaputrikA"]);
    let kulika = create_artha_taddhita("Amuzyakulaka", "amuzyakula", TasyaBhava, T::vuY);
    assert_has_sup_1s(kulika, Stri, &["AmuzyakulikA"]);
}

#[test]
fn sutra_6_3_21_v3() {
    let deva = Pratipadika::basic(Slp1String::from("deva").expect("ok"));
    let priya = Pratipadika::basic(Slp1String::from("priya").expect("ok"));
    let samasa = |vacana: Vacana| {
        Samasa::builder()
            .padas(vec![
                Subanta::new(deva.clone(), Pum, Vibhakti::Sasthi, vacana),
                Subanta::new(priya.clone(), Pum, Vibhakti::Prathama, Vacana::Eka),
            ])
            .samasa_type(SamasaType::Tatpurusha)
            .build()
            .unwrap()
    };
    // The test helper hides `devAnAMpriya` (the anusvara form that the optional 8.4.59 keeps),
    // so only the parasavarna form is listed.
    assert_has_samasas(&samasa(Vacana::Bahu), &["devAnAmpriya"]);
    // The aluk needs the genitive plural.
    assert_has_samasas(&samasa(Vacana::Eka), &["devapriya"]);
}

#[test]
fn sutra_6_3_21_v4() {
    let samjna = SamasaArtha::Samjnayam;
    assert_has_artha_tatpurusha("Svan", "Sepa", Sasthi, samjna, &["SunaHSepa", "SunaSSepa"]);
    assert_has_artha_tatpurusha("Svan", "pucCa", Sasthi, samjna, &["SunaHpucCa"]);
    assert_has_artha_tatpurusha("Svan", "lANgUla", Sasthi, samjna, &["SunolANgUla"]);
}

#[test]
fn sutra_6_3_21_v5() {
    assert_has_sasthi_tatpurusha("div", "dAsa", &["divodAsa"]);
}

#[test]
fn sutra_6_3_22() {
    let akrosha = SamasaArtha::Akrosha;
    let args = stri_sasthi_tatpurusha("dAsI", "putra").with_artha(akrosha);
    assert_has_samasas(&args, &["dAsyAHputra", "dAsIputra"]);
    let args = stri_sasthi_tatpurusha("vfzalI", "putra").with_artha(akrosha);
    assert_has_samasas(&args, &["vfzalyAHputra", "vfzalIputra"]);
    // Without ZAkroSa, there is no aluk.
    let args = stri_sasthi_tatpurusha("brAhmaRI", "putra");
    assert_has_samasas(&args, &["brAhmaRIputra"]);
}

#[test]
fn sutra_6_3_23() {
    assert_has_sasthi_tatpurusha("hotf", "putra", &["hotuHputra"]);
    assert_has_sasthi_tatpurusha("hotf", "antevAsin", &["hoturantevAsin"]);
    assert_has_sasthi_tatpurusha("pitf", "putra", &["pituHputra"]);
    assert_has_sasthi_tatpurusha("pitf", "antevAsin", &["piturantevAsin"]);
    // Not after a stem that does not end in `f`, or before another word.
    assert_has_sasthi_tatpurusha("AcArya", "putra", &["AcAryaputra"]);
    assert_has_sasthi_tatpurusha("mAtula", "putra", &["mAtulaputra"]);
    assert_has_sasthi_tatpurusha("hotf", "Dana", &["hotfDana"]);
    assert_has_sasthi_tatpurusha("pitf", "Dana", &["pitfDana"]);
}

#[test]
fn sutra_6_3_24() {
    // The extra forms with `s` come from 8.3.36, which makes the visarga optional before `s`.
    assert_has_sasthi_tatpurusha(
        "mAtf",
        "svasf",
        &["mAtfzvasf", "mAtuHsvasf", "mAtuHzvasf", "mAtussvasf"],
    );
    assert_has_sasthi_tatpurusha(
        "pitf",
        "svasf",
        &["pitfzvasf", "pituHsvasf", "pituHzvasf", "pitussvasf"],
    );
    assert_has_sasthi_tatpurusha("duhitf", "pati", &["duhituHpati", "duhitfpati"]);
    assert_has_sasthi_tatpurusha("nanAndf", "pati", &["nanAnduHpati", "nanAndfpati"]);
}

#[test]
fn sutra_6_3_25() {
    // The helper returns the stem of the samasa, so the last member keeps its `f`.
    assert_has_dvandva(&["hotf", "potf"], &["hotApotf"]);
    assert_has_dvandva(&["nezwf", "udgAtf"], &["nezwodgAtf"]);
    assert_has_dvandva(&["praSAstf", "pratihartf"], &["praSAstApratihartf"]);
    assert_has_dvandva(&["mAtf", "pitf"], &["mAtApitf"]);
    assert_has_dvandva(&["yAtf", "nanAndf"], &["yAtAnanAndf"]);
    // `putra` is also an uttarapada by anuvrtti.
    assert_has_dvandva(&["pitf", "putra"], &["pitAputra"]);
    assert_has_dvandva(&["mAtf", "putra"], &["mAtAputra"]);
    // Not when the first member does not end in `f` or is not a relative's name.
    assert_has_dvandva(&["pitf", "pitAmaha"], &["pitfpitAmaha"]);
}

#[test]
fn sutra_6_3_26() {
    // The helper returns the stem of the samasa, so the last member keeps its ending.
    assert_has_dvandva(&["indra", "varuRa"], &["indrAvaruRa"]);
    assert_has_dvandva(&["indra", "soma"], &["indrAsoma"]);
    assert_has_dvandva(&["indra", "bfhaspati"], &["indrAbfhaspati"]);
    assert_has_dvandva(&["mitra", "varuRa"], &["mitrAvaruRa"]);
    assert_has_dvandva(&["indra", "pUzan"], &["indrApUzan"]);
    assert_has_dvandva(&["soma", "pUzan"], &["somApUzan"]);
    assert_has_dvandva(&["agni", "marut"], &["agnAmarut"]);
    assert_has_dvandva(&["agni", "vizRu"], &["agnAvizRu"]);
    assert_has_dvandva(&["agni", "indra"], &["agnendra"]);
    // Not for a pair that is not well known as a pair, or for the vartika's exception.
    assert_has_dvandva(&["brahman", "prajApati"], &["brahmaprajApati"]);
    assert_has_dvandva(&["Siva", "vEsravaRa"], &["SivavEsravaRa"]);
    assert_has_dvandva(&["agni", "vAyu"], &["agnivAyu"]);
    assert_has_dvandva(&["vAyu", "agni"], &["vAyvagni"]);
}

#[test]
fn sutra_6_3_27() {
    assert_has_dvandva(&["agni", "soma"], &["agnIzoma"]);
    assert_has_dvandva(&["agni", "varuRa"], &["agnIvaruRa"]);
}

#[test]
fn sutra_6_3_28() {
    // The vrddhi in the second member (7.3.21) makes `agni` end in `i` again.
    #[allow(non_snake_case)]
    let aR = |first: &str, second: &str, expected: &[&str]| {
        let member = |text: &str| {
            let prati = Pratipadika::basic(Slp1String::from(text).expect("ok"));
            Subanta::new(prati, Pum, Vibhakti::Prathama, Vacana::Eka)
        };
        let base = Samasa::builder()
            .padas(vec![member(first), member(second)])
            .samasa_type(SamasaType::Dvandva)
            .build()
            .unwrap();
        assert_has_artha_taddhita(&base, SaAsyaDevata, T::aR, expected);
    };
    aR("agni", "marut", &["AgnimAruta"]);
    aR("agni", "varuRa", &["AgnivAruRa"]);
    aR("agni", "soma", &["AgnisOma"]);
    // Not if there is no vrddhi in the second member (`indra`).
    aR("agni", "indra", &["Agnendra"]);
    // Not before `vizRu` (vartika).
    aR("agni", "vizRu", &["AgnAvEzRava"]);
}

#[test]
fn sutra_6_3_29() {
    assert_has_dvandva(&["div", "kzAmA"], &["dyAvAkzAmA"]);
    assert_has_dvandva(&["div", "BUmi"], &["dyAvABUmi"]);
}

#[test]
fn sutra_6_3_30() {
    assert_has_dvandva(&["div", "pfTivI"], &["divaspfTivI", "dyAvApfTivI"]);
}

#[test]
fn sutra_6_3_31() {
    assert_has_dvandva(&["uzas", "sUrya"], &["uzAsAsUrya"]);
    assert_has_dvandva(&["uzas", "naktA"], &["uzAsAnaktA"]);
}

/// Creates a feminine member that ends in a nyap-pratyaya.
fn nyap_stri(text: &str) -> Pratipadika {
    Pratipadika::nyap(Slp1String::from(text).expect("ok"))
}

/// Creates a feminine member that is derived from `base` with a strI-pratyaya.
fn stri_of(base: &str) -> Pratipadika {
    Pratipadika::stryanta(Pratipadika::basic(Slp1String::from(base).expect("ok")))
}

/// Creates a samasa whose members are both feminine.
fn stri_samasa(
    samasa_type: SamasaType,
    first: Pratipadika,
    second: Pratipadika,
    pumska: bool,
) -> Samasa {
    samasa(
        samasa_type,
        vec![
            Subanta::new(first, Stri, Vibhakti::Prathama, Vacana::Eka).with_bhashita_pumska(pumska),
            Subanta::new(second, Stri, Vibhakti::Prathama, Vacana::Eka),
        ],
    )
}

#[test]
fn sutra_6_3_34() {
    use SamasaType::*;
    let b = |first, second, pumska| stri_samasa(Bahuvrihi, first, second, pumska);

    // A first member is taken to be bhAzitapuMska unless it is in the list of exceptions.
    assert_has_samasas(
        &b(nyap_stri("darSanIyA"), nyap_stri("BAryA"), false),
        &["darSanIyaBAryAka", "darSanIyaBArya"],
    );
    assert_has_samasas(
        &b(nyap_stri("SlakzRA"), nyap_stri("cUqA"), false),
        &["SlakzRacUqAka", "SlakzRacUqa"],
    );
    assert_has_samasas(
        &b(nyap_stri("dIrGA"), nyap_stri("jaNGA"), false),
        &["dIrGajaNGAka", "dIrGajaNGa"],
    );
    assert_has_samasas(
        &b(stri_of("kalyARa"), nyap_stri("BAryA"), false),
        &["kalyARaBAryAka", "kalyARaBArya"],
    );

    // The first member ends in UN (anUN), so there is no puMvat.
    let brahmabandhu = Pratipadika::from(
        Stryanta::new("brahmabanDu".try_into().expect("ok")).with_artha(StriArtha::ManushyaJati),
    );
    assert_has_samasas(
        &b(brahmabandhu, nyap_stri("BAryA"), true),
        &["brahmabanDUBAryAka"],
    );

    // The first member is not bhAzitapuMska (the Kashika's KaTvABAryaH).
    assert_has_samasas(
        &b(nyap_stri("KaTvA"), nyap_stri("BAryA"), false),
        &["KaTvABAryAka", "KaTvABArya"],
    );
    assert_has_samasas(
        &b(nyap_stri("vidyA"), nyap_stri("BAryA"), false),
        &["vidyABAryAka", "vidyABArya"],
    );
    // The flag overrides the list of exceptions.
    assert_has_samasas(
        &b(nyap_stri("KaTvA"), nyap_stri("BAryA"), true),
        &["KaTvaBAryAka", "KaTvaBArya"],
    );

    // A karmadharaya is samAnADikaraRa.
    let k = stri_samasa(Karmadharaya, stri_of("kalyARa"), nyap_stri("mAtA"), false);
    assert_has_samasas(&k, &["kalyARamAtA"]);

    // The second member is in the priyAdi gaRa.
    assert_has_samasas(
        &b(stri_of("kalyARa"), nyap_stri("priyA"), false),
        &["kalyARApriyAka", "kalyARApriya", "kalyARIpriyAka"],
    );
}

#[test]
fn sutra_6_3_34_is_not_applied_without_samanadhikarana() {
    // kalyARyAH mAtA
    let first =
        Subanta::new(stri_of("kalyARa"), Stri, Sasthi, Vacana::Eka).with_bhashita_pumska(true);
    let second = Subanta::new(nyap_stri("mAtA"), Stri, Vibhakti::Prathama, Vacana::Eka);
    let s = samasa(SamasaType::Tatpurusha, vec![first, second]);
    assert_has_samasas(&s, &["kalyARAmAtA", "kalyARImAtA"]);
}

#[test]
fn sutra_6_3_43() {
    assert_has_taddhita("brAhmaRI", T::tarap, &["brAhmaRitara"]);
    assert_has_taddhita("brAhmaRI", T::tamap, &["brAhmaRitama"]);
    assert_has_taddhita("brAhmaRI", T::rUpap, &["brAhmaRirUpa"]);
    assert_has_taddhita("brAhmaRI", T::kalpap, &["brAhmaRikalpa"]);

    // TODO: others
    // assert_has_taddhitanta("brAhmaRI", T::tamap, &["brAhmaRibruva"]);
    // assert_has_taddhitanta("brAhmaRI", T::tamap, &["brAhmaRigotra"]);
    // assert_has_taddhitanta("brAhmaRI", T::tamap, &["brAhmaRimata"]);
    // assert_has_taddhitanta("brAhmaRI", T::tamap, &["brAhmaRihata"]);
}

#[test]
fn sutra_6_3_46() {
    assert_has_karmadharaya("mahat", "deva", &["mahAdeva"]);
    assert_has_karmadharaya("mahat", "brAhmaRa", &["mahAbrAhmaRa"]);
    // The "-ka" forms (e.g. "mahAbAhuka") are derived by the optional 5.4.154 but are not seen in
    // literature.
    assert_has_bahuvrihi("mahat", "bAhu", &["mahAbAhu", "mahAbAhuka"]);
    assert_has_bahuvrihi("mahat", "bala", &["mahAbala", "mahAbalaka"]);
    assert_has_taddhita("mahat", T::jAtIyar, &["mahAjAtIya"]);

    // samAnAdhikaraNa?
    assert_has_sasthi_tatpurusha("mahat", "putra", &["mahatputra"]);
}

#[test]
fn sutra_6_3_47() {
    assert_has_samasas(&dvigu("dvi", "daSan", false), &["dvAdaSan"]);
    assert_has_samasas(&dvigu("azwan", "daSan", false), &["azwAdaSan"]);
    assert_has_samasas(&dvigu("dvi", "viMSati", false), &["dvAviMSati"]);
    assert_has_samasas(&dvigu("azwan", "viMSati", false), &["azwAviMSati"]);

    // abahuvrIhi?
    assert_has_bahuvrihi("dvi", "daSan", &["dvidaSan", "dvidaSaka"]);
    // aSItyoH?
    assert_has_samasas(&dvigu("dvi", "aSIti", false), &["dvyaSIti"]);
}

#[test]
fn sutra_6_3_53() {
    assert_has_artha_taddhita("pAda", TadVidhyati, T::yat, &["padya"]);
    assert_has_artha_taddhita("pAda", Tadarthye, T::yat, &["pAdya"]);
}

#[test]
fn sutra_6_3_67() {
    let tud = d("tu\\da~^", Tudadi);
    let taapi = nic(&d("ta\\pa~", Bhvadi));
    let man = d("ma\\na~\\", Divadi);
    assert_has_upapada_krdanta("arus", &[], &tud, Krt::KaS, &["aruntuda"]);
    assert_has_upapada_krdanta("dvizat", &[], &taapi, Krt::Kac, &["dvizantapa"]);
    assert_has_upapada_krdanta("kAli", &[], &man, Krt::KaS, &["kAlimmanya"]);
}

#[ignore]
#[test]
fn sutra_6_3_68() {
    let man = d("ma\\na~\\", Divadi);
    assert_has_upapada_krdanta("go", &[], &man, Krt::KaS, &["gAmmanya"]);
    assert_has_upapada_krdanta("strI", &[], &man, Krt::KaS, &["strImmanya", "striyammanya"]);
    assert_has_upapada_krdanta("SrI", &[], &man, Krt::KaS, &["Sriyammanya"]);
    assert_has_upapada_krdanta("BrU", &[], &man, Krt::KaS, &["Bruvammanya"]);
    // TODO: others
}

#[test]
fn sutra_6_3_69() {
    let yam = &d("ya\\ma~", Bhvadi);
    assert_has_upapada_krdanta("vAc", &[], &yam, Krt::Kac, &["vAcaMyama"]);
    let daari = nic(&d("dF", Bhvadi));
    assert_has_upapada_krdanta("pur", &[], &daari, Krt::Kac, &["purandara"]);
}

#[test]
fn sutra_6_3_73() {
    assert_has_avyaya_tatpurusha("naY", "brAhmaRa", &["abrAhmaRa"]);
    assert_has_avyaya_tatpurusha("naY", "vfzala", &["avfzala"]);
    assert_has_avyaya_tatpurusha("naY", "somapa", &["asomapa"]);
}

#[test]
fn sutra_6_3_74() {
    assert_has_avyaya_tatpurusha("naY", "aja", &["anaja"]);
    assert_has_avyaya_tatpurusha("naY", "aSva", &["anaSva"]);
}

#[test]
fn sutra_6_3_78() {
    // In a name, `sa` is not optional. (5.4.155 blocks kap.)
    let samasa = bahuvrihi("saha", "putra", true).with_artha(SamasaArtha::Samjnayam);
    assert_has_samasas(&samasa, &["saputra"]);
}

#[test]
fn sutra_6_3_82() {
    assert_has_bahuvrihi(
        "saha",
        "putra",
        &["saputra", "sahaputra", "saputraka", "sahaputraka"],
    );
    // Only in a bahuvrihi: `saha` stays in an upapada samasa.
    let yudh = d("yu\\Da~\\", Divadi);
    assert_has_upapada_krdanta("saha", &[], &yudh, Krt::kvanip, &["sahayuDvan"]);
}

#[test]
fn sutra_6_3_85() {
    // The extra "ka" forms (e.g. "sajyotizka") are derived by the optional 5.4.154 but are not
    // actually seen in literature.
    assert_has_bahuvrihi("samAna", "jyotis", &["sajyotis", "sajyotizka"]);
    assert_has_bahuvrihi("samAna", "janapada", &["sajanapada", "sajanapadaka"]);
    assert_has_bahuvrihi("samAna", "rAtri", &["sarAtri", "sarAtrika"]);
    assert_has_bahuvrihi("samAna", "nABi", &["sanABi", "sanABika"]);
    assert_has_bahuvrihi("samAna", "nAman", &["sanAman", "sanAmaka"]);
    assert_has_bahuvrihi("samAna", "gotra", &["sagotra", "sagotraka"]);
    assert_has_bahuvrihi("samAna", "rUpa", &["sarUpa", "sarUpaka"]);
    assert_has_bahuvrihi("samAna", "sTAna", &["sasTAna", "sasTAnaka"]);
    assert_has_bahuvrihi("samAna", "varRa", &["savarRa", "savarRaka"]);
    assert_has_bahuvrihi("samAna", "vayas", &["savayas", "savayaska"]);
    assert_has_bahuvrihi("samAna", "vacana", &["savacana", "savacanaka"]);
    assert_has_bahuvrihi("samAna", "banDu", &["sabanDu", "sabanDuka"]);
}

#[test]
fn sutra_6_3_89() {
    let drsh = d("df\\Si~r", Bhvadi);
    assert_has_upapada_krdanta("samAna", &[], &drsh, Krt::kvin, &["sadfS"]);
    assert_has_upapada_krdanta("samAna", &[], &drsh, Krt::kaY, &["sadfSa"]);
}

#[test]
fn sutra_6_3_90() {
    let drsh = d("df\\Si~r", Bhvadi);
    assert_has_upapada_krdanta("idam", &[], &drsh, Krt::kvin, &["IdfS"]);
    assert_has_upapada_krdanta("idam", &[], &drsh, Krt::kaY, &["IdfSa"]);
    assert_has_taddhita("idam", T::vatup, &["iyat"]);

    assert_has_upapada_krdanta("kim", &[], &drsh, Krt::kvin, &["kIdfS"]);
    assert_has_upapada_krdanta("kim", &[], &drsh, Krt::kaY, &["kIdfSa"]);
    assert_has_taddhita("kim", T::vatup, &["kiyat"]);
}

#[test]
fn sutra_6_3_91() {
    let drsh = d("df\\Si~r", Bhvadi);
    assert_has_upapada_krdanta("tad", &[], &drsh, Krt::kvin, &["tAdfS"]);
    assert_has_upapada_krdanta("tad", &[], &drsh, Krt::kaY, &["tAdfSa"]);
    assert_has_taddhita("tad", T::vatup, &["tAvat"]);

    assert_has_upapada_krdanta("yad", &[], &drsh, Krt::kvin, &["yAdfS"]);
    assert_has_upapada_krdanta("yad", &[], &drsh, Krt::kaY, &["yAdfSa"]);
    assert_has_taddhita("yad", T::vatup, &["yAvat"]);
}

#[test]
fn sutra_6_3_93() {
    let samyac = create_krdanta("samyac", &["sam"], &d("ancu~", Bhvadi), Krt::kvin);
    assert_has_sup_1s(&samyac, Pum, &["samyaN"]);
    assert_has_sup_1d(&samyac, Pum, &["samyaYcO"]);
    assert_has_sup_1p(&samyac, Pum, &["samyaYcaH"]);
    // 6.4.138 and 6.3.138 in the weak cases
    assert_has_sup_2p(&samyac, Pum, &["samIcaH"]);
    assert_has_sup_3s(&samyac, Pum, &["samIcA"]);
    assert_has_sup_3p(&samyac, Pum, &["samyagBiH"]);
    assert_has_sup_1s(&samyac, Napumsaka, &["samyak"]);
    assert_has_sup_1d(&samyac, Napumsaka, &["samIcI"]);
}

#[test]
fn sutra_6_3_94() {
    // The bare stem cannot know whether its ending will elide the `a` of `anc`, so build the
    // krdanta without requiring a stem text.
    let tiryac = Krdanta::builder()
        .dhatu(d("ancu~", Bhvadi).with_prefixes(&["tiras"]))
        .krt(Krt::kvin)
        .build()
        .unwrap();
    assert_has_sup_1s(&tiryac, Pum, &["tiryaN"]);
    assert_has_sup_1d(&tiryac, Pum, &["tiryaYcO"]);
    assert_has_sup_1p(&tiryac, Pum, &["tiryaYcaH"]);
    assert_has_sup_3p(&tiryac, Pum, &["tiryagBiH"]);
    assert_has_sup_7p(&tiryac, Pum, &["tiryakzu"]);
    assert_has_sup_1s(&tiryac, Napumsaka, &["tiryak"]);

    // alope?
    assert_has_sup_2p(&tiryac, Pum, &["tiraScaH"]);
    assert_has_sup_3s(&tiryac, Pum, &["tiraScA"]);
    assert_has_sup_1d(&tiryac, Napumsaka, &["tiraScI"]);
}

#[test]
fn sutra_6_3_101() {
    assert_has_avyaya_tatpurusha("ku", "aja", &["kadaja"]);
    assert_has_avyaya_tatpurusha("ku", "aSva", &["kadaSva"]);
    assert_has_avyaya_tatpurusha("ku", "uzwra", &["kaduzwra"]);
    assert_has_avyaya_tatpurusha("ku", "anna", &["kadanna"]);

    // tatpuruze?
    // The "kUzwraka" form is derived by the optional 5.4.154 but is not seen in literature.
    assert_has_bahuvrihi("ku", "uzwra", &["kUzwra", "kUzwraka"]);

    // aci?
    assert_has_avyaya_tatpurusha("ku", "brAhmaRa", &["kubrAhmaRa"]);
    assert_has_avyaya_tatpurusha("ku", "puruza", &["kupuruza"]);
}

#[test]
fn sutra_6_3_102() {
    assert_has_avyaya_tatpurusha("ku", "raTa", &["kadraTa"]);
    assert_has_avyaya_tatpurusha("ku", "vada", &["kadvada"]);
}

#[test]
fn sutra_6_3_104() {
    // TODO: how to get kApaTa?
    assert_has_avyaya_tatpurusha("ku", "paTin", &["kApaTin"]);
    assert_has_avyaya_tatpurusha("ku", "akza", &["kAkza"]);
}

#[test]
fn sutra_6_3_111() {
    assert_has_krdanta(&[], &d("li\\ha~^", Adadi), Krt::kta, &["lIQa"]);
    assert_has_krdanta(&[], &d("mi\\ha~", Bhvadi), Krt::kta, &["mIQa"]);
    assert_has_krdanta(&["upa"], &d("guhU~^", Bhvadi), Krt::kta, &["upagUQa"]);
    assert_has_krdanta(&[], &d("mu\\ha~", Divadi), Krt::kta, &["mUQa", "mugDa"]);

    assert_has_sandhi("nis", "raktam", &["nI raktam"]);
    assert_has_sandhi("agnis", "raTaH", &["agnI raTaH"]);
    assert_has_sandhi("indus", "raTas", &["indU raTaH"]);
    assert_has_sandhi("punar", "raktam", &["punA raktam"]);
    assert_has_sandhi("prAtar", "rAjakrayas", &["prAtA rAjakrayaH"]);

    // aRaH?
    assert_has_krdanta(&["AN"], &d("tfhU~", Tudadi), Krt::kta, &["AtfQa"]);
    assert_has_krdanta(&["AN"], &d("vfhU~", Tudadi), Krt::kta, &["AvfQa"]);
}

#[test]
fn sutra_6_3_112() {
    let sah = d("zaha~\\", Bhvadi);
    assert_has_krdanta(&[], &sah, Krt::tfc, &["soQf", "sahitf"]);
    assert_has_krdanta(&[], &sah, Krt::tumun, &["soQum", "sahitum"]);
    assert_has_krdanta(&[], &sah, Krt::tavya, &["soQavya", "sahitavya"]);

    let vah = d("va\\ha~^", Bhvadi);
    assert_has_krdanta(&[], &vah, Krt::tfc, &["voQf"]);
    assert_has_krdanta(&[], &vah, Krt::tumun, &["voQum"]);
    assert_has_krdanta(&[], &vah, Krt::tavya, &["voQavya"]);

    assert_has_krdanta(&[], &vah, Krt::kta, &["UQa"]);
    assert_has_krdanta(&[], &vah, Krt::ktavatu, &["UQavat"]);

    assert_has_tas(&["ud"], &vah, Lun, &["udavoQAm"]);
    assert_has_thas(&["ud"], &vah, Lun, &["udavoQam"]);
}

#[test]
fn sutra_6_3_116() {
    let nah = d("Ra\\ha~^", Divadi);
    let vrt = d("vftu~\\", Bhvadi);
    let vrsh = d("vfzu~", Bhvadi);
    let ruc = d("ruca~\\", Bhvadi);
    let vyadh = d("vya\\Da~", Divadi);

    assert_has_krdanta(&["upa"], &nah, Krt::kvip, &["upAnah"]);
    assert_has_krdanta(&["ni"], &vrt, Krt::kvip, &["nIvft"]);
    assert_has_krdanta(&["upa"], &vrt, Krt::kvip, &["upAvft"]);
    assert_has_krdanta(&["pra"], &vrsh, Krt::kvip, &["prAvfz"]);
    assert_has_krdanta(&["aBi"], &ruc, Krt::kvip, &["aBIruc"]);
    assert_has_upapada_krdanta("hfdaya", &[], &vyadh, Krt::kvip, &["hfdayAviD"]);
    assert_has_upapada_krdanta("Sva", &[], &vyadh, Krt::kvip, &["SvAviD"]);

    // TODO: marmAvit (8.2.7 comes later), ftIzaw (8.3.106?), parItat (6.4.40 for tan)

    // kvau?
    assert_has_krdanta(&["pari"], &nah, Krt::lyuw, &["pariRahana"]);
}

#[test]
fn sutra_6_3_118() {
    let artha = TadAsyaAstiAsmin;
    assert_has_artha_taddhita("Asuti", artha, T::valac, &["AsutIvala"]);
    assert_has_artha_taddhita("kfzi", artha, T::valac, &["kfzIvala"]);
    assert_has_artha_taddhita("danta", artha, T::valac, &["dantAvala"]);
}

#[test]
fn sutra_6_3_118_v1() {
    let artha = TadAsyaAstiAsmin;
    assert_has_artha_taddhita("utsAha", artha, T::valac, &["utsAhavala"]);
    assert_has_artha_taddhita("BrAtf", artha, T::valac, &["BrAtfvala"]);
    assert_has_artha_taddhita("pitf", artha, T::valac, &["pitfvala"]);
}

#[test]
fn sutra_6_3_125() {
    assert_has_artha_bahuvrihi("azwan", "pAda", SamasaArtha::Samjnayam, &["azwApAd"]);
    // saMjYAyAm?
    assert_has_bahuvrihi("azwan", "pAda", &["azwapAd"]);
}

#[test]
fn sutra_6_3_123() {
    let kash = d("kASf~", Bhvadi);
    assert_has_krdanta(&["ni"], &kash, Krt::ac, &["nIkASa"]);
    assert_has_krdanta(&["vi"], &kash, Krt::ac, &["vIkASa"]);
    assert_has_krdanta(&["anu"], &kash, Krt::ac, &["anUkASa"]);
    // ikaH?
    assert_has_krdanta(&["pra"], &kash, Krt::ac, &["prakASa"]);
}

#[test]
fn sutra_6_3_124() {
    let daa = d("qudA\\Y", Juhotyadi);
    assert_has_krdanta(&["ni"], &daa, Krt::kta, &["nItta"]);
    assert_has_krdanta(&["vi"], &daa, Krt::kta, &["vItta"]);
    // ikaH?
    assert_has_krdanta(&["pra"], &daa, Krt::kta, &["pratta"]);
    assert_has_krdanta(&["ava"], &daa, Krt::kta, &["avatta"]);
    // daH?
    let tf = d("tF", Bhvadi);
    assert_has_krdanta(&["vi"], &tf, Krt::kta, &["vitIrRa"]);
    assert_has_krdanta(&["ni"], &tf, Krt::kta, &["nitIrRa"]);
    // ti ?
    // TODO: how to best justify sudatta?
}

#[test]
fn sutra_6_3_138() {
    let dadhyac = create_upapada_krdanta("daDyac", "daDi", &[], &d("ancu~", Bhvadi), Krt::kvin);
    assert_has_sup_2p(&dadhyac, Pum, &["daDIcaH"]);
    assert_has_sup_3s(&dadhyac, Pum, &["daDIcA"]);
    assert_has_sup_4s(&dadhyac, Pum, &["daDIce"]);

    let madhvac = create_upapada_krdanta("maDvac", "maDu", &[], &d("ancu~", Bhvadi), Krt::kvin);
    assert_has_sup_2p(&madhvac, Pum, &["maDUcaH"]);
    assert_has_sup_3s(&madhvac, Pum, &["maDUcA"]);
    assert_has_sup_4s(&madhvac, Pum, &["maDUce"]);
}

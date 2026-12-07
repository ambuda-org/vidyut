extern crate test_utils;
use test_utils::*;
use vidyut_prakriya::args::BaseKrt as Krt;
use vidyut_prakriya::args::Gana::*;
use vidyut_prakriya::args::Taddhita as T;
use vidyut_prakriya::args::Taddhita::ini;
use vidyut_prakriya::args::TaddhitaArtha::*;
use vidyut_prakriya::args::Unadi;

#[test]
fn sutra_5_4_3() {
    assert_has_taddhita("sTUla", T::kan, &["sTUlaka"]);
    assert_has_taddhita("aRu", T::kan, &["aRuka"]);
    assert_has_taddhita("mAza", T::kan, &["mAzaka"]);
    assert_has_taddhita("gomUtra", T::kan, &["gomUtraka"]);
}

#[test]
fn sutra_5_4_3_v1() {
    assert_has_taddhita("caYcut", T::kan, &["caYcutka"]);
    assert_has_taddhita("bfhat", T::kan, &["bfhatka"]);
}

#[test]
fn sutra_5_4_6() {
    assert_has_artha_taddhita("bfhatI", Acchadana, T::kan, &["bfhatika"]);
}

#[test]
fn sutra_5_4_7() {
    assert_has_artha_taddhita("azaqakza", Svarthe, T::Ka, &["azaqakzIRa"]);
    assert_has_artha_taddhita("ASitaNgu", Svarthe, T::Ka, &["ASitaNgavIna"]);
    assert_has_artha_taddhita("alaNkarman", Svarthe, T::Ka, &["alaNkarmIRa"]);
    assert_has_artha_taddhita("alampuruza", Svarthe, T::Ka, &["alampuruzIRa"]);

    // TODO: how to derive rAjADi? nalopa has in asiddha section ...
    // let rajadhi = create_tatpurusha("rAjADi", &["rAjan", "aDi"], Vibhakti::Saptami);
    // assert_has_artha_taddhita(&rajadhi, Svarthe, T::Ka, &["rAjADIna"]);
}

#[test]
fn sutra_5_4_17() {
    assert_has_taddhita("paYcan", T::kftvasuc, &["paYcakftvas"]);
    assert_has_taddhita("saptan", T::kftvasuc, &["saptakftvas"]);
    // TODO: saNKyAyAH?

    // For these, see 5.4.18.
    assert_has_taddhita("dvi", T::kftvasuc, &[]);
    assert_has_taddhita("tri", T::kftvasuc, &[]);
    assert_has_taddhita("catur", T::kftvasuc, &[]);
}

#[ignore]
#[test]
fn sutra_5_4_18() {
    assert_has_taddhita("dvi", T::suc, &["dviH"]);
    assert_has_taddhita("tri", T::suc, &["triH"]);
    assert_has_taddhita("catur", T::suc, &["catuH"]);
}

#[ignore]
#[test]
fn sutra_5_4_19() {
    assert_has_taddhita("eka", T::suc, &["sakft"]);
}

#[test]
fn sutra_5_4_21() {
    assert_has_taddhita("anna", T::mayaw, &["annamaya"]);
    assert_has_taddhita("apUpa", T::mayaw, &["apUpamaya"]);
    assert_has_taddhita("vawaka", T::mayaw, &["vawakamaya"]);
}

#[test]
fn sutra_5_4_23() {
    assert_has_taddhita("ananta", T::Yya, &["Anantya"]);
    assert_has_taddhita("AvasaTa", T::Yya, &["AvasaTya"]);
    assert_has_taddhita("itiha", T::Yya, &["Etihya"]);
    assert_has_taddhita("Bezaja", T::Yya, &["BEzajya"]);
}

#[test]
fn sutra_5_4_26() {
    assert_has_taddhita("atiTi", T::Yya, &["AtiTya"]);
}

#[test]
fn sutra_5_4_27() {
    assert_has_taddhita("deva", T::tal, &["devatA"]);
}

#[test]
fn sutra_5_4_28() {
    assert_has_taddhita("avi", T::ka, &["avika"]);
}

#[test]
fn sutra_5_4_29() {
    assert_has_taddhita("yAva", T::ka, &["yAvaka"]);
    assert_has_taddhita("maRi", T::ka, &["maRika"]);
}

#[test]
fn sutra_5_4_30_to_sutra_5_4_32() {
    assert_has_taddhita("lohita", T::ka, &["lohitaka"]);
}

#[test]
fn sutra_5_4_33() {
    assert_has_taddhita("kAla", T::ka, &["kAlaka"]);
}

#[test]
fn sutra_5_4_34() {
    assert_has_taddhita("vinaya", T::Wak, &["vEnayika"]);
    assert_has_taddhita("samaya", T::Wak, &["sAmayika"]);
    assert_has_taddhita("upAya", T::Wak, &["OpAyika"]);
}

#[test]
fn sutra_5_4_35() {
    assert_has_taddhita("vAc", T::Wak, &["vAcika"]);
}

#[ignore]
#[test]
fn sutra_5_4_39() {
    assert_has_taddhita("mft", T::tikan, &["mfttikA"]);
}

#[ignore]
#[test]
fn sutra_5_4_43() {
    assert_has_taddhita("dvi", T::Sas, &["dviSaH"]);
    assert_has_taddhita("tri", T::Sas, &["triSaH"]);
    assert_has_taddhita("kArzApaRa", T::Sas, &["kArzApaRaSaH"]);
    assert_has_taddhita("mAza", T::Sas, &["mAzaSaH"]);
    assert_has_taddhita("pAda", T::Sas, &["pAdaSaH"]);
}

#[test]
fn sutra_5_4_44() {
    assert_has_taddhita("vAsudeva", T::tasi, &["vAsudevatas"]);
    assert_has_taddhita("arjuna", T::tasi, &["arjunatas"]);

    // Akrtigana
    assert_has_taddhita("Adi", T::tasi, &["Aditas"]);
    assert_has_taddhita("maDya", T::tasi, &["maDyatas"]);
    assert_has_taddhita("pArSva", T::tasi, &["pArSvatas"]);
    assert_has_taddhita("pfzWa", T::tasi, &["pfzWatas"]);
}

#[test]
fn sutra_5_4_50() {
    assert_has_artha_taddhita("Sukla", AbhutaTadbhava, T::cvi, &["SuklI"]);
    assert_has_artha_taddhita("Gawa", AbhutaTadbhava, T::cvi, &["GawI"]);
}

#[test]
fn sutra_5_4_51() {
    assert_has_artha_taddhita("arus", AbhutaTadbhava, T::cvi, &["arU"]);
    assert_has_artha_taddhita("unmanas", AbhutaTadbhava, T::cvi, &["unmanI"]);
    assert_has_artha_taddhita("uccakzus", AbhutaTadbhava, T::cvi, &["uccakzU"]);
    assert_has_artha_taddhita("vicetas", AbhutaTadbhava, T::cvi, &["vicetI"]);
    assert_has_artha_taddhita("virahas", AbhutaTadbhava, T::cvi, &["virahI"]);
    assert_has_artha_taddhita("virajas", AbhutaTadbhava, T::cvi, &["virajI"]);
}

#[test]
fn sutra_5_4_52() {
    assert_has_artha_taddhita("agni", AbhutaTadbhava, T::sAti, &["agnisAt"]);
    assert_has_artha_taddhita("udaka", AbhutaTadbhava, T::sAti, &["udakasAt"]);
}

#[test]
fn sutra_5_4_54() {
    assert_has_taddhita("agni", T::sAti, &["agnisAt"]);
    assert_has_taddhita("udaka", T::sAti, &["udakasAt"]);
}

#[test]
fn sutra_5_4_55() {
    assert_has_artha_taddhita("brAhmaRa", AbhutaTadbhava, T::trA, &["brAhmaRatrA"]);
}

#[test]
fn sutra_5_4_57() {
    use vidyut_prakriya::args::{Dhatu, GatiKind, Krdanta, Slp1String};

    let kr = Dhatu::mula(Slp1String::from(r"qukf\Y").expect("ok"), Tanadi);
    let bhu = Dhatu::mula(Slp1String::from("BU").expect("ok"), Bhvadi);
    let t = Tester::default();
    let ktva = |dhatu: &Dhatu, word: &str| {
        let args = Krdanta::builder()
            .dhatu(dhatu.clone().with_gati(GatiKind::DAc, word))
            .krt(Krt::ktvA)
            .build()
            .expect("ok");
        t.derive_krdantas(&args)
    };
    assert_has_results(ktva(&kr, "pawat"), &["pawapawAkftya"]);
    assert_has_results(ktva(&bhu, "pawat"), &["pawapawABUya"]);
    // Only one vowel.
    assert!(ktva(&kr, "gat").is_empty());
}

#[test]
fn sutra_5_4_64() {
    use vidyut_prakriya::args::{Dhatu, GatiKind, Krdanta, Lakara, Prayoga, Slp1String, Tinanta};
    use vidyut_prakriya::args::{Purusha, Vacana};

    let kr = Dhatu::mula(Slp1String::from(r"qukf\Y").expect("ok"), Tanadi)
        .with_gati(GatiKind::DAc, "duHKa");
    let t = Tester::default();

    let ktva = Krdanta::builder()
        .dhatu(kr.clone())
        .krt(Krt::ktvA)
        .build()
        .expect("ok");
    assert_has_results(t.derive_krdantas(&ktva), &["duHKAkftya"]);

    let lat = Tinanta::builder()
        .dhatu(kr)
        .lakara(Lakara::Lat)
        .prayoga(Prayoga::Kartari)
        .purusha(Purusha::Prathama)
        .vacana(Vacana::Eka)
        .build()
        .expect("ok");
    // The parasmaipada form. `kf` also has the atmanepada `duHKAkurute`.
    let mut prakriyas = t.derive_tinantas(&lat);
    prakriyas.retain(|p| !p.text().ends_with('e'));
    assert_has_results(prakriyas, &["duHKAkaroti"]);
}

#[test]
fn sutra_5_4_67() {
    use vidyut_prakriya::args::{Dhatu, GatiKind, Krdanta, Slp1String};

    let kr = Dhatu::mula(Slp1String::from(r"qukf\Y").expect("ok"), Tanadi);
    let bhu = Dhatu::mula(Slp1String::from("BU").expect("ok"), Bhvadi);
    let t = Tester::default();
    let ktva = |dhatu: &Dhatu, word: &str| {
        let args = Krdanta::builder()
            .dhatu(dhatu.clone().with_gati(GatiKind::DAc, word))
            .krt(Krt::ktvA)
            .build()
            .expect("ok");
        t.derive_krdantas(&args)
    };
    assert_has_results(ktva(&kr, "madra"), &["madrAkftya"]);
    // 5.4.67.1
    assert_has_results(ktva(&kr, "Badra"), &["BadrAkftya"]);
    assert!(ktva(&bhu, "Badra").is_empty());
}

#[test]
fn sutra_5_4_75() {
    assert_has_avyayibhava("prati", "sAman", &["pratisAmam"]);
    assert_has_avyayibhava("anu", "sAman", &["anusAmam"]);
    assert_has_avyayibhava("prati", "loman", &["pratilomam"]);
    assert_has_avyayibhava("anu", "loman", &["anulomam"]);

    // TODO: ava
}

#[test]
fn sutra_5_4_76() {
    assert_has_bahuvrihi("puzkara", "akzan", &["puzkarAkza"]);
}

#[test]
fn sutra_5_4_77() {
    assert_has_bahuvrihi("a", "catur", &["acatura"]);
    assert_has_bahuvrihi("vi", "catur", &["vicatura"]);
    assert_has_bahuvrihi("su", "catur", &["sucatura"]);
    assert_has_dvandva(&["strI", "pums"], &["strIpuMsa"]);
    assert_has_dvandva(&["fk", "sAman"], &["fksAma"]);
    assert_has_dvandva(&["fk", "yajus"], &["fgyajuza"]);
    assert_has_dvandva(&["vAc", "manas"], &["vANmanasa"]);
    assert_has_dvandva(&["naktam", "divA"], &["naktandiva"]);
    assert_has_dvandva(&["rAtrim", "divA"], &["rAtrindiva"]);
    assert_has_dvandva(&["ahar", "divA"], &["ahardiva"]);
    assert_has_dvandva(&["Denu", "anawUha"], &["DenvanawUha"]);
    assert_has_samahara_dvandva(&["akzi", "BrU"], &["akziBruva"]);
    assert_has_samahara_dvandva(&["dAra", "go"], &["dAragava"]);
    assert_has_samahara_dvandva(&["Uru", "azWIvat"], &["UrvazWIva"]);
    assert_has_samahara_dvandva(&["pAda", "azWIvat"], &["padazWIva"]);
    assert_has_bahuvrihi("sa", "rajas", &["sarajasa"]);
    assert_has_dvandva(&["nis", "Sreyas"], &["niHSreyasa", "niSSreyasa"]);
    assert_has_dvandva(&["puruza", "Ayus"], &["puruzAyuza"]);
    assert_has_bahuvrihi("dvi", "Ayus", &["dvyAyuza"]);
    assert_has_bahuvrihi("tri", "Ayus", &["tryAyuza"]);
    assert_has_karmadharaya("jAta", "ukzan", &["jAtokza"]);
    assert_has_karmadharaya("mahat", "ukzan", &["mahokza"]);
    assert_has_karmadharaya("vfdDa", "ukzan", &["vfdDokza"]);

    // TODO:  upaSuna, gozWaSva
}

#[test]
fn sutra_5_4_78() {
    assert_has_sasthi_tatpurusha("brahman", "varcas", &["brahmavarcasa"]);
    assert_has_sasthi_tatpurusha("hastin", "varcas", &["hastivarcasa"]);
}

#[test]
fn sutra_5_4_78_v1() {
    assert_has_sasthi_tatpurusha("pallya", "varcas", &["pallyavarcasa"]);
    assert_has_sasthi_tatpurusha("rAjan", "varcas", &["rAjavarcasa"]);
}

#[test]
fn sutra_5_4_79() {
    assert_has_avyaya_tatpurusha("ava", "tamas", &["avatamasa"]);
    assert_has_avyaya_tatpurusha("sam", "tamas", &["santamasa"]);
    // TODO: how to derive this?
    assert_has_misc_tatpurusha("anDa", "tamas", &["anDatamasa"]);
}

#[test]
fn sutra_5_4_80() {
    assert_has_misc_tatpurusha("Svas", "vasIya", &["SvovasIya"]);
    assert_has_misc_tatpurusha("Svas", "Sreyas", &["SvaHSreyasa", "SvaSSreyasa"]);
}

#[test]
fn sutra_5_4_81() {
    assert_has_avyaya_tatpurusha("anu", "rahas", &["anurahasa"]);
    assert_has_avyaya_tatpurusha("ava", "rahas", &["avarahasa"]);
    assert_has_misc_tatpurusha("tapta", "rahas", &["taptarahasa"]);
}

#[test]
fn sutra_5_4_91() {
    assert_has_karmadharaya("mahat", "rAjan", &["mahArAja"]);
    assert_has_sasthi_tatpurusha("madra", "rAjan", &["madrarAja"]);
    assert_has_karmadharaya("parama", "ahan", &["paramAha"]);
    assert_has_karmadharaya("uttama", "ahan", &["uttamAha"]);
    assert_has_sasthi_tatpurusha("rAjan", "saKi", &["rAjasaKa"]);
    assert_has_sasthi_tatpurusha("brAhmaRa", "saKi", &["brAhmaRasaKa"]);

    // TODO: others
}

#[test]
fn sutra_5_4_92() {
    // A tatpurusha that ends in `go` takes wac.
    assert_has_karmadharaya("parama", "go", &["paramagava"]);
    assert_has_karmadharaya("uttama", "go", &["uttamagava"]);
    assert_has_samasas(&dvigu("paYcan", "go", true), &["paYcagava"]);
    assert_has_samasas(&dvigu("daSan", "go", true), &["daSagava"]);

    // The gava of a dvigu is in the first member of a bahuvrihi (paYcagavaDana). 5.4.154 makes
    // kap optional.
    assert_has_samasas(
        &bahuvrihi(&dvigu("paYcan", "go", true), "Dana", true),
        &["paYcagavaDana", "paYcagavaDanaka"],
    );
}

#[test]
fn sutra_5_4_95() {
    assert_has_sasthi_tatpurusha("grAma", "takzan", &["grAmatakza"]);
    assert_has_sasthi_tatpurusha("kOwa", "takzan", &["kOwatakza"]);

    assert_has_sasthi_tatpurusha("rAjan", "takzan", &["rAjatakzan"]);
}

#[test]
fn sutra_5_4_96() {
    assert_has_avyaya_tatpurusha("ati", "Svan", &["atiSva"]);
}

#[test]
fn sutra_5_4_98() {
    assert_has_karmadharaya("uttama", "sakTi", &["uttamasakTa"]);
    assert_has_karmadharaya("mfga", "sakTi", &["mfgasakTa"]);
    assert_has_karmadharaya("pUrva", "sakTi", &["pUrvasakTa"]);
    assert_has_karmadharaya("Palaka", "sakTi", &["PalakasakTa"]);
}

#[test]
fn sutra_5_4_100() {
    assert_has_misc_tatpurusha("arDa", "nO", &["arDanAva"]);
}

#[test]
fn sutra_5_4_106() {
    assert_has_samahara_dvandva(&["vAc", "tvac"], &["vAktvaca"]);
    assert_has_samahara_dvandva(&["tvac", "sraj"], &["tvaksraja"]);

    assert_has_samahara_dvandva(&["samid", "dfzada"], &["samiddfzada"]);
    assert_has_samahara_dvandva(&["sampad", "dvipad"], &["sampaddvipada"]);

    assert_has_samahara_dvandva(&["vAc", "vipruz"], &["vAgvipruza"]);
    assert_has_samahara_dvandva(&["CAtra", "upAnah"], &["CAtropAnaha"]);
    assert_has_samahara_dvandva(&["Denu", "goduh"], &["Denugoduha"]);

    // TODO: others
}

#[test]
fn sutra_5_4_108() {
    assert_has_avyayibhava("upa", "rAjan", &["uparAjam"]);
    assert_has_avyayibhava("prati", "rAjan", &["pratirAjam"]);
    assert_has_avyayibhava("aDi", "Atman", &["aDyAtmam"]);
    assert_has_avyayibhava("prati", "Atman", &["pratyAtmam"]);
}

#[test]
fn sutra_5_4_111() {
    assert_has_avyayibhava("upa", "samiD", &["upasamiDam", "upasamit"]);
    assert_has_avyayibhava("upa", "dfzad", &["upadfzadam", "upadfzat"]);
}

#[test]
fn sutra_5_4_112() {
    assert_has_avyayibhava("antar", "giri", &["antargiram", "antargiri"]);
    assert_has_avyayibhava("upa", "giri", &["upagiram", "upagiri"]);
}

#[test]
fn sutra_5_4_113() {
    assert_has_bahuvrihi("lohita", "akzi", &["lohitAkza"]);
    assert_has_bahuvrihi("dIrGa", "sakTi", &["dIrGasakTa"]);
}

#[test]
fn sutra_5_4_115() {
    assert_has_bahuvrihi("dvi", "mUrDan", &["dvimUrDa"]);
    assert_has_bahuvrihi("tri", "mUrDan", &["trimUrDa"]);
}

#[test]
fn sutra_5_4_117() {
    assert_has_bahuvrihi("antar", "loman", &["antarloma"]);
    assert_has_bahuvrihi("bahis", "loman", &["bahirloma"]);
}

#[test]
fn sutra_5_4_125() {
    assert_has_bahuvrihi("su", "jamBa", &["sujamBan"]);
    assert_has_bahuvrihi("harita", "jamBa", &["haritajamBan"]);
    assert_has_bahuvrihi("tfRa", "jamBa", &["tfRajamBan"]);
    assert_has_bahuvrihi("soma", "jamBa", &["somajamBan"]);

    // others?
    // The "patitajamBaka" form is derived by the optional 5.4.154 but is not actually seen in
    // literature.
    assert_has_bahuvrihi("patita", "jamBa", &["patitajamBa", "patitajamBaka"]);
}

#[test]
fn sutra_5_4_129() {
    assert_has_bahuvrihi("pra", "jAnu", &["prajYu"]);
    assert_has_bahuvrihi("sam", "jAnu", &["saYjYu"]);
}

#[test]
fn sutra_5_4_130() {
    assert_has_bahuvrihi("UrDva", "jAnu", &["UrDvajAnu", "UrDvajYu"]);
}

#[test]
fn sutra_5_4_132() {
    assert_has_bahuvrihi("SArNga", "Danus", &["SArNgaDanvan"]);
    assert_has_bahuvrihi("aDijya", "Danus", &["aDijyaDanvan"]);
}

#[ignore]
#[test]
fn sutra_5_4_134() {
    assert_has_bahuvrihi("yuvati", "jAyA", &["yuvajAni"]);
    assert_has_bahuvrihi("vfdDa", "jAyA", &["vfdDajAni"]);
}

#[test]
fn sutra_5_4_135() {
    assert_has_bahuvrihi("ud", "ganDa", &["udganDi"]);
    assert_has_bahuvrihi("pUti", "ganDa", &["pUtiganDi"]);
    assert_has_bahuvrihi("su", "ganDa", &["suganDi"]);
    assert_has_bahuvrihi("suraBi", "ganDa", &["suraBiganDi"]);

    // The "tIvraganDaka" form is derived by the optional 5.4.154 but is not actually seen in
    // literature.
    assert_has_bahuvrihi("tIvra", "ganDa", &["tIvraganDa", "tIvraganDaka"]);
    // TODO: suganDa in other sense
}

#[test]
fn sutra_5_4_140() {
    assert_has_bahuvrihi("dvi", "pAda", &["dvipAd"]);
    assert_has_bahuvrihi("su", "pAda", &["supAd"]);
}

#[test]
fn sutra_5_4_148() {
    assert_has_bahuvrihi("ud", "kAkuda", &["utkAkud"]);
    assert_has_bahuvrihi("vi", "kAkuda", &["vikAkud"]);
}

#[test]
fn sutra_5_4_149() {
    assert_has_bahuvrihi("pUrRa", "kAkuda", &["pUrRakAkud", "pUrRakAkuda"]);
}

#[test]
fn sutra_5_4_150() {
    assert_has_bahuvrihi("su", "hfdaya", &["suhfd", "suhfdaya"]);
}

#[test]
fn sutra_5_4_151() {
    let sarpis = create_krdanta("sarpis", &[], &d("sf\\px~", Bhvadi), Unadi::isi);
    let upanah = create_krdanta("upAnah", &["upa", "AN"], &d("Ra\\ha~^", Divadi), Krt::kvip);
    let avamukta = create_krdanta("avamukta", &["ava"], &d("mu\\cx~^", Tudadi), Krt::kta);

    assert_has_bahuvrihi("vyUQa", "uras", &["vyUQoraska"]);
    assert_has_bahuvrihi("priya", &sarpis, &["priyasarpizka"]);
    // 2.2.24.1 may delete the dhatu and the krt after the prAdi `ava`.
    assert_has_bahuvrihi(avamukta, &upanah, &["avamuktopAnatka", "avopAnatka"]);

    // Use ekavacana to trigger the kap pratyaya
    assert_has_samasas(&bahuvrihi("priya", "payas", true), &["priyapayaska"]);
    assert_has_samasas(&bahuvrihi("bahu", "lakzmI", true), &["bahulakzmIka"]);
    assert_has_samasas(&bahuvrihi("priya", "anaquh", true), &["priyAnaqutka"]);
    assert_has_samasas(&bahuvrihi("eka", "pums", true), &["ekapuMska", "ekapu~ska"]);
}

#[test]
fn sutra_5_4_152() {
    let dandin = create_taddhitanta("daRqin", "daRqa", ini);
    let x = bahuvrihi("bahu", dandin, false).with_stri(true);
    assert_has_samasas(&x, &["bahudaRqikA"]);
}

#[test]
fn sutra_5_4_153() {
    use vidyut_prakriya::args::StriArtha;
    let kumari = create_stryanta("kumArI", "kumAra").with_artha(StriArtha::VayasiPrathame);
    let bahukumarika = bahuvrihi("bahu", &kumari, false);
    assert_has_samasas(&bahukumarika, &["bahukumArIka"]);
    let kartf = create_krdanta("kartf", &[], &d("qukf\\Y", Tanadi), Krt::tfc);
    let bahukartruka = bahuvrihi("bahu", &kartf, false);
    assert_has_samasas(&bahukartruka, &["bahukartfka"]);
}

#[test]
fn sutra_5_4_155() {
    use vidyut_prakriya::args::SamasaArtha::Samjnayam;

    // Without the artha, kap is optional (5.4.154) and the other kap rules still apply.
    assert_has_bahuvrihi("padma", "nABa", &["padmanABa", "padmanABaka"]);
    assert_has_bahuvrihi("viSva", "karman", &["viSvakarman", "viSvakarmaka"]);

    // As a name, kap is blocked.
    assert_has_artha_bahuvrihi("padma", "nABa", Samjnayam, &["padmanABa"]);
    assert_has_artha_bahuvrihi("viSva", "karman", Samjnayam, &["viSvakarman"]);

    // 5.4.151 uraHprabhfti
    assert_has_bahuvrihi("vyUQa", "uras", &["vyUQoraska"]);
    assert_has_artha_bahuvrihi("vyUQa", "uras", Samjnayam, &["vyUQoras"]);
    // 5.4.153 nadI and words in f
    assert_has_bahuvrihi("bahu", "kartf", &["bahukartfka"]);
    assert_has_artha_bahuvrihi("bahu", "kartf", Samjnayam, &["bahukartf"]);

    // Other samasanta pratyayas are not affected.
    assert_has_artha_bahuvrihi("sa", "rajas", Samjnayam, &["sarajasa"]);
}


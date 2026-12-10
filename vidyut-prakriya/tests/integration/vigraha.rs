//! Tests for `Vyakarana::derive_vigrahas`, which writes the vigraha-vakya of a samasa.
extern crate test_utils;
use test_utils::*;
use vidyut_prakriya::args::SamasaType;
use vidyut_prakriya::args::{Linga, Pratipadika, Samasa, Subanta, Vacana, Vibhakti};
use vidyut_prakriya::Vyakarana;

fn pum(text: &str, vibhakti: Vibhakti) -> Subanta {
    Subanta::new(
        SafePratipadika::from(text).0,
        Linga::Pum,
        vibhakti,
        Vacana::Eka,
    )
}

fn avyaya(text: &str) -> Subanta {
    Subanta::avyaya(SafePratipadika::from(text).0)
}

fn samasa(padas: Vec<Subanta>, samasa_type: SamasaType) -> Samasa {
    Samasa::builder()
        .padas(padas)
        .samasa_type(samasa_type)
        .build()
        .unwrap()
}

fn assert_vigraha(s: &Samasa, expected: &[&str]) {
    let v = Vyakarana::new();
    let mut actual = v.derive_vigrahas(s).expect("has a vigraha");
    actual.sort();
    let mut expected: Vec<_> = expected.iter().map(|x| x.to_string()).collect();
    expected.sort();
    assert_eq!(actual, expected);
}

#[test]
fn tatpurusha_vigraha_uses_the_vibhakti_of_the_first_pada() {
    use Vibhakti::*;
    assert_vigraha(&tatpurusha("kazwa", "Srita", Dvitiya), &["kazwam SritaH"]);
    // SaNkulA is feminine.
    let s = samasa(
        vec![
            Subanta::new(nyap("SaNkulA"), Linga::Stri, Trtiya, Vacana::Eka),
            pum("KaRqa", Prathama),
        ],
        SamasaType::Tatpurusha,
    );
    assert_vigraha(&s, &["SaNkulayA KaRqaH"]);
    assert_vigraha(&tatpurusha("yUpa", "dAru", Caturthi), &["yUpAya dAruH"]);
    assert_vigraha(
        &tatpurusha("vfka", "Baya", Panchami),
        &["( vfkAd / vfkAt ) BayaH"],
    );
    assert_vigraha(&tatpurusha("rAjan", "puruza", Sasthi), &["rAjYaH puruzaH"]);
    assert_vigraha(&tatpurusha("akza", "SORqa", Saptami), &["akze SORqaH"]);
}

#[test]
fn short_forms_are_written_as_full_words() {
    use Vibhakti::*;
    let with = |first: &str, uttara: Subanta, t: SamasaType| samasa(vec![avyaya(first), uttara], t);
    // su, ku and dur are not words, so the vigraha uses SoBana (or the avyaya suzWu), kutsita and
    // duzwa.
    assert_vigraha(
        &with("su", pum("puruza", Prathama), SamasaType::Tatpurusha),
        &["SoBanaH puruzaH", "suzWu puruzaH"],
    );
    assert_vigraha(
        &with("ku", pum("puruza", Prathama), SamasaType::Tatpurusha),
        &["kutsitaH puruzaH"],
    );
    assert_vigraha(
        &with("dur", pum("janma", Prathama), SamasaType::Tatpurusha),
        &["duzwaH janmaH"],
    );
    // The full word agrees with the next pada in linga.
    let kanya = Subanta::new(nyap("kanyA"), Linga::Stri, Prathama, Vacana::Eka);
    assert_vigraha(
        &with("su", kanya, SamasaType::Tatpurusha),
        &["SoBanA kanyA", "suzWu kanyA"],
    );
    let kula = Subanta::new(
        SafePratipadika::from("kula").0,
        Linga::Napumsaka,
        Prathama,
        Vacana::Eka,
    );
    assert_vigraha(
        &with("ku", kula, SamasaType::Tatpurusha),
        &["kutsitam kulam"],
    );
    // A full word is left as it is.
    assert_vigraha(
        &with("kutsita", pum("puruza", Prathama), SamasaType::Tatpurusha),
        &["kutsita puruzaH"],
    );
}

#[test]
fn avyayibhava_keeps_the_short_form() {
    let s = samasa(
        vec![
            avyaya("su"),
            Subanta::new(
                SafePratipadika::from("madra").0,
                Linga::Pum,
                Vibhakti::Sasthi,
                Vacana::Bahu,
            ),
        ],
        SamasaType::Avyayibhava,
    );
    assert_vigraha(&s, &["madrARAm samfdDiH"]);
}

#[test]
fn nan_tatpurusha_vigraha_writes_na() {
    assert_vigraha(&avyaya_tatpurusha("naY", "brAhmaRa"), &["na brAhmaRaH"]);
}

#[test]
fn kevala_vigraha_is_the_padas_in_order() {
    use Vibhakti::*;
    let s = samasa(vec![avyaya("na"), pum("eka", Prathama)], SamasaType::Kevala);
    assert_vigraha(&s, &["na ekaH"]);

    let s = samasa(
        vec![avyaya("na"), pum("eka", Prathama), pum("mAya", Prathama)],
        SamasaType::Kevala,
    );
    assert_vigraha(&s, &["na ekaH mAyaH"]);
}

#[test]
fn dvandva_vigraha_follows_each_member_with_ca() {
    use Vibhakti::*;
    let padas = vec![pum("rAma", Prathama), pum("kfzRa", Prathama)];
    assert_vigraha(
        &samasa(padas.clone(), SamasaType::Dvandva),
        &["rAmaH ca kfzRaH ca"],
    );
    assert_vigraha(
        &samasa(padas, SamasaType::SamaharaDvandva),
        &["rAmaH ca kfzRaH ca anayoH samAhAraH"],
    );

    let padas = vec![
        pum("rAma", Prathama),
        pum("kfzRa", Prathama),
        pum("arjuna", Prathama),
    ];
    assert_vigraha(
        &samasa(padas, SamasaType::SamaharaDvandva),
        &["rAmaH ca kfzRaH ca arjunaH ca eteSAM samAhAraH"],
    );
}

#[test]
fn karmadharaya_vigraha_has_a_tad_that_agrees_with_the_second_pada() {
    use Vibhakti::*;
    let s = samasa(
        vec![pum("kfzRa", Prathama), pum("sarpa", Prathama)],
        SamasaType::Karmadharaya,
    );
    assert_vigraha(&s, &["kfzRaH ca saH sarpaH ca"]);

    // A neuter second pada: nIlam ca tat utpalam ca.
    let neuter = |text: &str| {
        Subanta::new(
            SafePratipadika::from(text).0,
            Linga::Napumsaka,
            Prathama,
            Vacana::Eka,
        )
    };
    let s = samasa(
        vec![neuter("nIla"), neuter("utpala")],
        SamasaType::Karmadharaya,
    );
    assert_vigraha(&s, &["nIlam ca ( tad / tat ) utpalam ca"]);
}

#[test]
fn bahuvrihi_vigraha_ends_with_yasya_sah() {
    use Vibhakti::*;
    let neuter = |text: &str| {
        Subanta::new(
            SafePratipadika::from(text).0,
            Linga::Napumsaka,
            Prathama,
            Vacana::Eka,
        )
    };
    // padmanABa: the lotus is his navel.
    let s = samasa(
        vec![neuter("padma"), pum("nABa", Prathama)],
        SamasaType::Bahuvrihi,
    );
    assert_vigraha(&s, &["padmam nABaH yasya saH"]);

    // A vyadhikarana bahuvrihi keeps the vibhakti of each pada.
    let s = samasa(
        vec![
            neuter("dAman"),
            Subanta::new(
                SafePratipadika::from("udara").0,
                Linga::Napumsaka,
                Saptami,
                Vacana::Eka,
            ),
        ],
        SamasaType::Bahuvrihi,
    );
    assert_vigraha(&s, &["dAma udare yasya saH"]);

    // A feminine bahuvrihi.
    let s = samasa(
        vec![neuter("padma"), pum("nABa", Prathama)],
        SamasaType::Bahuvrihi,
    )
    .with_stri(true);
    assert_vigraha(&s, &["padmam nABaH yasyAH sA"]);
}

#[test]
fn bahuvrihi_vigraha_can_use_another_form_of_yad() {
    use Vibhakti::*;
    let neuter = |text: &str| {
        Subanta::new(
            SafePratipadika::from(text).0,
            Linga::Napumsaka,
            Prathama,
            Vacana::Eka,
        )
    };
    let yad = |vibhakti| {
        Subanta::new(
            SafePratipadika::from("yad").0,
            Linga::Pum,
            vibhakti,
            Vacana::Eka,
        )
    };
    // prAptodaka: the village that has reached water.
    let padas = vec![neuter("prApta"), neuter("udaka")];
    let s = samasa(padas.clone(), SamasaType::Bahuvrihi).with_vigraha_pada(yad(Dvitiya));
    assert_vigraha(&s, &["prAptam udakam yam saH"]);

    let s = samasa(padas, SamasaType::Bahuvrihi).with_vigraha_pada(yad(Saptami));
    assert_vigraha(&s, &["prAptam udakam yasmin saH"]);
}

#[test]
fn nested_samasa_pada_is_written_as_its_compound() {
    use Vibhakti::*;
    // The first pada is the kevala nEka. It is written as its own compound, with its sup.
    let naika = samasa(vec![avyaya("na"), pum("eka", Prathama)], SamasaType::Kevala);
    let s = samasa(
        vec![
            Subanta::new(
                Pratipadika::Samasa(Box::new(naika)),
                Linga::Pum,
                Prathama,
                Vacana::Eka,
            ),
            pum("mAya", Prathama),
        ],
        SamasaType::Bahuvrihi,
    );
    assert_vigraha(&s, &["nEkaH mAyaH yasya saH"]);
}

#[test]
fn samahara_dvigu_vigraha_is_the_genitive_of_each_pada() {
    assert_vigraha(
        &dvigu("paYcan", "pAtra", true),
        &["paYcAnAm pAtrARAm samAhAraH"],
    );
    assert_vigraha(&dvigu("tri", "loka", true), &["trayARAm lokAnAm samAhAraH"]);
    // The dual for "dvi".
    assert_vigraha(&dvigu("dvi", "pAtra", true), &["dvayoH pAtrayoH samAhAraH"]);
}

#[test]
fn avyayibhava_vigraha_depends_on_the_avyaya() {
    use Vibhakti::*;
    let avyayibhava =
        |a: &str, b: &str| samasa(vec![avyaya(a), pum(b, Prathama)], SamasaType::Avyayibhava);
    // The Kashika on 2.1.6.
    let stri_bahu = samasa(
        vec![
            avyaya("aDi"),
            Subanta::new(nyap("strI"), Linga::Stri, Prathama, Vacana::Bahu),
        ],
        SamasaType::Avyayibhava,
    );
    assert_vigraha(&stri_bahu, &["strIzu aDikftya"]);
    assert_vigraha(&avyayibhava("upa", "kumBa"), &["kumBasya samIpam"]);
    assert_vigraha(&avyayibhava("su", "madra"), &["madrasya samfdDiH"]);
    assert_vigraha(&avyayibhava("dur", "yavana"), &["yavanasya fdDeH aBAvaH"]);
    assert_vigraha(&avyayibhava("nir", "makzika"), &["makzikasya aBAvaH"]);
    assert_vigraha(&avyayibhava("ati", "hima"), &["himasya atyayaH"]);
    assert_vigraha(
        &avyayibhava("yaTA", "Sakti"),
        &["Saktim anatikramya", "ye ye SaktayaH"],
    );

    // An avyaya with several senses gives a vigraha for each sense.
    assert_vigraha(
        &avyayibhava("anu", "raTa"),
        &["raTasya paScAt", "raTasya AnupUrvyeRa", "raTam anu"],
    );
    assert_vigraha(
        &avyayibhava("sa", "cakra"),
        &["yugapat cakram", "cakram api aparityajya"],
    );

    // A vipsa repeats the noun.
    assert_vigraha(
        &avyayibhava("prati", "arTa"),
        &["arTam arTam prati", "arTam prati"],
    );
}

#[test]
fn avyayibhava_vigraha_of_an_avyaya_with_no_listed_sense_follows_the_noun() {
    use Vibhakti::*;
    // The noun keeps the vibhakti that it was given with.
    let s = |vibhakti| {
        samasa(
            vec![
                avyaya("UrDva"),
                Subanta::new(
                    SafePratipadika::from("deha").0,
                    Linga::Napumsaka,
                    vibhakti,
                    Vacana::Eka,
                ),
            ],
            SamasaType::Avyayibhava,
        )
    };
    // The pancami of `deha` has two forms, and both are written.
    assert_vigraha(&s(Panchami), &["( dehAd / dehAt ) UrDva"]);
    assert_vigraha(&s(Prathama), &["deham UrDva"]);
}

#[test]
fn avyayibhava_vigraha_of_yatha_and_the_pancami_avyayas() {
    use Vibhakti::*;
    let avyayibhava =
        |a: &str, b: &str| samasa(vec![avyaya(a), pum(b, Prathama)], SamasaType::Avyayibhava);
    // 2.1.7: ye ye vfdDAH (with the yad of the noun's linga).
    assert_vigraha(
        &avyayibhava("yaTA", "vfdDa"),
        &["vfdDam anatikramya", "ye ye vfdDAH"],
    );
    // 2.1.12 and 2.1.13: the noun is in the pancami. (8.4.56 makes the final `d` optionally `t`.)
    assert_vigraha(
        &avyayibhava("apa", "trigarta"),
        &["apa ( trigartAd / trigartAt )"],
    );
    assert_vigraha(
        &avyayibhava("bahis", "grAma"),
        &["bahiH ( grAmAd / grAmAt )"],
    );
    assert_vigraha(
        &avyayibhava("A", "pATaliputra"),
        &["A ( pATaliputrAd / pATaliputrAt )"],
    );
    // 2.1.14: agnim aBi.
    assert_vigraha(&avyayibhava("aBi", "agni"), &["agnim aBi"]);
}

fn steps(s: &Samasa) -> Vec<(Vec<String>, Vec<String>)> {
    let v = Vyakarana::new();
    v.derive_vigraha_steps(s)
        .expect("has a vigraha")
        .into_iter()
        .map(|step| (step.samasa, step.vigrahas))
        .collect()
}

fn strings(x: &[&str]) -> Vec<String> {
    x.iter().map(|s| s.to_string()).collect()
}

#[test]
fn vigraha_steps_break_down_each_nested_samasa() {
    use Vibhakti::*;
    // nEkamAya: na eka mAyA yasya saH. The first pada is the kevala nEka.
    let naika = samasa(vec![avyaya("na"), pum("eka", Prathama)], SamasaType::Kevala);
    let s = samasa(
        vec![
            Subanta::new(
                Pratipadika::Samasa(Box::new(naika)),
                Linga::Pum,
                Prathama,
                Vacana::Eka,
            ),
            pum("mAya", Prathama),
        ],
        SamasaType::Bahuvrihi,
    );
    let actual = steps(&s);
    assert_eq!(actual.len(), 2);
    assert_eq!(actual[0].1, strings(&["nEkaH mAyaH yasya saH"]));
    assert_eq!(actual[1], (strings(&["nEka"]), strings(&["na ekaH"])));
}

#[test]
fn vigraha_steps_follow_depth_first_order() {
    use Vibhakti::*;
    // The first pada is a tatpurusha and the second pada is a kevala.
    let rajapurusha = tatpurusha("rAjan", "puruza", Sasthi);
    let naika = samasa(vec![avyaya("na"), pum("eka", Prathama)], SamasaType::Kevala);
    let as_pada = |s: Samasa| {
        Subanta::new(
            Pratipadika::Samasa(Box::new(s)),
            Linga::Pum,
            Prathama,
            Vacana::Eka,
        )
    };
    let s = samasa(
        vec![as_pada(rajapurusha), as_pada(naika)],
        SamasaType::Dvandva,
    );
    let actual = steps(&s);
    assert_eq!(actual.len(), 3);
    assert_eq!(actual[1].0, strings(&["rAjapuruza"]));
    assert_eq!(actual[1].1, strings(&["rAjYaH puruzaH"]));
    assert_eq!(actual[2].0, strings(&["nEka"]));
    assert_eq!(actual[2].1, strings(&["na ekaH"]));
}

#[test]
fn vigraha_steps_skip_a_nested_samasa_that_has_no_vigraha() {
    use Vibhakti::*;
    let nested = samasa(
        vec![pum("mahat", Prathama), pum("rAja", Prathama)],
        SamasaType::Ekadeshin,
    );
    let s = samasa(
        vec![
            Subanta::new(
                Pratipadika::Samasa(Box::new(nested)),
                Linga::Pum,
                Prathama,
                Vacana::Eka,
            ),
            pum("mAya", Prathama),
        ],
        SamasaType::Bahuvrihi,
    );
    assert_eq!(steps(&s).len(), 1);

    // If the outer samasa has no vigraha, there are no steps at all.
    let v = Vyakarana::new();
    let outer = samasa(
        vec![pum("mahat", Prathama), pum("rAja", Prathama)],
        SamasaType::Ekadeshin,
    );
    assert_eq!(v.derive_vigraha_steps(&outer), None);
}

#[test]
fn types_without_a_vigraha_return_none() {
    use Vibhakti::*;
    let v = Vyakarana::new();
    let padas = vec![pum("mahat", Prathama), pum("rAja", Prathama)];
    assert_eq!(
        v.derive_vigrahas(&samasa(padas.clone(), SamasaType::Ekadeshin)),
        None
    );
    // An avyayibhava whose first pada is not an avyaya.
    assert_eq!(
        v.derive_vigrahas(&samasa(padas, SamasaType::Avyayibhava)),
        None
    );
}

#[test]
fn dvigu_vigraha_has_the_padas_in_their_vibhakti() {
    use Vibhakti::*;
    // A dvigu that is not a group: the numeral and the noun, as written.
    let bahu = |text: &str, linga, vibhakti| {
        Subanta::new(SafePratipadika::from(text).0, linga, vibhakti, Vacana::Bahu)
    };
    let s = samasa(
        vec![
            bahu("paYcan", Linga::Pum, Prathama),
            bahu("go", Linga::Pum, Prathama),
        ],
        SamasaType::Dvigu,
    );
    assert_vigraha(&s, &["paYca gAvaH"]);

    // The numeral and noun may be in another vibhakti, and an uttarapada may follow them.
    let s = samasa(
        vec![
            Subanta::new(
                SafePratipadika::from("tri").0,
                Linga::Stri,
                Sasthi,
                Vacana::Bahu,
            ),
            Subanta::new(
                SafePratipadika::from("kakuB").0,
                Linga::Stri,
                Sasthi,
                Vacana::Bahu,
            ),
            Subanta::new(
                SafePratipadika::from("DAman").0,
                Linga::Napumsaka,
                Prathama,
                Vacana::Eka,
            ),
        ],
        SamasaType::Dvigu,
    );
    assert_vigraha(&s, &["tisfRAm kakuBAm DAma"]);
}

#[test]
fn the_forms_of_a_word_are_written_together() {
    use Vibhakti::*;
    // A word with several forms is written once, in parentheses, with its forms separated by ` / `. This stands
    // for every sentence that chooses one form of each word.
    let s = samasa(
        vec![pum("vfka", Panchami), pum("Baya", Prathama)],
        SamasaType::Tatpurusha,
    );
    let v = Vyakarana::new();
    assert_eq!(
        v.derive_vigrahas(&s),
        Some(vec!["( vfkAd / vfkAt ) BayaH".to_string()])
    );

    // Two words with several forms: the "yad" and the "tad" both have a pausal form.
    let yad = Subanta::new(
        SafePratipadika::from("yad").0,
        Linga::Pum,
        Panchami,
        Vacana::Eka,
    );
    let s = samasa(
        vec![pum("rAma", Prathama), pum("Baya", Prathama)],
        SamasaType::Bahuvrihi,
    )
    .with_vigraha_pada(yad);
    assert_eq!(
        v.derive_vigrahas(&s),
        Some(vec!["rAmaH BayaH ( yasmAd / yasmAt ) saH".to_string()])
    );
}

#[test]
fn a_dvigu_step_has_the_linga_that_the_sutras_give() {
    use SamasaType::*;
    let v = Vyakarana::new();

    // `triloka` is feminine (4.1.21.1) though `tri` and `loka` are masculine.
    let triloka = samasa(
        vec![
            pum("tri", Vibhakti::Prathama),
            pum("loka", Vibhakti::Prathama),
        ],
        SamaharaDvigu,
    );
    let steps = v.derive_vigraha_steps(&triloka).expect("has a vigraha");
    assert_eq!(steps[0].linga, Some(Linga::Stri));

    // The linga that the samasa was given with does not change that.
    let steps = v
        .derive_vigraha_steps_with_linga(&triloka, Linga::Pum)
        .expect("has a vigraha");
    assert_eq!(steps[0].linga, Some(Linga::Stri));

    // A samasa that no sutra gives a linga has the one it was given with.
    let rajapuruza = samasa(
        vec![
            pum("rAjan", Vibhakti::Sasthi),
            pum("puruza", Vibhakti::Prathama),
        ],
        Tatpurusha,
    );
    assert_eq!(
        v.derive_vigraha_steps(&rajapuruza).expect("ok")[0].linga,
        None
    );
    assert_eq!(
        v.derive_vigraha_steps_with_linga(&rajapuruza, Linga::Pum)
            .expect("ok")[0]
            .linga,
        Some(Linga::Pum)
    );
}

/// A neuter pada in the nominative singular.
fn neuter_pada(text: &str) -> Subanta {
    Subanta::new(
        SafePratipadika::from(text).0,
        Linga::Napumsaka,
        Vibhakti::Prathama,
        Vacana::Eka,
    )
}

#[test]
fn bahuvrihi_vigraha_keeps_a_member_that_2_2_24_2_deletes() {
    use Vibhakti::*;
    // `naY vidyamAna putra` can derive `aputra`, but the vigraha has every member.
    let s = samasa(
        vec![
            avyaya("naY"),
            pum("vidyamAna", Prathama),
            pum("putra", Prathama),
        ],
        SamasaType::Bahuvrihi,
    );
    assert_vigraha(&s, &["na vidyamAnaH putraH yasya saH"]);
}

#[test]
fn saha_bahuvrihi_vigraha_is_in_the_prathama() {
    use Vibhakti::*;
    // 2.2.28
    let padas = vec![avyaya("saha"), pum("putra", Trtiya)];
    let s = samasa(padas, SamasaType::Bahuvrihi);
    assert_vigraha(&s, &["saha putreRa yaH saH"]);
    assert_vigraha(&s.with_stri(true), &["saha putreRa yA sA"]);
}

#[test]
fn bahuvrihi_vigraha_keeps_the_iva_that_2_2_24_3_deletes() {
    // `puzkara iva akzan` derives `puzkarAkza`, but the vigraha has `iva`.
    //
    // TODO: the vigraha should follow the linga and the vacana in each sup. For now, give the
    // padas as neuter.
    let s = samasa(
        vec![neuter_pada("puzkara"), avyaya("iva"), neuter_pada("akzan")],
        SamasaType::Bahuvrihi,
    );
    // The pratipadika is `akzan`, which declines like `karman`, so the vigraha has `akza`.
    assert_vigraha(&s, &["puzkaram iva akza yasya saH"]);
}

#[test]
fn bahuvrihi_vigraha_has_every_one_of_three_members() {
    use Vibhakti::*;
    let s = samasa(
        vec![
            pum("dIrGa", Prathama),
            pum("bAhu", Prathama),
            pum("kuRqala", Prathama),
        ],
        SamasaType::Bahuvrihi,
    );
    assert_vigraha(&s, &["dIrGaH bAhuH kuRqalaH yasya saH"]);
}

#[test]
fn feminine_bahuvrihi_vigraha_has_every_one_of_three_members() {
    use Vibhakti::*;
    let s = samasa(
        vec![
            pum("dIrGa", Prathama),
            pum("bAhu", Prathama),
            pum("kuRqala", Prathama),
        ],
        SamasaType::Bahuvrihi,
    )
    .with_stri(true);
    assert_vigraha(&s, &["dIrGaH bAhuH kuRqalaH yasyAH sA"]);
}

#[test]
fn the_vigraha_does_not_depend_on_what_the_derivation_deletes() {
    use Vibhakti::*;
    let v = Vyakarana::new();
    let s = samasa(
        vec![
            avyaya("naY"),
            pum("vidyamAna", Prathama),
            pum("putra", Prathama),
        ],
        SamasaType::Bahuvrihi,
    );
    // The derivation has a form without `vidyamAna` and a form with it.
    let mut forms: Vec<_> = v.derive_samasas(&s).iter().map(|p| p.text()).collect();
    forms.sort();
    assert!(forms.contains(&"aputra".to_string()));
    assert!(forms.contains(&"avidyamAnaputra".to_string()));
    // The vigraha is the same either way, and it is the same after the derivation.
    assert_vigraha(&s, &["na vidyamAnaH putraH yasya saH"]);

    let s = samasa(
        vec![neuter_pada("puzkara"), avyaya("iva"), neuter_pada("akzan")],
        SamasaType::Bahuvrihi,
    );
    let forms: Vec<_> = v.derive_samasas(&s).iter().map(|p| p.text()).collect();
    assert!(forms.contains(&"puzkarAkza".to_string()));
    assert_vigraha(&s, &["puzkaram iva akza yasya saH"]);
}

//! SLP1 labels for the `arTa` values of Lisp expressions.
//!
//! The artha enums are named in Rust style (`TasyaApatyam`). In an expression we spell them as the
//! sūtras do: SLP1, one hyphen between words, with the sandhi undone (`tasya-apatyam`). The enums
//! themselves are unchanged, and their Rust names are still accepted as aliases.
use crate::args::{DhatuArtha, KrtArtha, SamasaArtha, StriArtha, TaddhitaArtha};
use TaddhitaArtha::*;

/// The label of each `KrtArtha`. Keep in sync with `KrtArtha::iter`.
pub const KRT_ARTHA_LABELS: &[(KrtArtha, &str)] = &[
    (
        KrtArtha::TacchilaTaddharmaTatsadhukara,
        "tacCIla-tadDarma-tatsADukAra",
    ),
    (KrtArtha::Bhava, "BAva"),
    (KrtArtha::Murti, "mUrti"),
    (KrtArtha::Desha, "deSa"),
    (KrtArtha::Samjna, "saMjYA"),
    (KrtArtha::Shilpa, "Silpam"),
    (KrtArtha::Karta, "kartA"),
    (KrtArtha::Karana, "karaRa"),
];

/// The label of each `DhatuArtha`, spelled as in the sutras. Keep in sync with `DhatuArtha`.
pub const DHATU_ARTHA_LABELS: &[(DhatuArtha, &str)] = &[
    (DhatuArtha::Vidhunana, "viDUnane"),
    (DhatuArtha::Snehavipatana, "snehavipAtane"),
    (DhatuArtha::Hetubhaya, "hetuBaye"),
    (DhatuArtha::Gati, "gatO"),
];

/// The label of each `StriArtha`. Keep in sync with `StriArtha`.
pub const STRI_ARTHA_LABELS: &[(StriArtha, &str)] = &[
    (StriArtha::VayasiPrathame, "vayasi-praTame"),
    (StriArtha::ManushyaJati, "manuzya-jAtiH"),
    (StriArtha::ApraniJati, "aprARi-jAtiH"),
];

/// The label of each `SamasaArtha`. Keep in sync with `SamasaArtha`.
pub const SAMASA_ARTHA_LABELS: &[(SamasaArtha, &str)] = &[
    (SamasaArtha::Samjnayam, "saMjYAyAm"),
    (SamasaArtha::Akrosha, "AkroSa"),
];

/// The label of each `TaddhitaArtha`. Keep in sync with `TaddhitaArtha::iter`.
pub const TADDHITA_ARTHA_LABELS: &[(TaddhitaArtha, &str)] = &[
    (TasyaApatyam, "tasya-apatyam"),
    (TasyaApatyamTannamika, "tasya-apatyam-tannAmika"),
    (Gotra, "gotram"),
    (Jatau, "jAtO"),
    (Janapada, "janapadaH"),
    (TenaRaktam, "tena-raktam"),
    (SamskrtamBhaksha, "saMskftam-BakzAH"),
    (SaAsyaDevata, "sA-asya-devatA"),
    (TasyaSamuha, "tasya-samUhaH"),
    (TasyaVishayoDeshe, "tasya-vizayaH-deSe"),
    (TadAdhiteTadVeda, "tad-aDIte-tad-veda"),
    (Caturarthika, "caturarTika"),
    (Sheshe, "SezE"),
    (TatraJata, "tatra-jAtaH"),
    (TatraKrtaLabdhaKritaKushala, "tatra-kfta-labDa-krIta-kuSala"),
    (TatraPrayabhava, "tatra-prAyaBava"),
    (TatraSambhute, "tatra-saMBUte"),
    (TatraBhava, "tatra-BavaH"),
    (TataAgata, "tata-Agata"),
    (AsyaNivasa, "asya-nivAsaH"),
    (Bhakti, "BaktiH"),
    (TenaProktam, "tena-proktam"),
    (TenaKrte, "tena-kfte"),
    (TasyaIdam, "tasya-idam"),
    (TasyaVikara, "tasya-vikAraH"),
    (TasyaAvayava, "tasya-avayavaH-prARyozaDivfkzeByaH"),
    (TenaDivyatiJayatiJitam, "tena-dIvyati-jayati-jitam"),
    (TenaSamskrtam, "tena-saMskftam"),
    (TenaTarati, "tena-tarati"),
    (TenaCarati, "tena-carati"),
    (TenaJivati, "tena-jIvati"),
    (TenaHarati, "tena-harati"),
    (TenaNirvrtte, "tena-nirvftte"),
    (TenaSamsrshte, "tena-saMsfzwe"),
    (TenaUpasikte, "tena-upasikte"),
    (Vartate, "vartate"),
    (PrayacchatiGarhyam, "prayacCati-garhyam"),
    (Unchati, "uYCati"),
    (TadRakshati, "tad-rakzati"),
    (Karoti, "karoti"),
    (Hanti, "hanti"),
    (Grhnati, "gfhRAti"),
    (Carati, "carati"),
    (Eti, "eti"),
    (Samavaiti, "samavEti"),
    (Pashyati, "paSyati"),
    (TasyaDharmyam, "tasya-Darmyam"),
    (TadAsyaPanyam, "tad-asya-paRyam"),
    (Praharanam, "praharaRam"),
    (Avakraya, "avakrayaH"),
    (Shilpam, "Silpam"),
    (Mati, "matiH"),
    (Shilam, "SIlam"),
    (KarmaAdhyayaneVrttam, "karma-aDyayane-vfttam"),
    (HitamBhaksha, "hitam-BakzAH"),
    (TadAsmaiDiyateNiyuktam, "tad-asmE-dIyate-niyuktam"),
    (Niyuktam, "niyuktam"),
    (Vyavaharati, "vyavaharati"),
    (Vasati, "vasati"),
    (TadVahati, "tad-vahati"),
    (TadVidhyati, "tad-viDyati"),
    (Labdha, "labDa"),
    (Gata, "gata"),
    (AsminDrshyam, "asmin-dfSyam"),
    (AsyaAbarhi, "asya-Abarhi"),
    (Samyukta, "saMyukta"),
    (Anapeta, "anapeta"),
    (Nirmita, "nirmita"),
    (Priya, "priya"),
    (TatraSadhu, "tatra-sADuH"),
    (TatraVasi, "tatra-vAsin"),
    (TasmaiHitam, "tasmE-hitam"),
    (TadarthamVikrtehPrakrtau, "tadartham-vikfteH-prakftO"),
    (TadAsyaTadAsminSyat, "tad-asya-tad-asmin-syAt"),
    (TenaKritam, "tena-krItam"),
    (TasyaNimittamSamyogotpattau, "tasya-nimittam-saMyogotpattO"),
    (TasyaIshvara, "tasya-ISvaraH"),
    (TatraVidita, "tatra-viditaH"),
    (TasyaVapa, "tasya-vApaH"),
    (
        TadAsminVrddhiAyaLabhaSulkaUpada,
        "tad-asmin-vfdDi-Aya-laBa-Sulka-upadA",
    ),
    (TadDharatiVahatiAvahati, "tad-Darati-vahati-Avahati"),
    (SambhavatiAharatiPacati, "saMBavati-Aharati-pacati"),
    (TadAsyaParimanam, "tad-asya-parimAnam"),
    (TadArhati, "tad-arhati"),
    (TadVartayati, "tad-vartayati"),
    (Apanna, "Apanna"),
    (Gacchati, "gacCati"),
    (AbhigamanamArhati, "aBigamanam-arhati"),
    (Ahrtam, "Ahftam"),
    (TenaNirvrttam, "tena-nirvfttam"),
    (TamAdhisteBhrtoBhutoBhavi, "tam-aDizwaH-BftaH-BUtaH-BAvI"),
    (Vayasi, "vayasi"),
    (TenaTulyam, "tena-tulyam"),
    (TatraIva, "tatra-iva"),
    (TasyaIva, "tasya-iva"),
    (TadArham, "tad-arham"),
    (TasyaBhava, "tasya-BAvaH"),
    (TasyaKarman, "tasya-karma"),
    (GunavacanaBhava, "guRavacana-BAvaH"),
    (GunavacanaKarman, "guRavacana-karma"),
    (GunavacanaMatup, "guRavacana-matup"),
    (DhanyanamBhavaneKshetre, "DAnyAnAm-Bavane-kzetre"),
    (Krta, "kfta"),
    (Darshana, "darSana"),
    (Vyapnoti, "vyApnoti"),
    (Prapnoti, "prApnoti"),
    (TadAnubhavati, "tad-anuBavati"),
    (Gami, "gamin"),
    (AlamGami, "alam-gamin"),
    (BhutaPurva, "BUta-pUrva"),
    (EkahaGama, "ekAha-gama"),
    (TasyaPakamula, "tasya-pAka-mUla"),
    (TasyaMula, "tasya-mUla"),
    (TenaVitta, "tena-vitta"),
    (TadAsyaSamjatam, "tad-asya-saYjAtam"),
    (TadAsyaPramanam, "tad-asya-pramARam"),
    (Parimana, "parimARa"),
    (Avasana, "avasAna"),
    (Adhika, "adhika"),
    (Nimana, "nimAna"),
    (Purana, "pUraRa"),
    (TatraKushala, "tatra-kuSala"),
    (TatraKama, "tatra-kAma"),
    (TatraAdyuna, "tatra-Adyuna"),
    (TatraParijata, "tatra-parijAta"),
    (Hari, "hari"),
    (AciraApahrta, "acira-apahfta"),
    (Karin, "kArin"),
    (Anvicchati, "anvicCati"),
    (Unmanah, "unmanAH"),
    (Drashtari, "draSwari"),
    (TadAsyaAstiAsmin, "tad-asya-asti-asmin"),
    (DigDeshaKala, "dik-deSa-kAla"),
    (Ajnate, "ajYAte"),
    (Kutsite, "kutsite"),
    (Anukampayam, "anukampAyAm"),
    (Tanutve, "tanutve"),
    (DvayorEka, "dvayoH-eka"),
    (BahunamEka, "bahUnAm-eka"),
    (Avakshepane, "avakzepaRe"),
    (Alpe, "alpe"),
    (Hrasve, "hrasve"),
    (IvePratikrtau, "ive-pratikftO"),
    (AyudhaJiviSangha, "AyuDa-jIvi-saNGa"),
    (AnatyantaGati, "anatyanta-gatO"),
    (Acchadana, "AcCAdana"),
    (Svarthe, "svArTe"),
    (Matsye, "matsye"),
    (KriyaAbhyavrttiGanana, "kriyA-aByAvftti-gaRana"),
    (PrakaraVacane, "prakAra-vacane"),
    (TatPrakrtaVacane, "tat-prakfta-vacane"),
    (Tadarthye, "tadarTye"),
    (Prashamsa, "praSaMsA"),
    (AbhutaTadbhava, "aBUta-tadBAve"),
];

/// Returns the label of `artha`.
pub fn krt_artha_label(artha: KrtArtha) -> &'static str {
    KRT_ARTHA_LABELS
        .iter()
        .find(|(a, _)| *a == artha)
        .map(|(_, l)| *l)
        .unwrap_or("")
}

/// Returns the label of `artha`.
pub fn taddhita_artha_label(artha: TaddhitaArtha) -> &'static str {
    TADDHITA_ARTHA_LABELS
        .iter()
        .find(|(a, _)| *a == artha)
        .map(|(_, l)| *l)
        .unwrap_or("")
}

/// Returns the artha whose label is `s`.
pub fn samasa_artha_from_label(s: &str) -> Option<SamasaArtha> {
    SAMASA_ARTHA_LABELS
        .iter()
        .find(|(_, l)| *l == s)
        .map(|(a, _)| *a)
}

/// Returns the artha whose label is `s`.
pub fn dhatu_artha_from_label(s: &str) -> Option<DhatuArtha> {
    DHATU_ARTHA_LABELS
        .iter()
        .find(|(_, l)| *l == s)
        .map(|(a, _)| *a)
}

/// Returns the artha whose label is `s`.
pub fn stri_artha_from_label(s: &str) -> Option<StriArtha> {
    STRI_ARTHA_LABELS
        .iter()
        .find(|(_, l)| *l == s)
        .map(|(a, _)| *a)
}

/// Returns the artha whose label is `s`.
pub fn krt_artha_from_label(s: &str) -> Option<KrtArtha> {
    KRT_ARTHA_LABELS
        .iter()
        .find(|(_, l)| *l == s)
        .map(|(a, _)| *a)
}

/// Returns the artha whose label is `s`.
pub fn taddhita_artha_from_label(s: &str) -> Option<TaddhitaArtha> {
    TADDHITA_ARTHA_LABELS
        .iter()
        .find(|(_, l)| *l == s)
        .map(|(a, _)| *a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_krt_artha_has_one_unique_label() {
        let labels: HashSet<_> = KRT_ARTHA_LABELS.iter().map(|(_, l)| *l).collect();
        assert_eq!(labels.len(), KRT_ARTHA_LABELS.len());
        assert_eq!(KRT_ARTHA_LABELS.len(), KrtArtha::iter().count());
        for (a, _) in KRT_ARTHA_LABELS {
            assert!(KrtArtha::iter().any(|x| x == *a), "{:?}", a);
        }
        for a in KrtArtha::iter() {
            assert_eq!(krt_artha_from_label(krt_artha_label(a)), Some(a));
        }
    }

    #[test]
    fn every_taddhita_artha_has_one_unique_label() {
        let labels: HashSet<_> = TADDHITA_ARTHA_LABELS.iter().map(|(_, l)| *l).collect();
        assert_eq!(labels.len(), TADDHITA_ARTHA_LABELS.len());
        assert_eq!(TADDHITA_ARTHA_LABELS.len(), TaddhitaArtha::iter().count());
        for a in TaddhitaArtha::iter() {
            let label = taddhita_artha_label(a);
            assert!(!label.is_empty(), "{:?}", a);
            assert_eq!(taddhita_artha_from_label(label), Some(a));
        }
    }

    #[test]
    fn labels_are_plain_slp1_words_joined_by_hyphens() {
        let all = KRT_ARTHA_LABELS
            .iter()
            .map(|(_, l)| *l)
            .chain(TADDHITA_ARTHA_LABELS.iter().map(|(_, l)| *l));
        for l in all {
            assert!(
                !l.is_empty()
                    && l.split('-').all(|w| {
                        !w.is_empty() && w.chars().all(|c| c.is_ascii_alphabetic())
                            || w.chars()
                                .all(|c| c.is_ascii_alphabetic() || c == 'M' || c == 'H')
                    }),
                "{}",
                l
            );
        }
    }
}

use crate::core::errors::*;
use enumset::EnumSetType;

/// An annotation on some `Term`.
///
/// `Tag` is a generalization of the traditional samjnA concept and models both traditional samjnas
/// and other long-term dependencies that we need to track during the derivation, such as whether
/// guna was performed in an earlier rule.
///
/// We use Rust's `enumset` crate to efficiently store tags in an array of unsigned integers.
///
///
/// # Naming conventions
///
/// We allow non-camel-case names so that we can name specific `Tag`s according to SLP1
/// conventions. Doing so lets us more easily distinguish among `Tag`s like `Nit`, `Yit`, Rit`, and
/// `nit`.
#[allow(non_camel_case_types)]
#[derive(Debug, EnumSetType)]
pub enum Tag {
    // Morpheme types
    Upasarga,
    Gati,
    Anga,
    Dhatu,
    MulaDhatu,
    /// Marks a dhatu used in the sense of vidhUnana (7.3.38).
    ArthaVidhunana,
    /// Marks a dhatu used in the sense of snehavipAtana (7.3.39).
    ArthaSnehavipatana,
    /// Marks a dhatu used in the sense of hetu-bhaya (1.3.68, 6.1.56, 6.1.57 and 7.3.40).
    ArthaHetubhaya,
    /// Marks a dhatu used in the sense of gati (7.3.42).
    ArthaGati,
    Ghu,
    Avyaya,
    Pratyaya,

    Samasa,
    Upasarjana,

    /// Marks a term that belongs to a finished base (a kṛdanta, taddhitānta, etc. that was built
    /// in its own sub-prakriya). Rules that build a dhātu's own derivation (vikaraṇa, dvitva,
    /// it-āgama, ...) do not run again for such a term.
    Siddha,
    /// Marks the `dhatu + Ric` pair of a dhatu's stem once `prepare_dhatu` is done, so that the
    /// rules that built the pair (7.2.116, 6.4.92, ...) are not applied to it again. Unlike
    /// `Siddha`, it does not close the rules that build a dhatu's own derivation.
    SanadiSettled,

    Pratipadika,
    Vibhakti,
    Sarvanama,
    Sarvanamasthana,
    Nipata,
    Nistha,
    Krtya,

    // TODO: can remove this group by using Morph instead.
    Tin,
    Sup,
    Krt,
    Nyap,
    Taddhita,

    // it-samjnas
    // ==========
    /// Placeholder *it* with no specific meaning.
    adit,
    /// (dhatu) prevents it-agama for nisthA pratyayas per 7.2.16 but allows it optionally in
    /// non-kartari usage per 7.2.17.
    Adit,
    /// (dhatu) indicates the mandatory use of num-Agama (vidi~ -> vind).
    idit,
    /// (dhatu) prevents it-Agama for nisthA pratyayas per 7.2.14.
    Idit,
    /// (dhatu) optionally allows it-agama for ktvA-pratyaya per 7.2.56.
    udit,
    /// (dhatu) optionally allows it-agama per 7.2.44.
    Udit,
    /// (dhatu) prevents shortening of the dhatu vowel when followed by Ni + caN per 7.4.2.
    fdit,
    /// (dhatu) indicates the use of aN-pratyaya in luN-lakAra per 3.1.55. (gamx~ -> agamat)
    xdit,
    /// (dhatu) prevents vrddhi in luN-lakara when followed by it-Agama per 7.2.5
    edit,
    /// (dhatu) indicates replacement of the "t" of a nistha-pratyaya with "n" per 8.2.45 (lagta ->
    /// lagna).
    odit,
    /// (krt) prevents guna and vrddhi. Causes samprasarana for vac-Adi roots (vac -> ukta) per
    /// 6.1.15 and grah-Adi roots (grah -> gfhIta) per 6.1.16.
    ///
    /// (taddhita) causes vrddhi per 7.2.118. Indicates antodAtta per 6.1.165.
    ///
    /// (agama) indicates that the Agama should be added after the term, per 1.1.46.
    kit,
    /// (taddhita) replaced with "In" per 7.1.2.
    Kit,
    /// (pratyaya) causes a term's final cavarga sound to shift to kavarga per 7.3.52 (yuj ->
    /// yoga).
    Git,
    /// (pratyaya) prevents guna and vrddhi. Causes samprasarana for grah-Adi roots (grah ->
    /// gfhIta) per 6.1.15.
    ///
    /// (dhatu) marks the dhAtu as taking only Atmanepada endings per 1.3.12.
    Nit,
    /// (pratyaya) indicates that the last syllable of the stem is udAtta per 6.1.153.
    cit,
    /// (taddhita) replaced with "Iy" per 7.1.2.
    Cit,
    /// (pratyaya) used to give distinct names to certain pratyayas, such as `jas`, `jus`, ...
    jit,
    /// (pratyaya) first letter of the bahuvacana-prathama-parasmaipada tinanta suffix. It is
    /// replaced with "ant" or similar options per 7.1.3 - 7.1.5 and with "jus" by 3.4.108 -
    /// 3.4.112.
    Jit,
    /// (dhatu) marks the dhAtu as taking either parasamaipada or Atmanepada endings per 1.3.72.
    ///
    /// (pratyaya) causes vrddhi per 7.2.115.
    Yit,
    /// (pratyaya) in a lakAra-pratyaya, indicates various transformations such as 3.4.79 and
    /// 3.4.80.
    wit,
    /// (adesha) indicates replacement of the "Ti" section of the previous term per 6.4.143.
    qit,
    /// (taddhita) replaced with "ey" per 7.1.2.
    Qit,
    /// (pratyaya) causes vrddhi per 7.2.115.
    Rit,
    /// (pratyaya)
    tit,
    /// (pratyaya)
    nit,
    /// (pratyaya) indicates anudatta accent per 3.1.4. For sarvadhatuka pratyayas, allows guna and
    /// vrddhi; all other sarvadhatuka pratyayas are marked as `Nit` per 1.2.4 and are thus blocked
    /// from causing guna and vrddhi changes per 1.1.5.
    pit,
    /// (taddhita) replaced with "Ayan" per 7.1.2.
    Pit,
    /// (adesha) indicates insertion after the term's last vowel per 1.1.47.
    ///
    /// (dhatu) indicates shortening of the dhatu's penultimate vowel when followed by a
    /// `RI`-pratyaya per 6.4.92.
    mit,
    /// (pratyaya)
    rit,
    lit,
    /// (adesha) indicates a total replacement per 1.1.55.
    ///
    /// (pratyaya) marks the pratyaya as sArvadhAtuka per 3.4.113.
    Sit,
    /// (pratyaya) uses NIz-pratyaya in strI-linga per 4.1.41.
    zit,
    /// (pratyaya) indicates that the previous term should be called `pada` per 1.4.16.
    sit,
    /// (dhatu) indicates the optional use of aN-pratyaya in luN-lakAra per 3.1.57.
    irit,
    /// (dhatu) indicates that kta-pratyaya denotes the present tense as opposed to the past tense.
    YIt,
    /// (dhatu) allows the krt-pratyaya "Tuc" per 3.1.90.
    wvit,
    /// (dhatu) allows the krt-pratyaya "ktri" per 3.1.89.
    qvit,

    /// (pratyaya) indicates general lopa.
    Luk,
    /// (pratyaya) indicates lopa that causes dvitva (hu -> juhoti)
    Slu,
    Lup,
    /// Indicates that luk is blocked.
    Aluk,

    /// (dhatu) various functions:
    /// - blocks it-agama per 7.2.10.
    /// - causes deletion of a final nasal sound per 6.4.73.
    /// - optionally allows insertion of "a" under certain conditions per 6.1.59.
    Anudatta,
    Svarita,
    /// (dhatu) marks the dhatu as taking only Atmanepada endings per 1.3.12.
    anudattet,
    /// (dhatu) marks the dhatu as taking either parasamaipada or Atmanepada endings per 1.3.72.
    svaritet,

    // Pada
    Parasmaipada,
    Atmanepada,

    // Purusha
    Prathama,
    Madhyama,
    Uttama,

    // Vacana
    Ekavacana,
    Dvivacana,
    Bahuvacana,

    // Vibhakti (subanta)
    V1,
    V2,
    V3,
    V4,
    V5,
    V6,
    V7,

    // Vibhakti conditions
    Sambodhana,
    Amantrita,
    Sambuddhi,

    // Linga (subanta)
    Pum,
    Stri,
    Napumsaka,

    // The linga of the pada that ends at this term. A samasa sets one on its last term (`triloki`
    // is feminine though `tri` and `loka` are masculine), and so does each member of a samasa
    // before its sup is elided. These differ from the linga of a stem by nature.
    PadaPum,
    PadaStri,
    PadaNapumsaka,
    /// The pratipadika is *bhāṣitapuṃska*: it has a masculine counterpart with the same meaning
    /// (6.3.34). A samasa sets it on the last term of a member that was given the flag.
    BhashitaPumska,

    // Stem types
    Nadi,
    Ghi,

    // Dvitva
    /// The doubled
    Abhyasa,
    Abhyasta,

    // Dhatuka
    Ardhadhatuka,
    Sarvadhatuka,

    // Other flags
    //
    // Certain conditions cross prakaranas in a way that is difficult to track.
    // Since these conditions are limited, we just keep track of them with
    // these flags.
    Adesha,

    // Flags on the `Term`:
    FlagGunaApavada,
    FlagGuna,
    FlagVrddhi,

    FlagTrjvat,
    FlagAadeshaDone, // Aadesha already applied
    FlagAgamaMerged, // Agama term has been merged

    FlagPratipadikaTiLopa,
    FlagPratipadikaDeferredTiLopa,
    FlagPratipadikaNoTiLopa,
    /// 6.4.143 (`Ti`) was already applied to the term, before 6.4.148 (`yasyeti ca`).
    FlagTiLopaDone,
    /// The term was shortened by 1.2.47 (*hrasvo napuMsake prAtipadikasya*), after its krt-pratyaya
    /// was already acted on. 6.1.71 (*hrasvasya piti kRiti tuk*) does not see this hrasva.
    FlagHrasvaNapumsaka,

    /// The term's vowel was produced by a samjYA-based substitution (e.g. `guru -> gar` by
    /// 6.4.157), so it is not eligible for upadha-vrddhi (samjYApUrvako vidhir anityaH).
    FlagSamjnaPurvaka,

    /// The `kuk` or `wuk` augment of 8.3.28 was replaced by its aspirate (`K`, `W`) by the
    /// varttika 8.3.28.1 (chayo dvitIyAH Sari pOzkarasAdeH). 8.4.55 (khari ca) must not change it
    /// back.
    FlagpOzkarasAde,

    /// The `a` of `divas` (6.3.30) is only for pronunciation, so 8.2.66 must not apply.
    FlagNoRutva,

    /// The first member of a devata-dvandva (6.3.26 - 6.3.31). 6.3.28 reads this flag after the
    /// taddhita causes vrddhi.
    FlagDevataPurva,
    /// The second member of a devata-dvandva. 7.3.21 reads this flag.
    FlagDevataUttara,

    /// The last member of a samasa that the caller marked as an *anuśatikādi* word. 7.3.20 gives
    /// vrddhi to its first vowel before a taddhita with a `Yit`, `Rit` or `kit` marker.
    FlagAnushatikadiUttara,

    /// A sarvAdi member of a dvandva. 1.1.31 takes away its sarvanama-samjna, but 1.1.32 can give
    /// it back for the substitute of `jas`.
    FlagDvandvaSarvadi,

    /// A sarvAdi member of a 2.1.31 samasa, which is not a sarvanAma by 1.1.30.
    FlagTrtiyaSamasaSarvadi,

    // Flags on the `Prakriya`.
    FlagNaAdeshadi,
    FlagSaAdeshadi,
    FlagNum,
    FlagNoArdhadhatuka,
    FlagAtLopa,
    /// Indicates that an `ak` vowel was deleted from the term (e.g. by ti-lopa before Ric in a
    /// nama-dhatu), so the term is "aglopin" and sanvat does not apply by 7.4.93 (anagloparam).
    ///
    /// This is distinct from `FlagAtLopa`, which records the deletion of a dhatu's final `a` by
    /// 6.4.48.
    FlagAkLopa,
    FlagAntyaAcSandhi,
    /// Marks a term of a pada of a vakya that was derived on its own, with its own tripadi. Its
    /// interior is finished, so only the sounds at the edges of the pada take part in the sandhi
    /// of the vakya (see `Prakriya::is_inside_derived_pada`).
    FlagInDerivedPada,
    /// Marks a term whose final sound is the `ay`, `av`, `Ay` or `Av` of 6.1.78 (ecoyavAyAvaH).
    /// 8.3.19 can delete the `y` or `v` of such a term at the end of a pada.
    FlagEcYavayav,
    /// Optionally blocks Ric-pratyaya.
    FlagNoNic,
    /// Indicates deletion of a term's final "n" in the asiddhavat section.
    FlagNaLopa,
    /// Indicates that 6.1.66 has left a term ending in an `a` that it did not end in before.
    FlagValiLopa,
    /// Indicates that a dhatu ends in `z` in upadesha.
    FlagShanta,
    /// Indicates the application of samprasarana.
    FlagSamprasarana,
    /// Blocks rule that causes samprasarana (3.2.178.1 vartika)
    FlagNoSamprasarana,
    /// Force Samprasarana (see 3.2.178.4)
    FlagForceSamprasarana,
    /// Force a dvittva (see 3.2.178.2)
    FlagForceDvittva,
    // Indicates that ittva was applied.
    FlagIttva,
    /// Blocks a rule that causes dirgha.
    FlagNoDirgha,
    /// Blocks a rule that causes hrasva.
    FlagNoHrasva,
    /// Blocks 7.3.44 (ittva before Ap), per a vArttika on 7.3.45.
    FlagNoIttva,
    /// Indicates use of UW-adesha.
    FlagUth,

    Sankhya,
    Sat,
    // zRAntA zat
    zaw,
    /// Indicates the insertion of `na` through the Snam-vikarana.
    Snam,

    // Indicates atidesha of `ciR`-pratyaya's behavior, per 6.4.62.
    Cinvat,

    /// A sound whose first vowel is vrddhi.
    Vrddha,

    StriNyap,
    Pada,
    Bha,
    Dvitva,
    Gha,

    Pragrhya,
    Complete,

    /// Indicates use of ru-Adesha.
    Ru,

    /// Set on a taddhita pratyaya if the caller asked for an apatya meaning. A meaning that a rule
    /// sets on its own does not count. Used by 6.4.164 *inaṇyanapatye*.
    FlagApatyaRequested,

    /// Set on a stem that takes the `in` of `inaN` (4.1.126, 4.1.127). 6.4.144 must not delete
    /// this `in`, or `inaN` would have no effect.
    FlagInan,

    /// Set on a term that holds both members of a compound that took 7.3.19. 8.4.2 does not
    /// cross the two members (dOrBAgineya).
    FlagDvipadaVrddhi,
}

impl Tag {
    /// The SLP1 name of this tag if it is a traditional samjna or an it-marker, and `None` if it
    /// only helps the engine. A display shows only the named tags.
    ///
    /// The match lists every tag, so that a new tag must be placed here.
    pub(crate) fn samjna_label(self) -> Option<&'static str> {
        use Tag::*;
        Some(match self {
            Upasarga => "upasarga",
            Gati => "gati",
            Anga => "aNga",
            Dhatu => "DAtu",
            Ghu => "Gu",
            Avyaya => "avyaya",
            Pratyaya => "pratyaya",
            Samasa => "samAsa",
            Upasarjana => "upasarjana",
            Pratipadika => "prAtipadika",
            Vibhakti => "viBakti",
            Sarvanama => "sarvanAma",
            Sarvanamasthana => "sarvanAmasTAna",
            Nipata => "nipAta",
            Nistha => "nizWA",
            Krtya => "kftya",
            Tin => "tiN",
            Sup => "sup",
            Krt => "kft",
            Nyap => "NyAp",
            Taddhita => "tadDita",
            adit => "adit",
            Adit => "Adit",
            idit => "idit",
            Idit => "Idit",
            udit => "udit",
            Udit => "Udit",
            fdit => "fdit",
            xdit => "xdit",
            edit => "edit",
            odit => "odit",
            kit => "kit",
            Kit => "Kit",
            Git => "Git",
            Nit => "Nit",
            cit => "cit",
            Cit => "Cit",
            jit => "jit",
            Jit => "Jit",
            Yit => "Yit",
            wit => "wit",
            qit => "qit",
            Qit => "Qit",
            Rit => "Rit",
            tit => "tit",
            nit => "nit",
            pit => "pit",
            Pit => "Pit",
            mit => "mit",
            rit => "rit",
            lit => "lit",
            Sit => "Sit",
            zit => "zit",
            sit => "sit",
            irit => "irit",
            YIt => "YIt",
            wvit => "wvit",
            qvit => "qvit",
            Luk => "luk",
            Slu => "Slu",
            Lup => "lup",
            Anudatta => "anudAtta",
            Svarita => "svarita",
            anudattet => "anudAttet",
            svaritet => "svaritet",
            Parasmaipada => "parasmEpada",
            Atmanepada => "Atmanepada",
            Prathama => "praTama",
            Madhyama => "maDyama",
            Uttama => "uttama",
            Ekavacana => "ekavacana",
            Dvivacana => "dvivacana",
            Bahuvacana => "bahuvacana",
            V1 => "praTamA",
            V2 => "dvitIyA",
            V3 => "tftIyA",
            V4 => "caturTI",
            V5 => "paYcamI",
            V6 => "zazWI",
            V7 => "saptamI",
            Sambodhana => "samboDana",
            Amantrita => "Amantrita",
            Sambuddhi => "sambudDi",
            Nadi => "nadI",
            Ghi => "Gi",
            Abhyasa => "aByAsa",
            Abhyasta => "aByasta",
            Ardhadhatuka => "ArDaDAtuka",
            Sarvadhatuka => "sArvaDAtuka",
            Sankhya => "saNKyA",
            Sat => "sat",
            zaw => "zaw",
            Vrddha => "vfdDa",
            Pada => "pada",
            Bha => "Ba",
            Gha => "Ga",
            Pragrhya => "pragfhya",
            MulaDhatu
            | ArthaVidhunana
            | ArthaSnehavipatana
            | ArthaHetubhaya
            | ArthaGati
            | Siddha
            | SanadiSettled
            | Aluk
            | Pum
            | Stri
            | Napumsaka
            | PadaPum
            | PadaStri
            | PadaNapumsaka
            | BhashitaPumska
            | Adesha
            | FlagGunaApavada
            | FlagGuna
            | FlagVrddhi
            | FlagTrjvat
            | FlagAadeshaDone
            | FlagAgamaMerged
            | FlagPratipadikaTiLopa
            | FlagPratipadikaDeferredTiLopa
            | FlagPratipadikaNoTiLopa
            | FlagTiLopaDone
            | FlagHrasvaNapumsaka
            | FlagSamjnaPurvaka
            | FlagpOzkarasAde
            | FlagNoRutva
            | FlagDevataPurva
            | FlagDevataUttara
            | FlagAnushatikadiUttara
            | FlagDvandvaSarvadi
            | FlagTrtiyaSamasaSarvadi
            | FlagNaAdeshadi
            | FlagSaAdeshadi
            | FlagNum
            | FlagNoArdhadhatuka
            | FlagAtLopa
            | FlagAkLopa
            | FlagAntyaAcSandhi
            | FlagInDerivedPada
            | FlagEcYavayav
            | FlagNoNic
            | FlagNaLopa
            | FlagValiLopa
            | FlagShanta
            | FlagSamprasarana
            | FlagNoSamprasarana
            | FlagForceSamprasarana
            | FlagForceDvittva
            | FlagIttva
            | FlagNoDirgha
            | FlagNoHrasva
            | FlagNoIttva
            | FlagUth
            | Snam
            | Cinvat
            | StriNyap
            | Dvitva
            | Complete
            | Ru
            | FlagApatyaRequested
            | FlagInan
            | FlagDvipadaVrddhi => return None,
        })
    }

    /// Converts a sound representing an it to its corresponding `Tag`.
    pub fn parse_it(it: char) -> Result<Tag> {
        let res = match it {
            'a' => Tag::adit,
            'A' => Tag::Adit,
            'i' => Tag::idit,
            'I' => Tag::Idit,
            'u' => Tag::udit,
            'U' => Tag::Udit,
            'f' => Tag::fdit,
            'x' => Tag::xdit,
            'e' => Tag::edit,
            'o' => Tag::odit,
            'k' => Tag::kit,
            'K' => Tag::Kit,
            'G' => Tag::Git,
            'N' => Tag::Nit,
            'c' => Tag::cit,
            'C' => Tag::Cit,
            'j' => Tag::jit,
            'J' => Tag::Jit,
            'Y' => Tag::Yit,
            'w' => Tag::wit,
            'q' => Tag::qit,
            'Q' => Tag::Qit,
            'R' => Tag::Rit,
            't' => Tag::tit,
            'n' => Tag::nit,
            'p' => Tag::pit,
            'P' => Tag::Pit,
            'm' => Tag::mit,
            'r' => Tag::rit,
            'l' => Tag::lit,
            'S' => Tag::Sit,
            'z' => Tag::zit,
            's' => Tag::sit,
            _ => return Err(Error::UnknownIt(it)),
        };
        Ok(res)
    }
}

#[allow(non_camel_case_types)]
#[derive(Debug, EnumSetType)]
pub enum PrakriyaTag {
    Atmanepada,
    Parasmaipada,
    AmAtmanepada,
    /// The stem being derived is a gati of the dhatu `kf`, `BU` or `as` (*kfBvasti-yoga*), as
    /// `qAc` needs.
    FlagKrBvastiYoga,
    /// The dhatu of such a gati is `kf`, as 5.4.58 - 5.4.67 need.
    FlagKrYogaOnly,

    Pum,
    Stri,
    Napumsaka,

    Sambodhana,
    Ekavacana,
    Dvivacana,
    Bahuvacana,

    Karmadharaya,
    Avyayibhava,
    Tatpurusha,
    Bahuvrihi,
    Dvandva,
    Samahara,
    Dvigu,
    /// A samasa that is only a sandhi of its padas (2.1.4), with no other samasa type (nEka).
    Kevala,

    Kartari,
    Bhave,
    Karmani,
    Ashih,

    Prathama,
    Madhyama,
    Uttama,

    FlagHasAnitKsa,
    FlagHasSetSic,

    /// Build *leṬ* on the *luṄ* (aorist) stem. Set only when `lakara` is `Let`
    /// and the caller chose `LetStem::Lun`. Absence of both this flag and
    /// `FlagLetStemLit` means the present-stem (*laṬ*) path — the historical
    /// default.
    FlagLetStemLun,
    /// Build *leṬ* on the *liṬ* (perfect / reduplicated) stem.
    FlagLetStemLit,

    // Placeholder for From<Tag> default case.
    Nothing,
}

impl From<Tag> for PrakriyaTag {
    fn from(val: Tag) -> Self {
        use PrakriyaTag::*;
        use Tag as T;
        match val {
            T::Atmanepada => Atmanepada,
            T::Parasmaipada => Parasmaipada,

            T::Pum => Pum,
            T::Stri => Stri,
            T::Napumsaka => Napumsaka,

            T::Sambodhana => Sambodhana,
            T::Ekavacana => Ekavacana,
            T::Dvivacana => Dvivacana,
            T::Bahuvacana => Bahuvacana,

            T::Prathama => Prathama,
            T::Madhyama => Madhyama,
            T::Uttama => Uttama,

            _ => Nothing,
        }
    }
}

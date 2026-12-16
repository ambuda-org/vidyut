use crate::args::macros::sanskrit_enum;
use crate::args::{Anubandha, Pratipadika};
use crate::core::errors::*;
use crate::it_samjna;
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The complete list of *taddhita pratyaya*s.
///
/// Rust's naming convention is to start enum values with capital letters. However, we allow mixed
/// case explicitly here so that we can name pratyayas more concisely with SLP1. Doing so helps us
/// distinguish between pratyayas like `naN` and `nan`.
#[allow(dead_code, non_camel_case_types)]
#[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[wasm_bindgen]
pub enum Taddhita {
    /// a
    a,
    /// -aka
    akac,
    /// -a
    ac,
    /// -aWa
    aWac,
    /// -a
    aR,
    /// -a
    aY,
    /// -a
    at,
    /// -atas
    atasuc,
    /// -an
    anic,
    /// -a
    ap,
    /// -as
    asic,
    /// -astAt
    astAti,
    /// -Akin
    Akinic,
    /// -Ara
    Arak,
    /// -i
    iY,
    /// -ita
    itac,
    /// -ina
    inac,
    /// -in
    ini,
    /// -iman
    imanic,
    /// -ila
    ila,
    /// -ila
    ilac,
    /// -izWa
    izWan,
    /// -Ika
    Ikak,
    /// -Ika
    Ikan,
    /// -Iyas
    Iyasun,
    /// -eRya
    eRya,
    /// -Era
    Erak,
    /// -ka
    ka,
    /// -ka
    kak,
    /// -kawa
    kawac,
    /// -ka
    kan,
    /// -ka
    kap,
    /// -kalpa
    kalpap,
    /// -kftvas
    kftvasuc,
    /// -kuwAra
    kuwArac,
    /// -kura
    kuRap,
    /// -Ina
    Ka,
    /// -Ina
    KaY,
    /// -iya
    Ga,
    /// -iya
    Gac,
    /// -iya
    Gan,
    /// -iya
    Gas,
    /// -caRa
    caRap,
    /// -cara
    caraw,
    /// -cuYcu
    cuYcup,
    /// -Ayana
    cPaY,
    /// --
    cvi,
    /// -A
    qAc,
    /// -Iya
    Ca,
    /// -Iya
    CaR,
    /// -Iya
    Cas,
    /// -jAtIya
    jAtIyar,
    /// -jAha
    jAhac,
    /// -a
    Ya,
    /// -ika
    YiWa,
    /// -ya
    Yya,
    /// -ya
    YyaN,
    /// -ya
    Yyaw,
    /// -a
    wac,
    /// -a
    waq,
    /// -iWa
    wiWan,
    /// -wIwa
    wIwac,
    /// -eRya
    weRyaR,
    /// -ya
    wyaR,
    /// -ana
    wyu,
    /// -ana
    wyul,
    /// -la
    wlaY,
    /// -ika
    Wak,
    /// -ika
    Wac,
    /// -ika
    WaY,
    /// -ika
    Wan,
    /// -ika
    Wap,
    /// -a
    qa,
    /// -a
    qaw,
    /// -ati
    qati,
    /// -atara
    qatarac,
    /// -atama
    qatamac,
    /// -pa
    qupac,
    /// -mat
    qmatup,
    /// -ya
    qyaR,
    /// -vala
    qvalac,
    /// -aka
    qvun,
    /// -eya
    Qak,
    /// -eyaka
    QakaY,
    /// -eya
    Qa,
    /// -eya
    QaY,
    /// -eyin
    Qinuk,
    /// -era
    Qrak,
    /// -a
    Ra,
    /// -in
    Rini,
    /// -ya
    Rya,
    /// -tama
    tamap,
    /// -tama
    tamaw,
    /// -taya
    tayap,
    /// -tara
    tarap,
    /// -ta (becomes -tA)
    tal,
    /// -tas
    tasi,
    /// -tas
    tasil,
    /// -ti
    ti,
    /// -tika
    tikan,
    /// -tIya
    tIya,
    /// -tya
    tyak,
    /// -tyaka
    tyakan,
    /// -tya
    tyap,
    /// -tana
    tyu,
    /// -tana
    tyul,
    /// -tra
    tral,
    /// -trA
    trA,
    /// -tva
    tva,
    /// -Tam
    Tamu,
    /// -Tya
    Tyan,
    /// -TA
    TAl,
    /// -daGna
    daGnac,
    /// -dA
    dA,
    /// -dAnIm
    dAnIm,
    /// -deSya
    deSya,
    /// -deSIya
    deSIyar,
    /// -dvayasa
    dvayasac,
    /// -dhA
    DA,
    /// -na
    na,
    /// -na
    naY,
    /// -nAwa
    nAwac,
    /// -Ayana
    Pak,
    /// -Ayana
    PaY,
    /// -Ayani
    PiY,
    /// -bahu
    bahuc,
    /// -biqa
    biqac,
    /// -birIsa
    birIsac,
    /// -Bakta
    Baktal,
    /// -Brawa
    Brawac,
    /// -ma
    ma,
    /// -va
    va,
    /// -mat
    matup,
    /// -ma
    map,
    /// -maya
    mayaw,
    /// -mAtra
    mAtrac,
    /// -pASa
    pASap,
    /// -piwa
    piwac,
    /// -ya
    ya,
    /// -ya
    yak,
    /// -ya
    yaY,
    /// -ya
    yat,
    /// -ya
    yan,
    /// -yu
    yus,
    /// -ura
    urac,
    /// -ra
    ra,
    /// -rUpa
    rUpap,
    /// -rhi
    rhil,
    /// -rUpya
    rUpya,
    /// -la
    lac,
    /// -vat
    vati,
    /// -vat
    vatup,
    /// -vaya
    vaya,
    /// -vala
    valac,
    /// -vin
    vini,
    /// -viDu
    viDal,
    /// -aka
    vuk,
    /// -aka
    vuY,
    /// -aka
    vun,
    /// -vya
    vyat,
    /// -vya
    vyan,
    /// -Sa
    Sa,
    /// -SaNkawa
    SaNkawac,
    /// -SAla
    SAlac,
    /// -Sas
    Sas,
    /// -za
    za,
    /// -a
    zac,
    /// -ka
    zkan,
    /// -tara
    zwarac,
    /// -ika
    zWac,
    /// -ika
    zWan,
    /// -ika
    zWal,
    /// Ayana
    zPak,
    /// -ya
    zyaN,
    /// -ya
    zyaY,
    /// -sa
    sa,
    /// -sna
    sna,
    /// -sAt
    sAti,
    /// -s
    suc,
    /// -sna
    snaY,
    /// -ha
    ha,
}

sanskrit_enum!(Taddhita, {
    a => "a",
    akac => "akac",
    ac => "ac",
    aWac => "aWac",
    aY => "aY",
    aR => "aR",
    at => "at",
    atasuc => "atasu~c",
    anic => "ani~c",
    ap => "ap",
    asic => "asi~c",
    astAti => "astAti~",
    Akinic => "Akini~c",
    Arak => "Arak",
    iY => "iY",
    itac => "itac",
    inac => "inac",
    ini => "ini~",
    imanic => "imani~c",
    ila => "ila",
    ilac => "ilac",
    izWan => "izWan",
    Ikak => "Ikak",
    Ikan => "Ikan",
    Iyasun => "Iyasu~n",
    eRya => "eRya",
    Erak => "Erak",
    ka => "ka",
    kak => "kak",
    kawac => "kawac",
    kap => "kap",
    kan => "kan",
    kalpap => "kalpap",
    kftvasuc => "kftvasu~c",
    kuwArac => "kuwArac",
    kuRap => "kuRap",
    Ka => "Ka",
    KaY => "KaY",
    Ga => "Ga",
    Gac => "Gac",
    Gan => "Gan",
    Gas => "Gas",
    caRap => "caRap",
    caraw => "caraw",
    cuYcup => "cuYcup",
    cPaY => "cPaY",
    cvi => "cvi~",
    qAc => "qAc",
    Ca => "Ca",
    CaR => "CaR",
    Cas => "Cas",
    jAtIyar => "jAtIyar",
    jAhac => "jAhac",
    Ya => "Ya",
    YiWa => "Yi~Wa",
    Yya => "Yya",
    YyaN => "YyaN",
    Yyaw => "Yyaw",
    wac => "wac",
    waq => "waq",
    wiWan => "wi~Wan",
    wIwac => "wIwac",
    weRyaR => "weRyaR",
    wyaR => "wyaR",
    wyu => "wyu~",
    wyul => "wyu~l",
    wlaY => "wlaY",
    Wak => "Wak",
    Wac => "Wac",
    WaY => "WaY",
    Wan => "Wan",
    Wap => "Wap",
    qa => "qa",
    qaw => "qaw",
    qati => "qati",
    qatarac => "qatarac",
    qatamac => "qatamac",
    qupac => "qupac",
    qmatup => "qmatu~p",
    qyaR => "qyaR",
    qvalac => "qvalac",
    qvun => "qvu~n",
    Qak => "Qak",
    QakaY => "QakaY",
    Qa => "Qa",
    QaY => "QaY",
    Qinuk => "Qinu~k",
    Qrak => "Qrak",
    Ra => "Ra",
    Rini => "Rini~",
    Rya => "Rya",
    tamap => "tamap",
    tamaw => "tamaw",
    tayap => "tayap",
    tarap => "tarap",
    tal => "tal",
    tasi => "tasi~",
    tasil => "tasi~l",
    ti => "ti",
    tikan => "tikan",
    tIya => "tIya",
    tyak => "tyak",
    tyakan => "tyakan",
    tyap => "tyap",
    tyu => "tyu~",
    tyul => "tyu~l",
    tral => "tral",
    trA => "trA",
    tva => "tva",
    Tamu => "Tamu~",
    Tyan => "Tyan",
    TAl => "TAl",
    daGnac => "daGnac",
    dvayasac => "dvayasac",
    dA => "dA",
    dAnIm => "dAnIm",
    deSya => "deSya",
    deSIyar => "deSIyar",
    DA => "DA",
    na => "na",
    nAwac => "nAwac",
    naY => "naY",
    ma => "ma",
    va => "va",
    matup => "matu~p",
    map => "map",
    mayaw => "mayaw",
    pASap => "pASap",
    piwac => "piwac",
    Pak => "Pak",
    PaY => "PaY",
    PiY => "PiY",
    bahuc => "bahuc",
    biqac => "biqac",
    birIsac => "birIsac",
    Baktal => "Baktal",
    Brawac => "Brawac",
    mAtrac => "mAtrac",
    ya => "ya",
    yak => "yak",
    yaY => "yaY",
    yat => "yat",
    yan => "yan",
    yus => "yus",
    ra => "ra",
    rhil => "rhil",
    urac => "urac",
    rUpya => "rUpya",
    lac => "lac",
    rUpap => "rUpap",
    vati => "vati~",
    vatup => "vatu~p",
    vaya => "vaya",
    valac => "valac",
    viDal => "viDal",
    vini => "vini~",
    vuk => "vu~k",
    vuY => "vu~Y",
    vun => "vu~n",
    vyat => "vyat",
    vyan => "vyan",
    Sa => "Sa",
    SaNkawac => "SaNkawac",
    SAlac => "SAlac",
    Sas => "Sas",
    za => "za",
    zac => "zac",
    zkan => "zkan",
    zwarac => "zwarac",
    zWac => "zWac",
    zWan => "zWan",
    zWal => "zWal",
    zPak => "zPak",
    zyaN => "zyaN",
    zyaY => "zyaY",
    sa => "sa",
    sna => "sna",
    sAti => "sAti~",
    suc => "su~c",
    snaY => "snaY",
    ha => "ha",
});

impl Taddhita {
    /// Returns the *aupadeśika* form of this *pratyaya*.
    pub fn aupadeshika(self) -> &'static str {
        self.as_str()
    }

    /// Returns the *dr̥śya* form of this *pratyaya*.
    pub fn drshya(self) -> &'static str {
        use Taddhita::*;

        match self {
            // "āyanēyīnīyiyaḥ phaḍhakhacchaghāṁ pratyayādīnām"
            Pak | PaY | cPaY => "Ayana",
            PiY => "Ayani",
            Qak | Qa | QaY => "eya",
            QakaY => "eyaka",
            Qinuk => "eyin",
            Qrak => "eyra",
            Ka | KaY => "Ina",
            Ca | CaR | Cas => "Iya",
            Ga | Gac | Gan | Gas => "ina",
            // ṭhasyēkaḥ
            Wak | Wac | WaY | Wan | Wap | YiWa => "ika",
            zwarac => "tara",
            _ => {
                let term = self.into();
                let (start, end) = it_samjna::drshya_for_term(&term);
                let slice = &self.as_str()[start..end];

                if slice == "yu~" {
                    "ana"
                } else if slice == "vu~" {
                    "aka"
                } else {
                    slice
                }
            }
        }
    }

    /// Returns the anubandhas used by this pratyaya.
    pub fn anubandhas(self) -> Vec<Anubandha> {
        it_samjna::anubandhas_for_term((self).into())
    }

    /// Returns whether this pratyaya is classified as a *vibhakti*.
    ///
    /// For details, see Ashtadhyayi 5.3.1: <https://ashtadhyayi.com/sutraani/5/3/1>.
    pub fn is_vibhakti(&self) -> bool {
        use Taddhita::*;
        matches!(
            self,
            tasil | tral | ha | at | dA | rhil | dAnIm | TAl | Tamu
        )
    }

    /// Returns whether a word that ends in this *taddhita pratyaya* is an *avyaya*.
    ///
    /// By 1.1.38 (*taddhitaś cāsarvavibhaktiḥ*), a taddhita-anta that does not take all of the
    /// vibhaktis is an avyaya (*tataḥ*, *tatra*, *śuklī*).
    ///
    /// This list is not complete. See the TODO in `samjna::try_avyaya_rules`.
    pub fn is_avyaya(self) -> bool {
        use Taddhita::*;
        matches!(
            self,
            tasi | tral | dA | vati | tasil | kftvasuc | suc | DA | Sas | cvi | qAc | sAti | trA
        )
    }
}

/// Models the meaning of a *taddhita pratyaya*.
///
/// Generally, *taddhita*s are available only in specific senses. A given *taddhita* might be
/// allowed in one sense but blocked in another. To model and test this behavior, we use the enum
/// below.
#[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TaddhitaArtha {
    /// Descendant. (4.1.92)
    TasyaApatyam,
    /// Descendant, where the base is the name of a river or of a woman. (4.1.113)
    ///
    /// *tannāmika* describes how the base is used, not what the derived word means. The engine
    /// cannot tell whether a base is such a name, so the caller states it with this value, and
    /// 4.1.113 applies only if the caller asks for it.
    TasyaApatyamTannamika,
    /// Patronymic lineage. (4.1.98)
    Gotra,
    /// A class. (4.1.161)
    Jatau,
    /// Country. (4.1.168)
    Janapada,
    /// One dyed by this. (4.2.1)
    TenaRaktam,
    /// Food that is prepared with this vessel or medium. (4.2.16)
    SamskrtamBhaksha,
    /// Having this as a god. (4.2.24)
    SaAsyaDevata,
    /// A collection of this. (4.2.37)
    TasyaSamuha,
    /// A domain of this. (4.2.52)
    TasyaVishayoDeshe,
    /// What one studies or knows. (4.2.59)
    TadAdhiteTadVeda,
    /// Country, by entities present (4.2.67), creator (4.2.68), dwelling place (4.2.69), or nearby
    /// features (4.2.70).
    Caturarthika,
    /// Miscellaneous. (4.2.92)
    Sheshe,
    /// Where this was born. (4.3.25)
    TatraJata,
    /// Where this was made, obtained, bought, or is skillful (4.3.38)
    TatraKrtaLabdhaKritaKushala,
    /// Where this generally occurs. (4.3.39)
    TatraPrayabhava,
    /// Where this was adapted. (4.3.41)
    TatraSambhute,
    /// Where this stays or exists. (4.3.53)
    TatraBhava,
    /// Where one came from. (4.3.74)
    TataAgata,
    /// Dwelling. (4.3.89)
    AsyaNivasa,
    /// Devotion. (4.3.95)
    Bhakti,
    /// What is proclaimed by this person. (4.3.101)
    TenaProktam,
    /// By whom this is made. (4.3.116)
    TenaKrte,
    /// One who has this. (4.3.120)
    TasyaIdam,
    /// Modification of this. (4.3.134)
    TasyaVikara,
    /// A part of this animal, plant or tree. (4.3.135)
    TasyaAvayava,
    /// One who gambles, conquers, or is conquered with this. (4.4.2)
    TenaDivyatiJayatiJitam,
    /// Cultured or processed. (4.4.3)
    TenaSamskrtam,
    /// One who crosses with this. (4.4.5)
    TenaTarati,
    /// One who walks or eats with this. (4.4.8)
    TenaCarati,
    /// One who lives with this. (4.4.12)
    TenaJivati,
    /// One who conveys with this. (4.4.15)
    TenaHarati,
    /// Completed with. (4.4.19)
    TenaNirvrtte,
    /// Mixed with. (4.4.22)
    TenaSamsrshte,
    /// Sprinkled with. (4.4.26)
    TenaUpasikte,
    /// Existence. (4.4.27)
    Vartate,
    /// One who gives in a contemptible way. (4.4.30)
    PrayacchatiGarhyam,
    /// What is gleaned. (4.4.32)
    Unchati,
    /// What is protected. (4.4.33)
    TadRakshati,
    /// Who does this. (4.4.34)
    Karoti,
    /// What one kills. (4.4.35)
    Hanti,
    /// What one takes. (4.4.39)
    Grhnati,
    /// What one practices. (4.4.41)
    Carati,
    /// Who goes. (4.4.42)
    Eti,
    /// Assembly. (4.4.43)
    Samavaiti,
    /// What one sees. (4.4.46)
    Pashyati,
    /// One who has this custom. (4.4.47)
    TasyaDharmyam,
    /// One who sells this item. (4.4.51)
    TadAsyaPanyam,
    /// One who has this weapon. (4.4.57)
    Praharanam,
    /// What is taxed. (4.4.50)
    Avakraya,
    /// One who has this art. (4.4.55)
    Shilpam,
    /// One who has this belief. (4.4.60)
    Mati,
    /// One who has this habit. (4.4.61)
    Shilam,
    /// One who has this act in their studies. (4.4.63)
    KarmaAdhyayaneVrttam,
    /// One for whom this is a good diet. (4.4.65)
    HitamBhaksha,
    /// To whom this is given rightfully. (4.4.66)
    TadAsmaiDiyateNiyuktam,
    /// Where one is appointed. (4.4.69)
    Niyuktam,
    /// Where one does work. (4.4.72)
    Vyavaharati,
    /// Who dwells here. (4.4.73)
    Vasati,
    /// What one bears. (4.4.76)
    TadVahati,
    /// What one pierces. (4.4.83)
    TadVidhyati,
    /// What one has obtained. (4.4.85)
    Labdha,
    /// Where one has gone. (4.4.86)
    Gata,
    /// In which this is seen. (4.4.87)
    AsminDrshyam,
    /// Whose root is removed. (4.4.88)
    AsyaAbarhi,
    /// Joined with this. (4.4.90)
    Samyukta,
    /// Not deviating from this. (4.4.92)
    Anapeta,
    /// Made of this. (4.4.93)
    Nirmita,
    /// Dear to this. (4.4.95)
    Priya,
    /// Skilled in this. (4.4.98)
    TatraSadhu,
    /// Living there. (4.4.107)
    TatraVasi,
    /// One for whom this is good. (5.1.5)
    TasmaiHitam,
    /// What could be created from this raw material. (5.1.12)
    TadarthamVikrtehPrakrtau,
    /// What one could be connected to or be in. (5.1.16)
    TadAsyaTadAsminSyat,
    /// What is bought with this. (5.1.37)
    TenaKritam,
    /// For the sake of this, when the meaning is a relation or appearance. (5.1.38)
    TasyaNimittamSamyogotpattau,
    /// The lord of this. (5.1.42)
    TasyaIshvara,
    /// Known there. (5.1.43)
    TatraVidita,
    /// Sown with this. (5.1.45)
    TasyaVapa,
    /// In which this is an interest, rent, profit, tax, or bribe. (5.1.47)
    TadAsminVrddhiAyaLabhaSulkaUpada,
    /// What one carries away, or conveys, or brings. (5.1.50)
    TadDharatiVahatiAvahati,
    /// What is capable of this, or holds this, or cooks this. (5.1.52)
    SambhavatiAharatiPacati,
    /// The measure of this. (5.1.57)
    TadAsyaParimanam,
    /// One deserves this. (5.1.63)
    TadArhati,
    /// One performs this. (5.1.72)
    TadVartayati,
    /// Fallen into this. (5.1.73)
    Apanna,
    /// Who goes. (5.1.74)
    Gacchati,
    /// Who deserves approach (5.1.74.1)
    AbhigamanamArhati,
    /// What is conveyed by that way. (5.1.77)
    Ahrtam,
    /// Completed by this time. (5.1.79)
    TenaNirvrttam,
    /// For which time one instructs, is paid, existed, or will exist. (5.1.80)
    TamAdhisteBhrtoBhutoBhavi,
    /// Age. (5.1.81)
    Vayasi,
    /// Like that, where the likeness is in an action. (5.1.115)
    TenaTulyam,
    /// Like in that place. (5.1.116)
    TatraIva,
    /// Like that of him or it. (5.1.116)
    TasyaIva,
    /// Befitting that. (5.1.117) See `TadArhati` for 5.1.63.
    TadArham,
    /// The existence of which. (5.1.119)
    TasyaBhava,
    /// The action of which. (5.1.124)
    TasyaKarman,
    /// The existence of which, where the base is used as a *guṇavacana* (a word that denotes a
    /// quality). Any word can be marked with this artha. (5.1.124)
    GunavacanaBhava,
    /// The action of which, where the base is used as a *guṇavacana* (a word that denotes a
    /// quality). Any word can be marked with this artha. (5.1.124)
    GunavacanaKarman,
    /// A place of growing, when that place is a field. (5.2.1)
    DhanyanamBhavaneKshetre,
    /// Wholly made of this. (5.2.5)
    Krta,
    /// Mirror. (5.2.6)
    Darshana,
    /// Pervades. (5.2.7)
    Vyapnoti,
    /// Obtains. (5.2.8)
    Prapnoti,
    /// Who witnesses this. (5.2.10)
    TadAnubhavati,
    /// Who intends to go. (5.2.11)
    Gami,
    /// Fit to go. (5.2.15)
    AlamGami,
    /// Formerly this. (5.2.18)
    BhutaPurva,
    /// What can be traveled in one day. (5.2.19)
    EkahaGama,
    /// The ripening season of this. (5.2.24)
    TasyaPakamula,
    /// The root of this. (5.2.25)
    TasyaMula,
    /// Celebrated through this. (5.2.26)
    TenaVitta,
    /// Of which this is observed. (5.2.36)
    TadAsyaSamjatam,
    /// Measure. (5.2.37)
    TadAsyaPramanam,
    /// Volume. (5.2.39)
    Parimana,
    /// Parts of which. (5.2.42)
    Avasana,
    /// This has so much more. (5.2.45)
    Adhika,
    /// Given in exchange. (5.2.47)
    Nimana,
    /// Making full. (5.2.48)
    Purana,
    /// Skilled in this. (5.2.63)
    TatraKushala,
    /// A desire for which. (5.2.65)
    TatraKama,
    /// Voracious. (5.2.67)
    TatraAdyuna,
    /// Supplied richly with. (5.2.68)
    TatraParijata,
    /// Who must take this.. (5.2.69)
    Hari,
    /// Taken recently. (5.2.70)
    AciraApahrta,
    /// Going to work in this manner. (5.2.72)
    Karin,
    /// Who strives to gain by this. (5.2.75)
    Anvicchati,
    /// Whose mind is longing after, yearning (5.2.80)
    Unmanah,
    /// A witness; one who sees, in a name. (5.2.91)
    Drashtari,
    /// What one has or is in. (5.2.94)
    TadAsyaAstiAsmin,
    /// Words meaning direction, location, or time. (5.3.27)
    DigDeshaKala,
    /// Not known. (5.3.73)
    Ajnate,
    /// Contempt. (5.3.74)
    Kutsite,
    /// (5.3.76)
    Anukampayam,
    /// Slenderness. (5.3.91)
    Tanutve,
    /// One of two. (5.3.92)
    DvayorEka,
    /// One of many. (5.3.93)
    BahunamEka,
    /// Derision. (5.3.95)
    Avakshepane,
    /// (5.3.85)
    Alpe,
    /// (5.3.86)
    Hrasve,
    /// (5.3.96)
    IvePratikrtau,
    /// Those who make a living by arms. (5.3.114)
    AyudhaJiviSangha,
    /// (5.4.4)
    AnatyantaGati,
    /// (5.4.6)
    Acchadana,
    /// In the sense of the base. No single sutra introduces this meaning.
    Svarthe,
    /// (5.4.16)
    Matsye,
    /// (5.4.17)
    KriyaAbhyavrttiGanana,
    /// Expressing manner. (5.4.3)
    PrakaraVacane,
    /// What one is made of. (5.4.21)
    TatPrakrtaVacane,
    /// For the sake of which. (5.4.24)
    Tadarthye,
    /// Praise of this. (5.3.66, 5.4.41)
    Prashamsa,
    /// Becoming what one was not. (5.4.50)
    AbhutaTadbhava,
    /// What has a quality, where the base is used as a *guṇavacana* (a word that denotes a
    /// quality): `Suklo guRo'syAsti` gives `SuklaH`. Any word can be marked with this artha.
    /// (5.2.94.1)
    GunavacanaMatup,
}

impl TaddhitaArtha {
    /// Iterates over all values of this enum in order.
    ///
    /// Keep this list in sync with the variants above.
    pub fn iter() -> impl Iterator<Item = TaddhitaArtha> {
        const ITEMS: &[TaddhitaArtha] = &[
            TaddhitaArtha::TasyaApatyam,
            TaddhitaArtha::TasyaApatyamTannamika,
            TaddhitaArtha::Gotra,
            TaddhitaArtha::Jatau,
            TaddhitaArtha::Janapada,
            TaddhitaArtha::TenaRaktam,
            TaddhitaArtha::SamskrtamBhaksha,
            TaddhitaArtha::SaAsyaDevata,
            TaddhitaArtha::TasyaSamuha,
            TaddhitaArtha::TasyaVishayoDeshe,
            TaddhitaArtha::TadAdhiteTadVeda,
            TaddhitaArtha::Caturarthika,
            TaddhitaArtha::Sheshe,
            TaddhitaArtha::TatraJata,
            TaddhitaArtha::TatraKrtaLabdhaKritaKushala,
            TaddhitaArtha::TatraPrayabhava,
            TaddhitaArtha::TatraSambhute,
            TaddhitaArtha::TatraBhava,
            TaddhitaArtha::TataAgata,
            TaddhitaArtha::AsyaNivasa,
            TaddhitaArtha::Bhakti,
            TaddhitaArtha::TenaProktam,
            TaddhitaArtha::TenaKrte,
            TaddhitaArtha::TasyaIdam,
            TaddhitaArtha::TasyaVikara,
            TaddhitaArtha::TasyaAvayava,
            TaddhitaArtha::TenaDivyatiJayatiJitam,
            TaddhitaArtha::TenaSamskrtam,
            TaddhitaArtha::TenaTarati,
            TaddhitaArtha::TenaCarati,
            TaddhitaArtha::TenaJivati,
            TaddhitaArtha::TenaHarati,
            TaddhitaArtha::TenaNirvrtte,
            TaddhitaArtha::TenaSamsrshte,
            TaddhitaArtha::TenaUpasikte,
            TaddhitaArtha::Vartate,
            TaddhitaArtha::PrayacchatiGarhyam,
            TaddhitaArtha::Unchati,
            TaddhitaArtha::TadRakshati,
            TaddhitaArtha::Karoti,
            TaddhitaArtha::Hanti,
            TaddhitaArtha::Grhnati,
            TaddhitaArtha::Carati,
            TaddhitaArtha::Eti,
            TaddhitaArtha::Samavaiti,
            TaddhitaArtha::Pashyati,
            TaddhitaArtha::TasyaDharmyam,
            TaddhitaArtha::TadAsyaPanyam,
            TaddhitaArtha::Praharanam,
            TaddhitaArtha::Avakraya,
            TaddhitaArtha::Shilpam,
            TaddhitaArtha::Mati,
            TaddhitaArtha::Shilam,
            TaddhitaArtha::KarmaAdhyayaneVrttam,
            TaddhitaArtha::HitamBhaksha,
            TaddhitaArtha::TadAsmaiDiyateNiyuktam,
            TaddhitaArtha::Niyuktam,
            TaddhitaArtha::Vyavaharati,
            TaddhitaArtha::Vasati,
            TaddhitaArtha::TadVahati,
            TaddhitaArtha::TadVidhyati,
            TaddhitaArtha::Labdha,
            TaddhitaArtha::Gata,
            TaddhitaArtha::AsminDrshyam,
            TaddhitaArtha::AsyaAbarhi,
            TaddhitaArtha::Samyukta,
            TaddhitaArtha::Anapeta,
            TaddhitaArtha::Nirmita,
            TaddhitaArtha::Priya,
            TaddhitaArtha::TatraSadhu,
            TaddhitaArtha::TatraVasi,
            TaddhitaArtha::TasmaiHitam,
            TaddhitaArtha::TadarthamVikrtehPrakrtau,
            TaddhitaArtha::TadAsyaTadAsminSyat,
            TaddhitaArtha::TenaKritam,
            TaddhitaArtha::TasyaNimittamSamyogotpattau,
            TaddhitaArtha::TasyaIshvara,
            TaddhitaArtha::TatraVidita,
            TaddhitaArtha::TasyaVapa,
            TaddhitaArtha::TadAsminVrddhiAyaLabhaSulkaUpada,
            TaddhitaArtha::TadDharatiVahatiAvahati,
            TaddhitaArtha::SambhavatiAharatiPacati,
            TaddhitaArtha::TadAsyaParimanam,
            TaddhitaArtha::TadArhati,
            TaddhitaArtha::TadVartayati,
            TaddhitaArtha::Apanna,
            TaddhitaArtha::Gacchati,
            TaddhitaArtha::AbhigamanamArhati,
            TaddhitaArtha::Ahrtam,
            TaddhitaArtha::TenaNirvrttam,
            TaddhitaArtha::TamAdhisteBhrtoBhutoBhavi,
            TaddhitaArtha::Vayasi,
            TaddhitaArtha::TenaTulyam,
            TaddhitaArtha::TatraIva,
            TaddhitaArtha::TasyaIva,
            TaddhitaArtha::TadArham,
            TaddhitaArtha::TasyaBhava,
            TaddhitaArtha::TasyaKarman,
            TaddhitaArtha::GunavacanaBhava,
            TaddhitaArtha::GunavacanaKarman,
            TaddhitaArtha::DhanyanamBhavaneKshetre,
            TaddhitaArtha::Krta,
            TaddhitaArtha::Darshana,
            TaddhitaArtha::Vyapnoti,
            TaddhitaArtha::Prapnoti,
            TaddhitaArtha::TadAnubhavati,
            TaddhitaArtha::Gami,
            TaddhitaArtha::AlamGami,
            TaddhitaArtha::BhutaPurva,
            TaddhitaArtha::EkahaGama,
            TaddhitaArtha::TasyaPakamula,
            TaddhitaArtha::TasyaMula,
            TaddhitaArtha::TenaVitta,
            TaddhitaArtha::TadAsyaSamjatam,
            TaddhitaArtha::TadAsyaPramanam,
            TaddhitaArtha::Parimana,
            TaddhitaArtha::Avasana,
            TaddhitaArtha::Adhika,
            TaddhitaArtha::Nimana,
            TaddhitaArtha::Purana,
            TaddhitaArtha::TatraKushala,
            TaddhitaArtha::TatraKama,
            TaddhitaArtha::TatraAdyuna,
            TaddhitaArtha::TatraParijata,
            TaddhitaArtha::Hari,
            TaddhitaArtha::AciraApahrta,
            TaddhitaArtha::Karin,
            TaddhitaArtha::Anvicchati,
            TaddhitaArtha::Unmanah,
            TaddhitaArtha::Drashtari,
            TaddhitaArtha::TadAsyaAstiAsmin,
            TaddhitaArtha::DigDeshaKala,
            TaddhitaArtha::Ajnate,
            TaddhitaArtha::Kutsite,
            TaddhitaArtha::Anukampayam,
            TaddhitaArtha::Tanutve,
            TaddhitaArtha::DvayorEka,
            TaddhitaArtha::BahunamEka,
            TaddhitaArtha::Avakshepane,
            TaddhitaArtha::Alpe,
            TaddhitaArtha::Hrasve,
            TaddhitaArtha::IvePratikrtau,
            TaddhitaArtha::AyudhaJiviSangha,
            TaddhitaArtha::AnatyantaGati,
            TaddhitaArtha::Acchadana,
            TaddhitaArtha::Svarthe,
            TaddhitaArtha::Matsye,
            TaddhitaArtha::KriyaAbhyavrttiGanana,
            TaddhitaArtha::PrakaraVacane,
            TaddhitaArtha::TatPrakrtaVacane,
            TaddhitaArtha::Tadarthye,
            TaddhitaArtha::Prashamsa,
            TaddhitaArtha::AbhutaTadbhava,
            TaddhitaArtha::GunavacanaMatup,
        ];
        ITEMS.iter().copied()
    }
}

impl TaddhitaArtha {
    /// The rule that introduces this meaning, such as `5.1.115`. It is not always the rule that
    /// adds a given pratyaya, since later rules use the same meaning. A range, such as
    /// `4.2.67-4.2.70`, is a meaning that several rules introduce together. `None` means that no
    /// single rule introduces it.
    pub fn sutra(self) -> Option<&'static str> {
        use TaddhitaArtha::*;
        match self {
            TasyaApatyam => Some("4.1.92"),
            TasyaApatyamTannamika => Some("4.1.113"),
            Gotra => Some("4.1.98"),
            Jatau => Some("4.1.161"),
            Janapada => Some("4.1.168"),
            TenaRaktam => Some("4.2.1"),
            SamskrtamBhaksha => Some("4.2.16"),
            SaAsyaDevata => Some("4.2.24"),
            TasyaSamuha => Some("4.2.37"),
            TasyaVishayoDeshe => Some("4.2.52"),
            TadAdhiteTadVeda => Some("4.2.59"),
            Caturarthika => Some("4.2.67-4.2.70"),
            Sheshe => Some("4.2.92"),
            TatraJata => Some("4.3.25"),
            TatraKrtaLabdhaKritaKushala => Some("4.3.38"),
            TatraPrayabhava => Some("4.3.39"),
            TatraSambhute => Some("4.3.41"),
            TatraBhava => Some("4.3.53"),
            TataAgata => Some("4.3.74"),
            AsyaNivasa => Some("4.3.89"),
            Bhakti => Some("4.3.95"),
            TenaProktam => Some("4.3.101"),
            TenaKrte => Some("4.3.116"),
            TasyaIdam => Some("4.3.120"),
            TasyaVikara => Some("4.3.134"),
            TasyaAvayava => Some("4.3.135"),
            TenaDivyatiJayatiJitam => Some("4.4.2"),
            TenaSamskrtam => Some("4.4.3"),
            TenaTarati => Some("4.4.5"),
            TenaCarati => Some("4.4.8"),
            TenaJivati => Some("4.4.12"),
            TenaHarati => Some("4.4.15"),
            TenaNirvrtte => Some("4.4.19"),
            TenaSamsrshte => Some("4.4.22"),
            TenaUpasikte => Some("4.4.26"),
            Vartate => Some("4.4.27"),
            PrayacchatiGarhyam => Some("4.4.30"),
            Unchati => Some("4.4.32"),
            TadRakshati => Some("4.4.33"),
            Karoti => Some("4.4.34"),
            Hanti => Some("4.4.35"),
            Grhnati => Some("4.4.39"),
            Carati => Some("4.4.41"),
            Eti => Some("4.4.42"),
            Samavaiti => Some("4.4.43"),
            Pashyati => Some("4.4.46"),
            TasyaDharmyam => Some("4.4.47"),
            TadAsyaPanyam => Some("4.4.51"),
            Praharanam => Some("4.4.57"),
            Avakraya => Some("4.4.50"),
            Shilpam => Some("4.4.55"),
            Mati => Some("4.4.60"),
            Shilam => Some("4.4.61"),
            KarmaAdhyayaneVrttam => Some("4.4.63"),
            HitamBhaksha => Some("4.4.65"),
            TadAsmaiDiyateNiyuktam => Some("4.4.66"),
            Niyuktam => Some("4.4.69"),
            Vyavaharati => Some("4.4.72"),
            Vasati => Some("4.4.73"),
            TadVahati => Some("4.4.76"),
            TadVidhyati => Some("4.4.83"),
            Labdha => Some("4.4.85"),
            Gata => Some("4.4.86"),
            AsminDrshyam => Some("4.4.87"),
            AsyaAbarhi => Some("4.4.88"),
            Samyukta => Some("4.4.90"),
            Anapeta => Some("4.4.92"),
            Nirmita => Some("4.4.93"),
            Priya => Some("4.4.95"),
            TatraSadhu => Some("4.4.98"),
            TatraVasi => Some("4.4.107"),
            TasmaiHitam => Some("5.1.5"),
            TadarthamVikrtehPrakrtau => Some("5.1.12"),
            TadAsyaTadAsminSyat => Some("5.1.16"),
            TenaKritam => Some("5.1.37"),
            TasyaNimittamSamyogotpattau => Some("5.1.38"),
            TasyaIshvara => Some("5.1.42"),
            TatraVidita => Some("5.1.43"),
            TasyaVapa => Some("5.1.45"),
            TadAsminVrddhiAyaLabhaSulkaUpada => Some("5.1.47"),
            TadDharatiVahatiAvahati => Some("5.1.50"),
            SambhavatiAharatiPacati => Some("5.1.52"),
            TadAsyaParimanam => Some("5.1.57"),
            TadArhati => Some("5.1.63"),
            TadVartayati => Some("5.1.72"),
            Apanna => Some("5.1.73"),
            Gacchati => Some("5.1.74"),
            AbhigamanamArhati => Some("5.1.74.1"),
            Ahrtam => Some("5.1.77"),
            TenaNirvrttam => Some("5.1.79"),
            TamAdhisteBhrtoBhutoBhavi => Some("5.1.80"),
            Vayasi => Some("5.1.81"),
            TenaTulyam => Some("5.1.115"),
            TatraIva => Some("5.1.116"),
            TasyaIva => Some("5.1.116"),
            TadArham => Some("5.1.117"),
            TasyaBhava => Some("5.1.119"),
            TasyaKarman => Some("5.1.124"),
            GunavacanaBhava => Some("5.1.124"),
            GunavacanaKarman => Some("5.1.124"),
            DhanyanamBhavaneKshetre => Some("5.2.1"),
            Krta => Some("5.2.5"),
            Darshana => Some("5.2.6"),
            Vyapnoti => Some("5.2.7"),
            Prapnoti => Some("5.2.8"),
            TadAnubhavati => Some("5.2.10"),
            Gami => Some("5.2.11"),
            AlamGami => Some("5.2.15"),
            BhutaPurva => Some("5.2.18"),
            EkahaGama => Some("5.2.19"),
            TasyaPakamula => Some("5.2.24"),
            TasyaMula => Some("5.2.25"),
            TenaVitta => Some("5.2.26"),
            TadAsyaSamjatam => Some("5.2.36"),
            TadAsyaPramanam => Some("5.2.37"),
            Parimana => Some("5.2.39"),
            Avasana => Some("5.2.42"),
            Adhika => Some("5.2.45"),
            Nimana => Some("5.2.47"),
            Purana => Some("5.2.48"),
            TatraKushala => Some("5.2.63"),
            TatraKama => Some("5.2.65"),
            TatraAdyuna => Some("5.2.67"),
            TatraParijata => Some("5.2.68"),
            Hari => Some("5.2.69"),
            AciraApahrta => Some("5.2.70"),
            Karin => Some("5.2.72"),
            Anvicchati => Some("5.2.75"),
            Unmanah => Some("5.2.80"),
            Drashtari => Some("5.2.91"),
            TadAsyaAstiAsmin => Some("5.2.94"),
            DigDeshaKala => Some("5.3.27"),
            Ajnate => Some("5.3.73"),
            Kutsite => Some("5.3.74"),
            Anukampayam => Some("5.3.76"),
            Tanutve => Some("5.3.91"),
            DvayorEka => Some("5.3.92"),
            BahunamEka => Some("5.3.93"),
            Avakshepane => Some("5.3.95"),
            Alpe => Some("5.3.85"),
            Hrasve => Some("5.3.86"),
            IvePratikrtau => Some("5.3.96"),
            AyudhaJiviSangha => Some("5.3.114"),
            AnatyantaGati => Some("5.4.4"),
            Acchadana => Some("5.4.6"),
            Svarthe => None,
            Matsye => Some("5.4.16"),
            KriyaAbhyavrttiGanana => Some("5.4.17"),
            PrakaraVacane => Some("5.4.3"),
            TatPrakrtaVacane => Some("5.4.21"),
            Tadarthye => Some("5.4.24"),
            Prashamsa => Some("5.3.66"),
            AbhutaTadbhava => Some("5.4.50"),
            GunavacanaMatup => Some("5.2.94"),
        }
    }

    /// Returns whether `self` is either identical to `other` or falls under `other` as a subtype.
    pub fn is_type_of(&self, parent: Self) -> bool {
        match self {
            Self::Gotra => matches!(parent, Self::Gotra | Self::TasyaApatyam),
            Self::TasyaApatyamTannamika => {
                matches!(parent, Self::TasyaApatyamTannamika | Self::TasyaApatyam)
            }
            Self::GunavacanaMatup => {
                matches!(parent, Self::GunavacanaMatup | Self::TadAsyaAstiAsmin)
            }
            Self::GunavacanaBhava => matches!(parent, Self::GunavacanaBhava | Self::TasyaBhava),
            Self::GunavacanaKarman => {
                matches!(parent, Self::GunavacanaKarman | Self::TasyaKarman)
            }
            _ => *self == parent,
        }
    }
}

/// The information required to derive a *taddhitānta*.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Taddhitanta {
    pratipadika: Pratipadika,
    taddhita: Taddhita,
    artha: Option<TaddhitaArtha>,
    require: Option<String>,
}

impl Taddhitanta {
    /// Defines a simple `Taddhitanta`.
    ///
    /// For more options, use `Taddhitanta::builder()` instead.
    pub fn new(pratipadika: Pratipadika, taddhita: Taddhita) -> Self {
        Self {
            pratipadika,
            taddhita,
            artha: None,
            require: None,
        }
    }
    /// Returns a new builder for this struct.
    pub fn builder() -> TaddhitantaBuilder {
        TaddhitantaBuilder::default()
    }

    /// The *prātipadika* to use in the derivation.
    pub fn pratipadika(&self) -> &Pratipadika {
        &self.pratipadika
    }

    /// The *taddhita pratyaya* to use in the derivation.
    pub fn taddhita(&self) -> Taddhita {
        self.taddhita
    }

    /// The artha condition to use in the derivation. If not set, any artha is allowed.
    pub fn artha(&self) -> Option<TaddhitaArtha> {
        self.artha
    }

    /// The value that the *kṛdanta* must match, if defined.
    pub fn require(&self) -> &Option<String> {
        &self.require
    }

    /// Sets the required value for this *taddhitānta*.
    pub fn with_require(mut self, s: impl AsRef<str>) -> Self {
        self.require = Some(s.as_ref().to_string());
        self
    }
}

/// Convenience struct for building a `TaddhitantaArgs` object.
#[derive(Clone, Default, Eq, Hash, PartialEq)]
pub struct TaddhitantaBuilder {
    pratipadika: Option<Pratipadika>,
    taddhita: Option<Taddhita>,
    artha: Option<TaddhitaArtha>,
    require: Option<String>,
}

impl TaddhitantaBuilder {
    /// Sets the pratipadika to use in the derivation.
    pub fn pratipadika(&mut self, val: Pratipadika) -> &mut Self {
        self.pratipadika = Some(val);
        self
    }

    /// Sets the taddhita-pratyaya to use in the derivation.
    pub fn taddhita(&mut self, val: Taddhita) -> &mut Self {
        self.taddhita = Some(val);
        self
    }

    /// Sets the artha to use in the derivation.
    pub fn artha(&mut self, val: TaddhitaArtha) -> &mut Self {
        self.artha = Some(val);
        self
    }

    /// Sets the value that the krdanta must have.
    pub fn require(&mut self, text: impl AsRef<str>) -> &mut Self {
        self.require = Some(text.as_ref().to_string());
        self
    }

    /// Converts the arguments in this builder into a `TaddhitantaArgs` struct.
    ///
    /// `build()` will fail if any args are missing.
    pub fn build(&self) -> Result<Taddhitanta> {
        Ok(Taddhitanta {
            pratipadika: match &self.pratipadika {
                Some(x) => x.clone(),
                _ => return Err(Error::missing_required_field("pratipadika")),
            },
            taddhita: match self.taddhita {
                Some(x) => x,
                _ => return Err(Error::missing_required_field("taddhita")),
            },
            artha: self.artha,
            require: self.require.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artha_includes() {
        use TaddhitaArtha::*;
        // Child relationship --> true
        assert!(Gotra.is_type_of(TasyaApatyam));
        // Equality --> true
        assert!(TasyaApatyam.is_type_of(TasyaApatyam));
        // Parent relationship --> false
        assert!(!TasyaApatyam.is_type_of(Gotra));
    }

    #[test]
    fn drshya() {
        use Taddhita as T;

        // Tests that nothing panics.
        for taddhita in T::iter() {
            let _drshya = taddhita.drshya();
        }

        assert_eq!(T::tamap.drshya(), "tama");
        assert_eq!(T::jAtIyar.drshya(), "jAtIya");

        assert_eq!(T::Pak.drshya(), "Ayana");
        assert_eq!(T::Qa.drshya(), "eya");
        assert_eq!(T::Ka.drshya(), "Ina");
        assert_eq!(T::CaR.drshya(), "Iya");
        assert_eq!(T::Gac.drshya(), "ina");
        assert_eq!(T::Wak.drshya(), "ika");

        // drshya for vibhakti
        assert_eq!(T::dAnIm.drshya(), "dAnIm");
        // But, just 'a' for at
        assert_eq!(T::at.drshya(), "a");

        assert_eq!(T::tasil.drshya(), "tas");
    }

    #[test]
    fn anubandhas() {
        use Taddhita as T;

        // Tests that nothing panics.
        for taddhita in T::iter() {
            let _anubandhas = taddhita.anubandhas();
        }

        // A few examples.
        use Anubandha as A;
        assert_eq!(T::cPaY.anubandhas(), vec![A::cit, A::Yit]);
        assert_eq!(T::jAtIyar.anubandhas(), vec![A::rit]);

        // anubandhas for vibhakti
        assert_eq!(T::dAnIm.anubandhas(), vec![]);
        // But, just 'a' for at
        assert_eq!(T::at.anubandhas(), vec![A::tit]);
    }
}

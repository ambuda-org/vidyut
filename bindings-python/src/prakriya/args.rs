//! Wrappers for vidyut-prakriya arguments.
//!
//! Pyo3 doesn't allow us to annotate existing enums, and using a wrapping struct has poor
//! ergonomics for callers. So instead, redefine our enums of interest.
use crate::macro_utils::{py_aupadeshika, py_enum};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use vidyut_prakriya::args::{BaseKrt as Krt, Krt as RustKrt, *};

/// One of the "indicatory" letters attached to an *aupadeśika*.
#[pyclass(name = "Anubandha", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Eq, Hash, PartialEq, PartialOrd)]
#[allow(non_camel_case_types)]
pub enum PyAnubandha {
    /// Placeholder *it* with no specific meaning.
    adit,
    /// (pratyaya) prevents it-agama for nisthA pratyayas per 7.2.16 but allows it optionally in
    /// non-kartari usage per 7.2.17.
    Adit,
    /// (dhatu) indicates the mandatory use of num-Agama (vidi~ -> vind).
    idit,
    /// (pratyaya) prevents it-Agama for nisthA pratyayas per 7.2.14.
    Idit,
    /// (pratyaya) optionally allows it-agama for ktvA-pratyaya per 7.2.56.
    udit,
    /// (pratyaya) optionally allows it-agama per 7.2.44.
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
    /// (taddhita) replaced by "ik".
    Wit,
    /// (adesha) indicates replacement of the "Ti" section of the previous term per 6.4.143.
    qit,
    /// (taddhita) replaced with "ey" per 7.1.2.
    Qit,
    /// (pratyaya) causes vrddhi per 7.2.115.
    Rit,
    /// (pratyaya) causes *svarita*.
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
    /// (pratyaya)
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
}

py_enum!(
    PyAnubandha,
    Anubandha,
    [
        adit, Adit, idit, Idit, udit, Udit, fdit, xdit, edit, odit, kit, Kit, Git, Nit, cit, Cit,
        jit, Jit, Yit, wit, Wit, qit, Qit, Rit, tit, nit, pit, Pit, mit, rit, lit, Sit, zit, sit,
        irit, YIt, wvit, qvit
    ]
);

/// A dhatu's *gaṇa* or major category.
#[pyclass(name = "Gana", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Eq, Hash, PartialEq, PartialOrd)]
pub enum PyGana {
    /// The first gaṇa, whose first dhatu is `BU`.
    Bhvadi,
    /// The second gaṇa, whose first dhatu is `ad`.
    Adadi,
    /// The third gaṇa, whose first dhatu is `hu`.
    Juhotyadi,
    /// The fourth gaṇa, whose first dhatu is `div`.
    Divadi,
    /// The fifth gaṇa, whose first dhatu is `su`.
    Svadi,
    /// The sixth gaṇa, whose first dhatu is `tud`.
    Tudadi,
    /// The seventh gaṇa, whose first dhatu is `ruD`.
    Rudhadi,
    /// The eighth gaṇa, whose first dhatu is `tan`.
    Tanadi,
    /// The ninth gaṇa, whose first dhatu is `krI`.
    Kryadi,
    /// The tenth gaṇa, whose first dhatu is `cur`.
    Curadi,
    /// The kandvAdi gaṇa, whose first dhatu is `kaRqU`.
    Kandvadi,
}

py_enum!(
    PyGana,
    Gana,
    [Bhvadi, Adadi, Juhotyadi, Divadi, Svadi, Tudadi, Rudhadi, Tanadi, Kryadi, Curadi, Kandvadi]
);

/// A dhatu's *gaṇa* or minor category.
#[pyclass(name = "Antargana", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PyAntargana {
    /// Antargana of *bhU* gana. A dhatu in this antargana uses a shortened vowel when followed by
    /// Ric-pratyaya.
    Ghatadi,
    /// Antargana of *tud* gana. Pratyayas that follow dhatus in kut-Adi will generally be marked
    /// Nit per 1.2.1. Required because of duplicates like `juqa~`.
    Kutadi,
    /// Antargana of *cur* gana ending with `zvada~` / `svAda~`. A dhatu in this antargana
    /// optionaly uses Ric-pratyaya when taking an object. Required because of duplicates like
    /// `tuji~`.
    Asvadiya,
    /// Antargana of *cur* gana ending with `Dfza~`. A dhatu in this antargana optionally uses
    /// Ric-pratyaya. Required because of duplicates like `SraTa~`.
    Adhrshiya,
    /// Antargana of *cur* gana ending with `kusma~`. A dhatu in this antargana is always
    /// ātmanepadī. Required because of duplicates like `daSi~`.
    Akusmiya,
}

py_enum!(
    PyAntargana,
    Antargana,
    [Ghatadi, Kutadi, Asvadiya, Adhrshiya, Akusmiya]
);

/// The complete list of ordinary *kṛt* pratyayas.
///
/// Each pratyaya name is written in the SLP1 encoding scheme.
#[pyclass(name = "Krt", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[allow(non_camel_case_types)]
pub enum PyKrt {
    /// -a
    a,
    /// -a,
    aN,
    /// -a
    ac,
    /// -a
    aR,
    /// -aDyE
    aDyE,
    /// -aDyE
    aDyEn,
    /// -at (jarat)
    atfn,
    /// -aTu (vepaTu). Allowed only for dhatus that are `qvit`.
    aTuc,
    /// -ani
    ani,
    /// -anIya (gamanIya, BavanIya, ...)
    anIyar,
    /// -a
    ap,
    /// -ase
    ase,
    /// -ase
    asen,
    /// -Alu
    Aluc,
    /// -Aru
    Aru,
    /// -ika
    ika,
    /// -ikavaka
    ikavaka,
    /// -i
    iY,
    /// -itra
    itra,
    /// -in. The trailing `_` is to avoid colliding with Rust's `in` keyword.
    in_,
    /// -in
    ini,
    /// -izRu (alaMkarizRu, prajanizRu, ...)
    izRuc,
    /// -u (yuyutsu, Bikzu, ...)
    u,
    /// -uka
    ukaY,
    /// -Uka
    Uka,
    /// -a
    ka,
    /// -a
    kaY,
    /// -aDyE
    kaDyE,
    /// -aDyE
    kaDyEn,
    /// -am
    kamul,
    /// -as (visfpaH, ...)
    kasun,
    /// -a
    kap,
    /// -ase
    kase,
    /// -ase
    kasen,
    /// -Ana (cakrARa, ...)
    kAnac,
    /// -i (udaDi, ...)
    ki,
    /// -i
    kin,
    /// -ura (BaNgura, ...)
    kurac,
    /// -elima (pacelima, ...)
    kelimar,
    /// -ta (gata, bhUta, ...)
    kta,
    /// -tavat (gatavat, bhUtavat, ...)
    ktavatu,
    /// -ti
    ktic,
    /// -ti
    ktin,
    /// -tri
    ktri,
    /// -tvA (gatvA, bhUtva, ...)
    ktvA,
    /// -nu
    knu,
    /// -mara
    kmarac,
    /// -ya
    kyap,
    /// -ru (BIru)
    kru,
    /// -ruka (BIruka)
    krukan,
    /// -luka (BIluka)
    klukan,
    /// -van
    kvanip,
    /// -vara
    kvarap,
    /// -vas
    kvasu,
    /// -snu (glAsnu, jizRu, ...)
    ksnu,
    /// (empty suffix)
    kvin,
    /// (empty suffix)
    kvip,
    /// -a (priyaMvada, vaSaMvada)
    Kac,
    /// -a
    KaS,
    /// -a (Izatkara, duzkara, sukara, ...)
    Kal,
    /// -izRu
    KizRuc,
    /// -uka
    KukaY,
    /// -ana
    Kyun,
    /// -a
    Ga,
    /// -a
    GaY,
    /// -in
    GinuR,
    /// -ura
    Gurac,
    /// -van
    Nvanip,
    /// -Ana
    cAnaS,
    /// -ana
    Yyuw,
    /// -a
    wa,
    /// -a
    wak,
    /// -a
    qa,
    /// -ara,
    qara,
    /// -u
    qu,
    /// -a
    Ra,
    /// -am
    Ramul,
    /// -in
    Rini,
    /// -ya
    Ryat,
    /// -ana
    Ryuw,
    /// (empty)
    Rvi,
    /// -aka
    Rvuc,
    /// -aka
    Rvul,
    /// -tave
    taveN,
    /// -tave
    taven,
    /// -tavE
    tavE,
    /// -tavya (gantavya, bhavitavya, ...)
    tavya,
    /// -tavya
    tavyat,
    /// -tum (gantum, bhavitum, ...)
    tumun,
    /// -tf (gantA, bhavitA, ...)
    tfc,
    /// -tf
    tfn,
    /// -tos (udetoH)
    tosun,
    /// -Taka (gATaka)
    Takan,
    /// -na
    naN,
    /// -naj
    najiN,
    /// -na (svapna)
    nan,
    /// -ni,
    ni,
    /// -man
    manin,
    /// -ya
    ya,
    /// -ya
    yat,
    /// -ana
    yuc,
    /// -na (namra, kampra, ...)
    ra,
    /// -ru
    ru,
    /// -ana
    lyu,
    /// -ana
    lyuw,
    /// -van
    vanip,
    /// -vara
    varac,
    /// (empty suffix)
    vic,
    /// (none)
    viw,
    /// -aka
    vuY,
    /// -aka
    vun,
    /// -Aka
    zAkan,
    /// -tra
    zwran,
    /// -aka
    zvun,
    /// -a
    Sa,
    /// -at (gacCat, Bavat, ...)
    Satf,
    /// -aDyE
    SaDyE,
    /// -aDyE
    SaDyEn,
    /// -Ana (laBamAna, sevamAna, ...)
    SAnac,
    /// -Ana
    SAnan,
    /// -se
    se,
    /// -se
    sen,
    /// -a (3.3.43). Listed last so that no other variant is renumbered.
    Rac,
}

py_aupadeshika!(
    PyKrt,
    Krt,
    [
        a, aN, ac, aR, aDyE, aDyEn, atfn, aTuc, ani, anIyar, ap, ase, asen, Aluc, Aru, ika,
        ikavaka, iY, itra, in_, ini, izRuc, u, ukaY, Uka, ka, kaY, kaDyE, kaDyEn, kamul, kasun,
        kap, kase, kasen, kAnac, ki, kin, kurac, kelimar, kta, ktavatu, ktic, ktin, ktri, ktvA,
        knu, kmarac, kyap, kru, krukan, klukan, kvanip, kvarap, kvasu, ksnu, kvin, kvip, Kac, KaS,
        Kal, KizRuc, KukaY, Kyun, Ga, GaY, GinuR, Gurac, Nvanip, cAnaS, Yyuw, wa, wak, qa, qara,
        qu, Ra, Ramul, Rini, Ryat, Ryuw, Rvi, Rvuc, Rvul, taveN, taven, tavE, tavya, tavyat, tumun,
        tfc, tfn, tosun, Takan, naN, najiN, nan, ni, manin, ya, yat, yuc, ra, ru, lyu, lyuw, vanip,
        varac, vic, viw, vuY, vun, zAkan, zwran, zvun, Sa, Satf, SaDyE, SaDyEn, SAnac, SAnan, se,
        sen, Rac
    ]
);

#[pyclass(name = "Unadi", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[allow(non_camel_case_types)]
/// The complete list of *uṇādi* pratyayas.
///
/// Each pratyaya name is written in the SLP1 encoding scheme.
pub enum PyUnadi {
    /// -a
    a,
    /// -aknu
    aknuc,
    /// -aNga
    aNgac,
    /// -adAnu
    radAnuk,
    /// -a
    ac,
    /// -aj
    aji,
    /// -awa
    awan,
    /// -aw
    awi,
    /// -aWa
    aWa,
    /// -aRqa
    aRqan,
    /// -ata
    atac,
    /// -at
    ati,
    /// -ati
    ati_,
    /// -atra
    atran,
    /// -atri
    atrin,
    /// -aTa
    aTa,
    /// -ad
    adi,
    /// -a
    an,
    /// -ani
    ani,
    /// -anu
    anuN,
    /// -anya
    anya,
    /// -anyu
    anyuc,
    /// -apa
    apa,
    /// -abaka
    abaka,
    /// -amba
    ambac,
    /// -aBa
    aBac,
    /// -ama
    ama,
    /// -ama (praTama)
    amac,
    /// -amba
    ambaj,
    /// -ayu
    ayu,
    /// -ara
    ara,
    /// -ara
    aran,
    /// -ar
    aran_,
    /// -aru
    aru,
    /// -a
    al,
    /// -ala (maNgala)
    alac,
    /// -ali
    alic,
    /// -avi
    avi,
    /// -a
    asa,
    /// -asa
    asac,
    /// -asAna
    asAnac,
    /// -as
    asi,
    /// -as (cetas)
    asun,
    /// -A
    A,
    /// -Aka
    Aka,
    /// -AgU
    AgUc,
    /// -Awa
    Awac,
    /// -ARaka
    ARaka,
    /// -Atu
    Atu,
    /// -Atfka
    Atfkan,
    /// -Anaka
    Anaka,
    /// -Ana
    Anac,
    /// -Anu
    Anuk,
    /// -Anya
    Anya,
    /// -Ayya
    Ayya,
    /// -Ara
    Aran,
    /// -Ala
    Ala,
    /// -Ala
    Alac,
    /// -Ala
    AlaY,
    /// -AlIya
    AlIyac,
    /// -A
    Asa,
    /// -As
    Asi,
    /// -i
    i,
    /// -ika
    ikan,
    /// -ij
    iji,
    /// -i
    iY,
    /// -i
    iR,
    /// -ita
    ita,
    /// -ita
    itac,
    /// -ita
    itan,
    /// -it
    iti,
    /// -itnu
    itnuc,
    /// -itra
    itra,
    /// -itva
    itvan,
    /// -iTi
    iTin,
    /// -i
    in_,
    /// -ina
    inac,
    /// -ina
    inaR,
    /// -ina
    inan,
    /// -in
    ini,
    /// -iman
    imanic,
    /// -iman
    imanin,
    /// -ila
    ilac,
    /// -izWa
    izWac,
    /// -izWu
    izWuc,
    /// -izRu
    izRuc,
    /// -isa
    isan,
    /// -is
    isi,
    /// -is
    isin,
    /// -I
    I,
    /// -Ika
    Ikan,
    /// -Ici
    Ici,
    /// -Ida
    Ida,
    /// -Ira
    Irac,
    /// -Ira
    Iran,
    /// -Iza
    Izan,
    /// -u
    u,
    /// -uka
    ukan,
    /// -uqa
    uqac,
    /// -u
    uR,
    /// -ut
    uti,
    /// -utra
    utra,
    /// -una
    una,
    /// -una
    unan,
    /// -unas
    unasi,
    /// -uni
    uni,
    /// -unta
    unta,
    /// -unti
    unti,
    /// -uma
    uma,
    /// -umBa
    umBa,
    /// -ura
    urac,
    /// -ura
    uran,
    /// -ur
    uran_,
    /// -uri
    urin,
    /// -ula
    ulac,
    /// -uli
    uli,
    /// -uza
    uzac,
    /// -us (Danus)
    usi,
    /// -U
    U,
    /// -Uka
    Uka,
    /// -Uka
    UkaR,
    /// -UKa
    UKa,
    /// -UTa
    UTan,
    /// -Uma
    Uma,
    /// -U
    Ur,
    /// -Ura
    Uran,
    /// -Uza
    Uzan,
    /// -f
    f,
    /// -ft
    ftin,
    /// -f
    fn_,
    /// -eRu
    eRu,
    /// -eRya
    eRya,
    /// -era
    erak,
    /// -elima
    elimac,
    /// -ota
    otac,
    /// -ora
    oran,
    /// -ola
    olac,
    /// -ka
    ka,
    /// -ka
    kak,
    /// -kaNkaRa
    kaNkaRa,
    /// -kaRa
    kaRa,
    /// -katu
    katu,
    /// -katni
    katnic,
    /// -katra
    katra,
    /// -kTa
    kTan,
    /// -ka
    kan,
    /// -anas
    kanasi,
    /// -an
    kanin,
    /// -kanu
    kanum,
    /// -kanya
    kanyan,
    /// -kanyu
    kanyuc,
    /// -kapa
    kapa,
    /// -kapa
    kapan,
    /// -am
    kamin,
    /// -kaya
    kayan,
    /// -kara
    karan,
    /// -kala
    kala,
    /// -kAku
    kAku,
    /// -kAla
    kAlan,
    /// -ika
    kikan,
    /// -kita
    kitac,
    /// -kinda
    kindac,
    /// -kira
    kirac,
    /// -kizya
    kizyan,
    /// -kIka
    kIkac,
    /// -kIka
    kIkan,
    /// -kIwa
    kIwan,
    /// -ku
    ku,
    /// -ku
    kuk,
    /// -kuka
    kukan,
    /// -kuza
    kuzan,
    /// -kU
    kU,
    /// -kta
    kta,
    /// -ktnu
    ktnu,
    /// -ktra
    ktra,
    /// -kTi
    kTin,
    /// -kna
    kna,
    /// -kni
    knin,
    /// -kmala
    kmalan,
    /// -ana
    kyu,
    /// -ana
    kyun,
    /// -kra
    kran,
    /// -krara
    kraran,
    /// -kri
    kri,
    /// -kri
    krin,
    /// -ruka
    krukan,
    /// -kru
    krun,
    /// -kla
    kla,
    /// -kva
    kvan,
    /// -van
    kvanip,
    /// -kvi
    kvin,
    /// -
    kvip,
    /// -aka
    kvun,
    /// -ksara
    ksaran,
    /// -ksi
    ksi,
    /// -ksu
    ksu,
    /// -kseyya
    kseyya,
    /// -ksna
    ksna,
    /// -Ka
    Ka,
    /// -ga
    ga,
    /// -ga
    gak,
    /// -ga
    gaR,
    /// -ga
    gan,
    /// -GaTi
    GaTin,
    /// -ca
    caw,
    /// -catu
    catu,
    /// -c
    cik,
    /// -Ja
    Jac,
    /// -Ji
    Jic,
    /// -Yu
    YuR,
    /// -wa
    wa,
    /// -wa
    wan,
    /// -wiza
    wizac,
    /// -Wa
    Wa,
    /// -qa
    qa,
    /// -qau
    qau,
    /// -ra
    qraw,
    /// -qati
    qati,
    /// -avat
    qavatu,
    /// -qim
    qimi,
    /// -quta
    qutac,
    /// -qu
    qun,
    /// -ums
    qumsun,
    /// -U
    qU,
    /// -E
    qE,
    /// -Es
    qEsi,
    /// -o
    qo,
    /// -os
    qosi,
    /// -O
    qO,
    /// -qri
    qri,
    /// -Qa
    Qa,
    /// -Ritra
    Ritran,
    /// -Ru
    Ru,
    /// -Ruka
    Rukan,
    /// -ta
    ta,
    /// -taka
    takan,
    /// -ta
    tan,
    /// -tana
    tanan,
    /// -taSa
    taSan,
    /// -taSas
    taSasun,
    /// -ti
    ti,
    /// -tika
    tikan,
    /// -tu
    tu,
    /// -tu
    tun,
    /// -tf
    tfc,
    /// -tf
    tfn,
    /// -tna
    tnaR,
    /// -tyu
    tyuk,
    /// -tra
    tra,
    /// -tra
    tran,
    /// -tri
    trin,
    /// -tri
    trip,
    /// -tva
    tvan,
    /// -Ta
    Tak,
    /// -da
    da,
    /// -da
    dan,
    /// -Du
    Duk,
    /// -na
    na,
    /// -na
    nak,
    /// -ni
    ni,
    /// -nu
    nu,
    /// -pa
    pa,
    /// -pAsa
    pAsa,
    /// -Pa
    Pak,
    /// -ba
    ban,
    /// -Ba
    Ba,
    /// -Ba
    Ban,
    /// -ma
    mak,
    /// -madi
    madik,
    /// -ma
    man,
    /// -man
    mani,
    /// -man
    maniR,
    /// -man
    manin,
    /// -mi
    mi,
    /// -mi
    min,
    /// -mu
    muk,
    /// -ya
    ya,
    /// -ya
    yak,
    /// -ya
    yat,
    /// -yatu
    yatuc,
    /// -yu
    yuk,
    /// -ana
    yuc,
    /// -ana
    yun,
    /// -ra
    ra,
    /// -ra
    rak,
    /// -ra
    ran,
    /// -ru
    ru,
    /// -la
    lak,
    /// -va
    va,
    /// -va
    vaR,
    /// -va
    van,
    /// -van
    vanip,
    /// -vara
    varaw,
    /// -vala
    valaY,
    /// -vAla
    vAlac,
    /// -vAla
    vAlan,
    /// -vi
    vin,
    /// -aka
    vun,
    /// -Sa
    Sak,
    /// -Su
    Sun,
    /// -Sva
    SvaR,
    /// -ziva
    zivan,
    /// -zwra
    zwran,
    /// -zvara
    zvarac,
    /// -sa
    sa,
    /// -sa
    san,
    /// -sara
    sara,
    /// -sika
    sikan,
    /// -Ta
    Tan,
    /// -sma
    sman,
    /// -sya
    sya,
    /// -sya
    syan,
}

py_aupadeshika!(
    PyUnadi,
    Unadi,
    [
        a, aknuc, aNgac, radAnuk, ac, aji, awan, awi, aWa, aRqan, atac, ati, ati_, atran, atrin,
        aTa, adi, an, ani, anuN, anya, anyuc, apa, abaka, ambac, aBac, ama, amac, ambaj, ayu, ara,
        aran, aran_, aru, al, alac, alic, avi, asa, asac, asAnac, asi, asun, A, Aka, AgUc, Awac,
        ARaka, Atu, Atfkan, Anaka, Anac, Anuk, Anya, Ayya, Aran, Ala, Alac, AlaY, AlIyac, Asa, Asi,
        i, ikan, iji, iY, iR, ita, itac, itan, iti, itnuc, itra, itvan, iTin, in_, inac, inaR,
        inan, ini, imanic, imanin, ilac, izWac, izWuc, izRuc, isan, isi, isin, I, Ikan, Ici, Ida,
        Irac, Iran, Izan, u, ukan, uqac, uR, uti, utra, una, unan, unasi, uni, unta, unti, uma,
        umBa, urac, uran, uran_, urin, ulac, uli, uzac, usi, U, Uka, UkaR, UKa, UTan, Uma, Ur,
        Uran, Uzan, f, ftin, fn_, eRu, eRya, erak, elimac, otac, oran, olac, ka, kak, kaNkaRa,
        kaRa, katu, katnic, katra, kTan, kan, kanasi, kanin, kanum, kanyan, kanyuc, kapa, kapan,
        kamin, kayan, karan, kala, kAku, kAlan, kikan, kitac, kindac, kirac, kizyan, kIkac, kIkan,
        kIwan, ku, kuk, kukan, kuzan, kU, kta, ktnu, ktra, kTin, kna, knin, kmalan, kyu, kyun,
        kran, kraran, kri, krin, krukan, krun, kla, kvan, kvanip, kvin, kvip, kvun, ksaran, ksi,
        ksu, kseyya, ksna, Ka, ga, gak, gaR, gan, GaTin, caw, catu, cik, Jac, Jic, YuR, wa, wan,
        wizac, Wa, qa, qau, qraw, qati, qavatu, qimi, qutac, qun, qumsun, qU, qE, qEsi, qo, qosi,
        qO, qri, Qa, Ritran, Ru, Rukan, ta, takan, tan, tanan, taSan, taSasun, ti, tikan, tu, tun,
        tfc, tfn, tnaR, tyuk, tra, tran, trin, trip, tvan, Tak, da, dan, Duk, na, nak, ni, nu, pa,
        pAsa, Pak, ban, Ba, Ban, mak, madik, man, mani, maniR, manin, mi, min, muk, ya, yak, yat,
        yatuc, yuk, yuc, yun, ra, rak, ran, ru, lak, va, vaR, van, vanip, varaw, valaY, vAlac,
        vAlan, vin, vun, Sak, Sun, SvaR, zivan, zwran, zvarac, sa, san, sara, sikan, Tan, sman,
        sya, syan
    ]
);

/// The complete list of *taddhita* pratyayas.
///
/// Each pratyaya name is written in the SLP1 encoding scheme.
#[pyclass(name = "Taddhita", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Eq, Hash, PartialEq, PartialOrd)]
#[allow(non_camel_case_types)]
pub enum PyTaddhita {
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
    /// -va
    va,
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
    ///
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
    /// -a (5.2.45). Listed last so that no other variant is renumbered.
    qa,
    /// -tama (5.2.56).
    tamaw,
}

py_aupadeshika!(
    PyTaddhita,
    Taddhita,
    [
        a, akac, ac, aWac, aR, aY, at, atasuc, anic, ap, asic, astAti, Akinic, Arak, iY, itac,
        inac, ini, imanic, ila, ilac, izWan, Ikak, Ikan, Iyasun, eRya, Erak, ka, kak, kawac, kan,
        kap, kalpap, kftvasuc, kuwArac, kuRap, Ka, KaY, Ga, Gac, Gan, Gas, caRap, caraw, cuYcup,
        cPaY, cvi, qAc, Ca, CaR, Cas, jAtIyar, jAhac, Ya, YiWa, Yya, YyaN, Yyaw, wac, waq, wiWan,
        wIwac, weRyaR, wyaR, wyu, wyul, wlaY, Wak, Wac, WaY, Wan, Wap, qaw, qati, qatarac, qatamac,
        qupac, qmatup, qyaR, qvalac, qvun, Qak, QakaY, Qa, QaY, Qinuk, Qrak, Ra, Rini, Rya, tamap,
        tayap, tarap, tal, tasi, tasil, ti, tikan, tIya, tyak, tyakan, tyap, tyu, tyul, tral, trA,
        tva, Tamu, Tyan, TAl, daGnac, dA, dAnIm, deSya, deSIyar, dvayasac, DA, na, naY, nAwac, Pak,
        PaY, PiY, bahuc, biqac, birIsac, Baktal, Brawac, ma, matup, map, mayaw, mAtrac, pASap,
        piwac, ya, yak, yaY, yat, yan, yus, urac, ra, rUpap, rhil, rUpya, lac, va, vati, vatup,
        vaya, valac, vini, viDal, vuk, vuY, vun, vyat, vyan, Sa, SaNkawac, SAlac, Sas, za, zac,
        zkan, zwarac, zWac, zWan, zWal, zPak, zyaN, zyaY, sa, sna, sAti, suc, snaY, ha, qa, tamaw
    ]
);

/// The lakara to use in the derivation.
#[pyclass(name = "Lakara", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PyLakara {
    /// Describes action in the present tense. Ssometimes called the *present indicative*.
    Lat,
    /// Describes unwitnessed past action. Sometimes called the *perfect*.
    Lit,
    /// Describes future action after the current day. Sometimes called the *periphrastic future*.
    Lut,
    /// Describes general future action. Sometimes called the *simple future*.
    Lrt,
    /// The Vedic subjunctive. `vidyut-prakriya` currently has poor support for this lakara.
    Let,
    /// Describes commands. Sometimes called the *imperative*.
    Lot,
    /// Describes past action before the current day. Sometimes called the *imperfect*.
    Lan,
    /// Describes potential or hypothetical actions. Sometimes called the *optative*.
    VidhiLin,
    /// Describes wishes and prayers. Sometimes called the *benedictive*.
    AshirLin,
    /// Describes general past action. Sometimes called the *aorist*.
    Lun,
    /// Describes past counterfactuals ("would not have ..."). Sometimes called the *conditional*.
    Lrn,
}

py_enum!(
    PyLakara,
    Lakara,
    [Lat, Lit, Lut, Lrt, Let, Lot, Lan, VidhiLin, AshirLin, Lun, Lrn]
);

/// The linga to use in the derivation.
#[pyclass(name = "Linga", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PyLinga {
    /// The masculine.
    Pum,
    /// The feminine.
    Stri,
    /// The neuter.
    Napumsaka,
}

py_enum!(PyLinga, Linga, [Pum, Stri, Napumsaka]);

/// The *prayoga* of some tinanta.
#[pyclass(name = "Prayoga", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PyPrayoga {
    /// Usage coreferent with the agent, e.g. "The horse *goes* to the village."
    Kartari,
    /// Usage coreferent with the object, e.g. "The village *is gone to* by the horse."
    Karmani,
    /// Usage without a referent, e.g. "*There is motion* by the horse to the village."
    /// bhAve prayoga generally produces the same forms as karmani prayoga.
    Bhave,
}

py_enum!(PyPrayoga, Prayoga, [Kartari, Karmani, Bhave]);

/// The person of some tinanta.
#[pyclass(name = "Purusha", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PyPurusha {
    /// The third person.
    Prathama,
    /// The second person.
    Madhyama,
    /// The first person.
    Uttama,
}

py_enum!(PyPurusha, Purusha, [Prathama, Madhyama, Uttama]);

/// The pada of some *tiṅanta* or *kṛdanta*.
#[pyclass(name = "DhatuPada", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PyDhatuPada {
    /// *Parasmaipada*, sometimes imprecisely called the "active voice."
    Parasmaipada,
    /// *Ātmanepada*, sometimes imprecisely called the "middle voice."
    Atmanepada,
}

py_enum!(PyDhatuPada, DhatuPada, [Parasmaipada, Atmanepada]);

/// A *pratyaya* that creates a new dhatu.
#[allow(non_camel_case_types)]
#[pyclass(name = "Sanadi", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PySanadi {
    /// `san`, which creates desiderative roots per 3.1.7.
    ///
    /// Examples: buBUzati, ninIzati.
    san,
    /// `yaN`, which creates intensive roots per 3.1.22. For certain dhatus, the semantics are
    /// instead "crooked movement" (by 3.1.23) or "contemptible" action (by 3.1.24).
    ///
    /// Examples: boBUyate, nenIyate.
    ///
    /// Constraints: can be used only if the dhatu starts with a consonant and has exactly one
    /// vowel. If this constraint is violated, our APIs will return an `Error`.
    yaN,
    /// `yaN` with `luk` (unused)
    yaNluk,
    /// `Nic`, which creates causal roots per 3.1.26.
    ///
    /// Examples: BAvayati, nAyayati.
    Ric,
    /// TODO
    kAmyac,
    /// TODO
    kyaN,
    /// TODO
    kyac,
}

py_aupadeshika!(
    PySanadi,
    Sanadi,
    [san, yaN, yaNluk, Ric, kAmyac, kyaN, kyac]
);

/// The number of some tinanta or subanta.
#[pyclass(name = "Vacana", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PyVacana {
    /// The singular.
    Eka,
    /// The dual.
    Dvi,
    /// The plural.
    Bahu,
}

py_enum!(PyVacana, Vacana, [Eka, Dvi, Bahu]);

/// The case ending of some subanta.
#[pyclass(name = "Vibhakti", module = "prakriya", eq, eq_int, ord)]
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PyVibhakti {
    /// The first vibhakti. Sometimes called the *nominative case*.
    Prathama,
    /// The second vibhakti. Sometimes called the *accusative case*.
    Dvitiya,
    /// The third vibhakti. Sometimes called the *instrumental case*.
    Trtiya,
    /// The fourth vibhakti. Sometimes called the *dative case*.
    Caturthi,
    /// The fifth vibhakti. Sometimes called the *ablative case*.
    Panchami,
    /// The sixth vibhakti. Sometimes called the *genitive case*.
    Sasthi,
    /// The seventh vibhakti. Sometimes called the *locative case*.
    Saptami,
    /// The first vibhakti used in the sense of *sambodhana*. Sometimes called the *vocative case*.
    ///
    /// *Sambodhana* is technically not a *vibhakti but rather an additional semantic condition
    /// that conditions the first vibhakti. But we felt that users would find it more convenient to
    /// have this condition available on `Vibhakti` directly rather than have to define the
    /// *sambodhana* condition separately.
    Sambodhana,
}

py_enum!(
    PyVibhakti,
    Vibhakti,
    [Prathama, Dvitiya, Trtiya, Caturthi, Panchami, Sasthi, Saptami, Sambodhana]
);

/// A verb root.
#[pyclass(name = "Dhatu", module = "prakriya", eq, ord)]
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PyDhatu(Dhatu);

impl PyDhatu {
    pub(crate) fn as_rust(&self) -> &Dhatu {
        &self.0
    }
}

#[pymethods]
impl PyDhatu {
    /// Creates a new mula-dhatu.
    ///
    /// `aupadeshika` should be an SLP1 string and include anudatta and svarita accents as
    /// necessary. For examples, see the dhatus in `dhatupatha.tsv`. (If you don't have this file,
    /// consult the rest of our documentation for information on where to find it.)
    #[staticmethod]
    #[pyo3(signature = (aupadeshika, gana, *, antargana=None, prefixes=None, sanadi=None))]
    pub fn mula(
        aupadeshika: String,
        gana: PyGana,
        antargana: Option<PyAntargana>,
        prefixes: Option<Vec<String>>,
        sanadi: Option<Vec<PySanadi>>,
    ) -> PyResult<Self> {
        let mut builder = Dhatu::builder().aupadeshika(&aupadeshika).gana(gana.into());
        if let Some(a) = antargana {
            builder = builder.antargana(a.into());
        }
        if let Some(ps) = prefixes {
            builder = builder.prefixes(&ps);
        }
        if let Some(ss) = sanadi {
            let sanadis: Vec<Sanadi> = ss.iter().map(|s| (*s).into()).collect();
            builder = builder.sanadi(&sanadis);
        }

        let dhatu = match builder.build() {
            Ok(dhatu) => dhatu,
            Err(_) => {
                return Err(PyValueError::new_err(format!(
                    "{aupadeshika} must be an SLP1 string."
                )))
            }
        };
        Ok(PyDhatu(dhatu))
    }

    /// Creates a new namadhatu with its *sanadi pratyaya*.
    ///
    /// If `nama_sanadi` is `None`, the program will try finding a sanadi match by appling the
    /// rules in pada 3.1 of the Ashtadhyayi. If no match is found, the prakriya will abort.
    #[staticmethod]
    #[pyo3(signature = (pratipadika, *, nama_sanadi=None))]
    pub fn nama(pratipadika: PyPratipadika, nama_sanadi: Option<PySanadi>) -> Self {
        PyDhatu(Dhatu::nama(
            pratipadika.as_ref().clone(),
            nama_sanadi.map(|s| s.into()),
        ))
    }

    /// Shorthand for modifying an existing dhatu with new prefixes.
    pub fn with_prefixes(&self, prefixes: Vec<String>) -> Self {
        self.0.clone().with_prefixes(&prefixes).into()
    }

    /// Shorthand for modifying an existing dhatu with new sanadis.
    pub fn with_sanadi(&self, sanadi: Vec<PySanadi>) -> Self {
        let sanadi: Vec<Sanadi> = sanadi.iter().map(|x| (*x).into()).collect();
        self.0.clone().with_sanadi(&sanadi).into()
    }

    pub fn __repr__(&self) -> String {
        let mut args = String::new();
        args.push_str(&format!("aupadeshika='{}'", self.aupadeshika()));

        if let Some(g) = self.gana() {
            args.push_str(&format!(", gana={}", g.__repr__()));
        }

        if let Some(a) = self.antargana() {
            args.push_str(&format!(", antargana={}", a.__repr__()));
        }

        if !self.prefixes().is_empty() {
            args.push_str(", prefixes=[");
            let mut pushed = false;
            for p in self.prefixes() {
                if pushed {
                    args.push_str(", ");
                }
                args.push_str(&format!("'{}'", p));
                pushed = true;
            }
            args.push(']');
        }

        if !self.sanadi().is_empty() {
            args.push_str(", sanadi=[");
            let mut pushed = false;
            for s in self.sanadi() {
                if pushed {
                    args.push_str(", ");
                }
                args.push_str(&s.__repr__());
                pushed = true;
            }
            args.push(']');
        }

        format!("Dhatu({})", args)
    }

    /// The aupadeshika form of this dhatu.
    #[getter]
    pub fn aupadeshika(&self) -> String {
        match self.0.aupadeshika() {
            Some(s) => s.to_string(),
            None => String::new(),
        }
    }

    /// The gana that this dhatu belongs to.
    #[getter]
    pub fn gana(&self) -> Option<PyGana> {
        self.0.gana().map(|g| g.into())
    }

    /// The antargana that this dhatu belongs to.
    #[getter]
    pub fn antargana(&self) -> Option<PyAntargana> {
        self.0.antargana().map(|g| g.into())
    }

    /// The prefixes that this dhatu uses.
    #[getter]
    pub fn prefixes(&self) -> Vec<String> {
        self.0.prefixes().to_vec()
    }

    /// The sanadi pratyayas that this dhatu uses.
    #[getter]
    pub fn sanadi(&self) -> Vec<PySanadi> {
        self.0.sanadi().iter().map(|x| (*x).into()).collect()
    }

    #[getter]
    pub fn anubandhas(&self) -> Vec<PyAnubandha> {
        self.0.anubandhas().iter().map(|x| (*x).into()).collect()
    }
}

impl PyDhatu {
    pub fn as_ref(&self) -> &Dhatu {
        &self.0
    }
}

impl From<Dhatu> for PyDhatu {
    fn from(val: Dhatu) -> Self {
        Self(val)
    }
}

impl From<&Dhatu> for PyDhatu {
    fn from(val: &Dhatu) -> Self {
        Self(val.clone())
    }
}

impl From<PyDhatu> for Dhatu {
    fn from(val: PyDhatu) -> Self {
        val.0
    }
}

/// A nominal stem.
#[pyclass(name = "Pratipadika", module = "prakriya", eq, ord)]
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PyPratipadika {
    pratipadika: Pratipadika,
    pub(crate) text: String,
}

impl PyPratipadika {
    pub fn as_ref(&self) -> &Pratipadika {
        &self.pratipadika
    }
}

// Wrapper to accept either BaseKrt or Unadi.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, FromPyObject)]
pub enum PyKrtOrUnadi {
    Krt(PyKrt),
    Unadi(PyUnadi),
}

impl From<PyKrt> for PyKrtOrUnadi {
    fn from(val: PyKrt) -> Self {
        PyKrtOrUnadi::Krt(val)
    }
}

#[pymethods]
impl PyPratipadika {
    pub fn __repr__(&self) -> String {
        match &self.pratipadika {
            Pratipadika::Basic(_) => {
                if self.pratipadika.is_avyaya() {
                    format!("Pratipadika(text='{}', is_avyaya=True)", self.text)
                } else if self.pratipadika.is_nyap() {
                    format!("Pratipadika(text='{}', is_nyap=True)", self.text)
                } else {
                    format!("Pratipadika(text='{}')", self.text)
                }
            }
            _ => "Pratipadika(...)".to_string(),
        }
    }

    /// Create a new pratipadika that is a simple base.
    ///
    /// `text` should be an SLP1 string.
    #[staticmethod]
    #[pyo3(signature = (text, is_avyaya=false))]
    pub fn basic(text: String, is_avyaya: bool) -> PyResult<Self> {
        let safe = match Slp1String::from(text.clone()) {
            Ok(s) => s,
            Err(_) => {
                return Err(PyValueError::new_err(format!(
                    "{text} must be an SLP1 string."
                )))
            }
        };
        Ok(Self {
            pratipadika: if is_avyaya {
                Pratipadika::avyaya(safe)
            } else {
                Pratipadika::basic(safe)
            },
            text,
        })
    }

    /// Create a new pratipadika that is treated as ending in a nyAp-pratyaya.
    ///
    /// `text` should be an SLP1 string.
    #[staticmethod]
    #[pyo3(signature = (text))]
    pub fn nyap(text: String) -> PyResult<Self> {
        let safe = match Slp1String::from(text.clone()) {
            Ok(s) => s,
            Err(_) => {
                return Err(PyValueError::new_err(format!(
                    "{text} must be an SLP1 string."
                )))
            }
        };
        Ok(Self {
            pratipadika: Pratipadika::nyap(safe),
            text,
        })
    }

    /// Create a new pratipadika that is a krdanta.
    #[staticmethod]
    #[pyo3(signature = (dhatu, krt, prayoga=PyPrayoga::Kartari, lakara=PyLakara::Lat, upapada=None,))]
    pub fn krdanta(
        dhatu: PyDhatu,
        krt: PyKrtOrUnadi,
        prayoga: Option<PyPrayoga>,
        lakara: Option<PyLakara>,
        upapada: Option<String>,
    ) -> PyResult<Self> {
        let krt = match krt {
            PyKrtOrUnadi::Krt(k) => RustKrt::Base(k.into()),
            PyKrtOrUnadi::Unadi(unadi) => RustKrt::Unadi(unadi.into()),
        };
        let mut builder = Krdanta::builder().dhatu(dhatu.into()).krt(krt);
        if let Some(prayoga) = prayoga {
            builder = builder.prayoga(prayoga.into());
        }
        if let Some(lakara) = lakara {
            builder = builder.lakara(lakara.into());
        }
        if let Some(upapada) = upapada {
            let s = match Slp1String::from(upapada.clone()) {
                Ok(s) => s,
                Err(_) => {
                    return Err(PyValueError::new_err(format!(
                        "{upapada} must be an SLP1 string."
                    )))
                }
            };
            let sub = Subanta::new(
                Pratipadika::basic(s),
                Linga::Pum,
                Vibhakti::Prathama,
                Vacana::Eka,
            );
            builder = builder.upapada(sub);
        }
        let krdanta = builder.build().expect("Missing required field");
        Ok(Self {
            pratipadika: Pratipadika::Krdanta(krdanta.into()),
            text: "".to_string(),
        })
    }

    /// Create a new pratipadika that is a stryanta, i.e. `pratipadika` with its
    /// *strI-pratyaya*.
    #[staticmethod]
    pub fn stryanta(pratipadika: PyPratipadika) -> Self {
        let stryanta = Stryanta::new(pratipadika.pratipadika);
        Self {
            pratipadika: Pratipadika::Stryanta(stryanta.into()),
            text: "".to_string(),
        }
    }

    /// Create a new pratipadika that is a taddhitanta.
    #[staticmethod]
    #[pyo3(signature = (pratipadika, taddhita))]
    pub fn taddhitanta(pratipadika: PyPratipadika, taddhita: PyTaddhita) -> Self {
        let taddhitanta = Taddhitanta::new(pratipadika.pratipadika, taddhita.into());
        Self {
            pratipadika: Pratipadika::Taddhitanta(taddhitanta.into()),
            text: "".to_string(),
        }
    }

    /// The text of this stem.
    #[getter]
    pub fn text(&self) -> Option<String> {
        match &self.pratipadika {
            Pratipadika::Basic(_) => Some(self.text.clone()),
            _ => None,
        }
    }

    /// Whether or not this pratipadika represents an *avyaya*.
    #[getter]
    pub fn is_avyaya(&self) -> bool {
        self.pratipadika.is_avyaya()
    }

    /// Whether or not this pratipadika should be treated as a *nyAp-anta*.
    #[getter]
    pub fn is_nyap(&self) -> bool {
        self.pratipadika.is_nyap()
    }
}

impl From<Pratipadika> for PyPratipadika {
    fn from(val: Pratipadika) -> PyPratipadika {
        let text = match val {
            Pratipadika::Basic(ref b) => b.text().to_string(),
            _ => String::new(),
        };
        PyPratipadika {
            pratipadika: val,
            text,
        }
    }
}

/// A Sanskrit pada.
///
/// Notes for `Pada.Tinanta`:
///
/// - If `skip_at_agama` is ``True`` and the `lakara` is `Lun`, `Lan`, or `Lrn`,
///   then the derivation will not add the *aṭ*/*āṭ* *āgama* to the verb. This
///   is to derive forms like *gamat*, *karot*, etc.
#[pyclass(name = "Pada", module = "prakriya", eq, ord)]
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PyPada {
    #[pyo3(constructor = (pratipadika, linga, vibhakti, vacana, *))]
    Subanta {
        pratipadika: PyPratipadika,
        linga: Option<PyLinga>,
        vibhakti: Option<PyVibhakti>,
        vacana: Option<PyVacana>,
    },

    #[pyo3(constructor = (dhatu, prayoga, lakara, purusha, vacana, *, dhatu_pada = None, skip_at_agama = false))]
    Tinanta {
        dhatu: PyDhatu,
        prayoga: PyPrayoga,
        lakara: PyLakara,
        purusha: PyPurusha,
        vacana: PyVacana,
        dhatu_pada: Option<PyDhatuPada>,
        skip_at_agama: bool,
    },
}

#[pymethods]
impl PyPada {
    #[staticmethod]
    pub fn make_avyaya(pratipadika: PyPratipadika) -> Self {
        Self::Subanta {
            pratipadika: pratipadika.clone(),
            linga: None,
            vibhakti: None,
            vacana: None,
        }
    }
}

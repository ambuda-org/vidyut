use crate::args::{Anubandha, DhatuPada, Purusha, Vacana, Vibhakti};
use crate::core::errors::Error;
use crate::it_samjna;

// Requirements:
// - has `impl<$Enum> for Term`
macro_rules! public_morph {
    ($Enum:ident, { $( $variant:ident => $str:literal ),* $(,)? }) => {
        impl $Enum {
            /// Returns this enum as a string vaalue.
            pub fn as_str(&self) -> &'static str {
                self.aupadeshika()
            }

            #[doc = "Iterates over all values of "]
            #[doc = stringify!($Enum)]
            #[doc = " in order."]
            pub fn iter() -> impl Iterator<Item = $Enum> {
                // In Rust, `const` items are created at compile time.
                const ITEMS: &[$Enum] = &[
                    $(
                        $Enum::$variant,
                    )*
                ];
                ITEMS.iter().copied()
            }

            /// Returns the *aupadeśika* form of this term.
            pub fn aupadeshika(&self) -> &'static str {
                match self {
                    $(
                        $Enum::$variant => $str,
                    )*
                }
            }

            /// Returns the *dr̥śya* form of this term.
            pub fn drshya(self) -> &'static str {
                let term = self.into();
                let (start, end) = it_samjna::drshya_for_term(&term);
                let slice = &self.as_str()[start..end];
                slice
            }

            /// Returns the anubandhas used by this term.
            pub fn anubandhas(self) -> Vec<Anubandha> {
                it_samjna::anubandhas_for_term(self.into())
            }
        }

        impl std::str::FromStr for $Enum {
            type Err = $crate::core::errors::Error;

            fn from_str(value: &str) -> $crate::core::errors::Result<Self> {
                let ret = match value {
                    $(
                        $str => $Enum::$variant,
                    )*
                    _ => return Err(Error::enum_parse_error(value))
                };
                Ok(ret)
            }
        }
    }
}

macro_rules! internal_term {
    ($Enum:ident, { $( $variant:ident => $str:literal ),* $(,)? }) => {
        #[allow(non_camel_case_types)]
        #[allow(clippy::upper_case_acronyms)]
        #[allow(unused)]
        #[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
        pub enum $Enum {
            $(
                $variant,
            )*
        }

        #[allow(unused)]
        impl $Enum {
            /// Returns this enum as a string vaalue.
            pub fn as_str(&self) -> &'static str {
                self.aupadeshika()
            }

            /// Iterates over all values of this enum in order.
            #[allow(dead_code)]
            pub fn iter() -> impl Iterator<Item = $Enum> {
                // In Rust, `const` items are created at compile time.
                const ITEMS: &[$Enum] = &[
                    $(
                        $Enum::$variant,
                    )*
                ];
                ITEMS.iter().copied()
            }

            /// Returns the aupadeshika form of this term.
            pub fn aupadeshika(&self) -> &'static str {
                match self {
                    $(
                        $Enum::$variant => $str,
                    )*
                }
            }
        }

        impl std::str::FromStr for $Enum {
            type Err = $crate::core::errors::Error;

            fn from_str(value: &str) -> $crate::core::errors::Result<Self> {
                let ret = match value {
                    $(
                        $str => $Enum::$variant,
                    )*
                    _ => return Err(Error::enum_parse_error(value))
                };
                Ok(ret)
            }
        }
    }
}

macro_rules! internal_term_non_unique {
    ($Enum:ident, { $( $variant:ident => $str:literal ),* $(,)? }) => {
        #[allow(non_camel_case_types)]
        #[allow(unused)]
        #[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
        pub enum $Enum {
            $(
                $variant,
            )*
        }

        #[allow(unused)]
        impl $Enum {
            pub fn as_str(&self) -> &'static str {
                self.aupadeshika()
            }

            /// Iterates over all values of this enum in order.
            #[allow(dead_code)]
            pub fn iter() -> impl Iterator<Item = $Enum> {
                // In Rust, `const` items are created at compile time.
                const ITEMS: &[$Enum] = &[
                    $(
                        $Enum::$variant,
                    )*
                ];
                ITEMS.iter().copied()
            }

            pub fn aupadeshika(&self) -> &'static str {
                match self {
                    $(
                        $Enum::$variant => $str,
                    )*
                }
            }
        }
    }
}

/// Creates a feminine stem.
///
/// For details, see the rules in section 4.1 of the Ashtadhyayi.
#[allow(non_camel_case_types)]
#[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub enum Stri {
    /// *-ā* (4.1.74)
    cAp,
    /// *-ā* (4.1.4)
    wAp,
    /// *-ā* (4.1.13)
    qAp,
    /// *-ī* (4.1.73)
    NIn,
    /// *-ī* (4.1.5)
    NIp,
    /// *-ī* (4.1.25, 4.1.40)
    NIz,
    /// *-ū* (4.1.66)
    UN,
}

public_morph!(Stri, {
    cAp => "cAp",
    wAp => "wAp",
    qAp => "qAp",
    NIn => "NIn",
    NIp => "NIp",
    NIz => "NIz",
    UN => "UN",
});

/// A suffix inserted between a dhatu and a tin-pratyaya.
///
/// For details, see the rules in section 3.1 of the Ashtadhyayi.
#[allow(non_camel_case_types)]
#[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub enum Vikarana {
    /// *luṅ-vikaraṇa* (3.1.52)
    aN,
    /// *sārvadhātuka-vikaraṇa* (3.1.79 - 3.1.80)
    u,
    /// *luṅ-vikaraṇa* (3.1.45)
    ksa,
    /// *luṅ-vikaraṇa* (3.1.48)
    caN,
    /// *luṅ-vikaraṇa* (3.1.60, ...)
    ciR,
    /// *luṅ-vikaraṇa* (3.1.43)
    cli,
    /// *luṭ-vikaraṇa* (3.1.33)
    tAsi,
    /// *sārvadhātuka-vikaraṇa* (3.1.67)
    yak,
    /// *sārvadhātuka-vikaraṇa* (3.1.77)
    Sa,
    /// *sārvadhātuka-vikaraṇa* (3.1.68)
    Sap,
    /// *sārvadhātuka-vikaraṇa* (3.1.78)
    Snam,
    /// *sārvadhātuka-vikaraṇa* (3.1.81 - 3.1.82)
    SnA,
    /// *sārvadhātuka-vikaraṇa* (3.1.73 - 3.1.76)
    Snu,
    /// *sārvadhātuka-vikaraṇa* (3.1.69 - 3.1.72)
    Syan,
    /// *luṅ-vikaraṇa* (3.1.44)
    sic,
    /// *lṛṭ-vikaraṇa* (3.1.33)
    sya,
    /// *leṭ-vikaraṇa* (3.1.34)
    sip,
}

public_morph!(Vikarana, {
    aN => "aN",
    u => "u",
    ksa => "ksa",
    caN => "caN",
    ciR => "ciR",
    cli => "cli~",
    tAsi => "tAsi~",
    yak => "yak",
    Sa => "Sa",
    Sap => "Sap",
    Snam => "Snam",
    SnA => "SnA",
    Snu => "Snu",
    Syan => "Syan",
    sic => "si~c",
    sya => "sya",
    sip => "si~p",
});

#[allow(non_camel_case_types)]
#[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub enum Aadesha {
    /// anaN adesha
    anaN,
    AnaN,
    iyaN,
    uvaN,
    IS,
    kI,
    A,
}

public_morph!(Aadesha, {
    anaN => "ana~N",
    AnaN => "Ana~N",
    iyaN => "iya~N",
    uvaN => "uva~N",
    IS => "IS",
    kI => "kI",
    A => "A",
});

/// An augment that adds sounds to an existing term.
#[allow(non_camel_case_types)]
#[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub enum Agama {
    /// TODO
    aw,
    /// TODO
    Aw,
    /// TODO
    Anuk,
    /// TODO
    Apuk,
    /// Connecting *-i-* between dhatus and suffixes.
    iw,
    /// TODO
    iruw,
    /// TODO
    Iw,
    /// TODO
    Muk,
    /// TODO
    juk,
    /// TODO
    juw,
    /// TODO
    kuk,
    /// TODO
    wuk,
    /// TODO
    Ruk,
    /// TODO
    Nuw,
    /// TODO
    Ruw,
    /// TODO
    tuk,
    /// TODO
    tuw,
    /// TODO
    Tuk,
    /// TODO
    tiTuk,
    /// TODO
    iTuk,
    /// TODO
    Tuw,
    /// TODO
    duk,
    /// TODO
    Duk,
    /// TODO
    guk,
    /// TODO
    duw,
    /// TODO
    Duw,
    /// TODO
    nIk,
    /// TODO
    nuk,
    /// TODO
    nuw,
    /// TODO
    num,
    /// TODO
    puk,
    /// TODO
    buk,
    /// TODO
    maw,
    /// TODO
    muk,
    /// TODO
    muw,
    /// Inserted for *parasmaipada-liṅ*.
    yAsuw,
    /// TODO
    yAw,
    /// TODO
    yiw,
    /// TODO
    yuk,
    /// TODO
    yuw,
    /// TODO
    rIk,
    /// TODO
    rik,
    /// TODO
    ruk,
    /// TODO
    ruw,
    /// TODO
    luk,
    /// TODO
    vuk,
    /// TODO
    zuk,
    /// TODO
    Suw,
    /// Inserted for *ātmanepada-liṅ*.
    sIyuw,
    /// TODO
    suw,
    /// TODO
    syAw,
    /// TODO
    huk,
}

public_morph!(Agama, {
    aw => "aw",
    Aw => "Aw",
    Anuk => "Anu~k",
    Apuk => "Apu~k",
    iw => "iw",
    iruw => "iru~w",
    Iw => "Iw",
    Muk => "Mu~k",
    juk => "ju~k",
    juw => "ju~w",
    kuk => "ku~k",
    wuk => "wu~k",
    Ruk => "Ru~k",
    Nuw => "Nu~w",
    Ruw => "Ru~w",
    tuk => "tu~k",
    tuw => "tu~w",
    Tuk => "Tu~k",
    tiTuk => "tiTu~k",
    iTuk => "iTu~k",
    Tuw => "Tu~w",
    duk => "du~k",
    Duk => "Du~k",
    guk => "gu~k",
    duw => "du~w",
    Duw => "Du~w",
    nIk => "nIk",
    nuk => "nu~k",
    nuw => "nu~w",
    num => "nu~m",
    puk => "pu~k",
    buk => "bu~k",
    maw => "ma~w",
    muk => "mu~k",
    muw => "mu~w",
    yAsuw => "yAsu~w",
    yAw => "yAw",
    yiw => "yi~w",
    yuk => "yu~k",
    yuw => "yu~w",
    rIk => "rIk",
    rik => "rik",
    ruk => "ru~k",
    ruw => "ru~w",
    luk => "lu~k",
    vuk => "vu~k",
    zuk => "zu~k",
    Suw => "Su~w",
    sIyuw => "sIyu~w",
    suw => "su~w",
    syAw => "syAw",
    huk => "hu~k",
});

internal_term_non_unique!(Sup, {
    su => "su~",
    O => "O",
    jas => "jas",
    am => "am",
    Ow => "Ow",
    Sas => "Sas",
    wA => "wA",
    ByAm3 => "ByAm",
    Bis => "Bis",
    Ne => "Ne",
    ByAm4 => "ByAm",
    Byas4 => "Byas",
    Nasi => "Nasi~",
    ByAm5 => "ByAm",
    Byas5 => "Byas",
    Nas => "Nas",
    os6 => "os",
    Am => "Am",
    Ni => "Ni",
    os7 => "os",
    sup => "sup",
});

internal_term!(Tin, {
    tip => "tip",
    tas => "tas",
    Ji => "Ji",
    sip => "sip",
    Tas => "Tas",
    Ta => "Ta",
    mip => "mip",
    vas => "vas",
    mas => "mas",
    ta => "ta",
    AtAm => "AtAm",
    Ja => "Ja",
    TAs => "TAs",
    ATAm => "ATAm",
    Dvam => "Dvam",
    iw => "iw",
    vahi => "vahi",
    mahiN => "mahiN",
});

internal_term!(Upasarga, {
    pra => "pra",
    parA => "parA",
    apa => "apa",
    sam => "sam",
    anu => "anu",
    ava => "ava",
    nis => "nis",
    nir => "nir",
    dus => "dus",
    dur => "dur",
    vi => "vi",
    AN => "AN",
    ni => "ni",
    aDi => "aDi",
    api => "api",
    ati => "ati",
    su => "su",
    ud => "ud",
    aBi => "aBi",
    prati => "prati",
    pari => "pari",
    upa => "upa",
});

// Dhatus in Aupadeshika avastha. If you add something here
// please validate with data/dhatupatha.tsv file for fidelity
// with correct accent/swara and that accent's position in the string
// "SAsu~" != "SAsu~\\"
internal_term!(Aupadeshika, {
    gAN => "gAN",
    Divi => "Divi~",
    DmA => "DmA\\",
    GrA => "GrA\\",
    SAsu_u => "SAsu~",
    SAsu_a => "SAsu~\\",
    SIN => "SIN",
    asa => "asa~",
    daridrA => "daridrA",
    duza => "du\\za~",
    guhU => "guhU~^",
    hana => "ha\\na~",
    jAgf => "jAgf",
    kfvi => "kfvi~",
    ovijI_u => "o~vijI~",
    ovijI_a => "o~vijI~\\",
    qudAY => "qudA\\Y",
    quDAY => "quDA\\Y",
    qukfY => "qukf\\Y",
    vyaca => "vyaca~",
    Sadx => "Sa\\dx~",
    dAR => "dA\\R",
    dfSir => "df\\Si~r",
    f => "f\\",
    mnA => "mnA\\",
    pA => "pA\\",
    sf => "sf\\",
    zWA => "zWA\\",
    zada => "za\\da~",
    zadx => "za\\dx~",
    hveY => "hve\\Y",
    quvapa => "quva\\pa~^",
    vada_1 => "vada~",
    vaha => "va\\ha~^",
    vasa_1 => "va\\sa~",
    veY => "ve\\Y",
    vyeY => "vye\\Y",
    wuoSvi => "wuo~Svi",
    yaja => "ya\\ja~^",
    Brasja => "Bra\\sja~^",
    graha => "graha~^",
    jyA => "jyA\\",
    ovrascU => "o~vrascU~",
    praCa => "pra\\Ca~",
    vayi => "vaya~\\",
    vaSa => "vaSa~",
    vyaDa => "vya\\Da~",
    dIDIN => "dIDIN",
    vevIN => "vevIN",
    YitvarA => "YitvarA~\\",
    dF => "dF",
    mrada => "mrada~\\",
    praTa_u => "praTa~",
    smf => "smf\\",
    spaSa_u => "spaSa~",
    spaSa_s => "spaSa~^",
    stFY => "stFY",
    aja => "aja~",
    vraja => "vraja~",
    vaca => "va\\ca~",
    Yizvapa => "Yizva\\pa~",
    SAna => "SAna~^",
    baDa_a => "baDa~\\",
    dAna => "dAna~^",
    mAna_a => "mAna~\\",
    hi => "hi\\",
    vancu => "vancu~",
    vida_2 => "vida~",
    opyAyI => "o~pyAyI~\\",
    ada => "a\\da~",
    Gasx => "Ga\\sx~",
});

impl Sup {
    pub fn from_args(vibhakti: Vibhakti, vacana: Vacana) -> Self {
        use Sup::*;
        use Vacana::*;
        use Vibhakti::*;
        match (vibhakti, vacana) {
            (Prathama, Eka) => su,
            (Prathama, Dvi) => O,
            (Prathama, Bahu) => jas,
            (Dvitiya, Eka) => am,
            (Dvitiya, Dvi) => Ow,
            (Dvitiya, Bahu) => Sas,
            (Trtiya, Eka) => wA,
            (Trtiya, Dvi) => ByAm3,
            (Trtiya, Bahu) => Bis,
            (Caturthi, Eka) => Ne,
            (Caturthi, Dvi) => ByAm4,
            (Caturthi, Bahu) => Byas4,
            (Panchami, Eka) => Nasi,
            (Panchami, Dvi) => ByAm5,
            (Panchami, Bahu) => Byas5,
            (Sasthi, Eka) => Nas,
            (Sasthi, Dvi) => os6,
            (Sasthi, Bahu) => Am,
            (Saptami, Eka) => Ni,
            (Saptami, Dvi) => os7,
            (Saptami, Bahu) => sup,
            (Sambodhana, Eka) => su,
            (Sambodhana, Dvi) => O,
            (Sambodhana, Bahu) => jas,
        }
    }
}

macro_rules! tin_rules {
    [ $( ($variant:ident, $pada:ident, $purusha:ident, $vacana:ident ) ),* $(,)? ] => {
        impl Tin {
            pub fn from_args(pada: DhatuPada, purusha: Purusha, vacana: Vacana) -> Self {
                match (pada, purusha, vacana) {
                    $(
                        (DhatuPada::$pada, Purusha::$purusha, Vacana::$vacana) => Tin::$variant,
                    )*
                }
            }

            #[allow(unused)]
            pub fn pada(&self) -> DhatuPada {
                match self {
                    $(
                        Self::$variant => DhatuPada::$pada,
                    )*
                }
            }

            #[allow(unused)]
            pub fn purusha(&self) -> Purusha {
                match self {
                    $(
                        Self::$variant => Purusha::$purusha,
                    )*
                }
            }

            #[allow(unused)]
            pub fn vacana(&self) -> Vacana {
                match self {
                    $(
                        Self::$variant => Vacana::$vacana,
                    )*
                }
            }

        }
    }
}

tin_rules![
    (tip, Parasmaipada, Prathama, Eka),
    (tas, Parasmaipada, Prathama, Dvi),
    (Ji, Parasmaipada, Prathama, Bahu),
    (sip, Parasmaipada, Madhyama, Eka),
    (Tas, Parasmaipada, Madhyama, Dvi),
    (Ta, Parasmaipada, Madhyama, Bahu),
    (mip, Parasmaipada, Uttama, Eka),
    (vas, Parasmaipada, Uttama, Dvi),
    (mas, Parasmaipada, Uttama, Bahu),
    (ta, Atmanepada, Prathama, Eka),
    (AtAm, Atmanepada, Prathama, Dvi),
    (Ja, Atmanepada, Prathama, Bahu),
    (TAs, Atmanepada, Madhyama, Eka),
    (ATAm, Atmanepada, Madhyama, Dvi),
    (Dvam, Atmanepada, Madhyama, Bahu),
    (iw, Atmanepada, Uttama, Eka),
    (vahi, Atmanepada, Uttama, Dvi),
    (mahiN, Atmanepada, Uttama, Bahu),
];

use crate::args::dhatu::Dhatu;
use crate::args::macros::sanskrit_enum;
use crate::args::unadi::Unadi;
use crate::args::{Anubandha, Lakara, Linga, Prayoga, Subanta};
use crate::core::errors::*;
use crate::it_samjna;
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The complete list of ordinary *kṛt pratyaya*s.
///
/// Rust's naming convention is to start enum values with capital letters. However, we allow mixed
/// case explicitly here so that we can name pratyayas more concisely with SLP1. Doing so helps us
/// distinguish between pratyayas like `naN` and `nan`.
#[allow(dead_code, non_camel_case_types)]
#[wasm_bindgen]
#[derive(Copy, Clone, Debug, Hash, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum BaseKrt {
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

sanskrit_enum!(BaseKrt, {
    a => "a",
    aN => "aN",
    ac => "ac",
    aR => "aR",
    atfn => "atf~n",
    aTuc => "aTuc",
    aDyE => "aDyE",
    aDyEn => "aDyEn",
    ani => "ani",
    anIyar => "anIyar",
    ap => "ap",
    ase => "ase",
    asen => "asen",
    Aluc => "Aluc",
    Aru => "Aru",
    ika => "ika",
    ikavaka => "ikavaka",
    iY => "iY",
    itra => "itra",
    in_ => "in",
    ini => "ini~",
    izRuc => "izRuc",
    u => "u",
    ukaY => "ukaY",
    Uka => "Uka",
    cAnaS => "cAnaS",
    ka => "ka",
    kaY => "kaY",
    kaDyE => "kaDyE",
    kaDyEn => "kaDyEn",
    kamul => "kamu~l",
    kasun => "kasu~n",
    kap => "kap",
    kase => "kase",
    kasen => "kasen",
    kAnac => "kAnac",
    ki => "ki",
    kin => "kin",
    kurac => "kurac",
    kelimar => "kelimar",
    kta => "kta",
    ktavatu => "ktavatu~",
    ktic => "ktic",
    ktin => "ktin",
    ktri => "ktri",
    ktvA => "ktvA",
    knu => "knu",
    kmarac => "kmarac",
    kyap => "kyap",
    kru => "kru",
    krukan => "krukan",
    klukan => "klukan",
    kvanip => "kvani~p",
    kvarap => "kvarap",
    kvasu => "kvasu~",
    kvin => "kvi~n",
    kvip => "kvp",
    ksnu => "ksnu",
    Kac => "Kac",
    KaS => "KaS",
    KizRuc => "KizRuc",
    KukaY => "KukaY",
    Kyun => "Kyu~n",
    Kal => "Kal",
    Ga => "Ga",
    GaY => "GaY",
    GinuR => "Ginu~R",
    Gurac => "Gurac",
    Nvanip => "Nvani~p",
    Yyuw => "Yyu~w",
    wa => "wa",
    wak => "wak",
    qa => "qa",
    qara => "qara",
    qu => "qu",
    Ra => "Ra",
    Ramul => "Ramu~l",
    Rini => "Rini~",
    Ryat => "Ryat",
    Ryuw => "Ryu~w",
    Rvi => "Rvi~",
    Rvuc => "Rvu~c",
    Rvul => "Rvu~l",
    taveN => "taveN",
    taven => "taven",
    tavE => "tavE",
    tavya => "tavya",
    tavyat => "tavyat",
    tumun => "tumu~n",
    tfc => "tfc",
    tfn => "tfn",
    tosun => "tosu~n",
    Takan => "Takan",
    naN => "naN",
    najiN => "naji~N",
    nan => "nan",
    ni => "ni",
    manin => "mani~n",
    ya => "ya",
    yat => "yat",
    yuc => "yu~c",
    ra => "ra",
    ru => "ru",
    lyu => "lyu~",
    lyuw => "lyu~w",
    vanip => "vani~p",
    varac => "varac",
    vic => "vi~c",
    viw => "vi~w",
    vuY => "vu~Y",
    vun => "vu~n",
    Sa => "Sa",
    Satf => "Satf~",
    SaDyE => "SaDyE",
    SaDyEn => "SaDyEn",
    SAnac => "SAnac",
    SAnan => "SAnan",
    zAkan => "zAkan",
    zwran => "zwran",
    zvun => "zvu~n",
    se => "se",
    sen => "sen",
    Rac => "Rac",
});

impl BaseKrt {
    /// Returns the *aupadeśika* form of this *pratyaya*.
    pub fn aupadeshika(self) -> &'static str {
        self.as_str()
    }

    /// Returns the *dr̥śya* form of this *pratyaya*.
    pub fn drshya(self) -> &'static str {
        let term = Krt::Base(self).to_term();
        let (start, end) = it_samjna::drshya_for_term(&term);
        let slice = &self.as_str()[start..end];

        if slice == "yu~" {
            "ana"
        } else if slice == "vu~" {
            "aka"
        } else if slice == "wra" {
            "tra"
        } else if slice == "v" {
            ""
        } else {
            slice
        }
    }

    /// Returns the anubandhas used by this *pratyaya*.
    pub fn anubandhas(self) -> Vec<Anubandha> {
        let term = Krt::Base(self).to_term();
        it_samjna::anubandhas_for_term(term)
    }

    /// Returns all of the lingas associated with this *pratyaya*.
    ///
    /// This method returns `&[]` for avyayas and for pratyayas we have not yet supported.
    pub fn lingas(self) -> &'static [Linga] {
        const ALL: &[Linga] = &[Linga::Pum, Linga::Stri, Linga::Napumsaka];
        const STRI: &[Linga] = &[Linga::Stri];

        use BaseKrt::*;
        match self {
            kta | tavyat | tavya | anIyar | yat | Satf | SAnac | kvasu | Rvul | tfc => ALL,
            ktin | Rvuc | ani | yuc | aN | a | Sa | Rac => STRI,
            _ => &[],
        }
    }

    /// Returns the lingas in which a word with this *pratyaya* is shown as a subanta.
    ///
    /// This differs from `lingas`, which is empty for a *pratyaya* that is not yet supported. A
    /// word with a *pratyaya* that makes *avyaya*s has none.
    ///
    /// - A word with `ktin` is feminine (3.3.94, *striyAM ktin*), and so are the words of the
    ///   other pratyayas that `lingas` lists as feminine only.
    /// - A word with `lyuw` is neuter (3.3.115, *lyuw ca* with *napuMsake*).
    /// - Any other *pratyaya* makes words that serve as adjectives (an agent, an instrument or a
    ///   participle), so every linga is allowed. This is our own reading: the sutras give no
    ///   linga for them.
    ///
    /// ```
    /// use vidyut_prakriya::args::{BaseKrt, Linga};
    /// assert_eq!(BaseKrt::ktin.krdanta_lingas(), &[Linga::Stri]);
    /// assert_eq!(BaseKrt::lyuw.krdanta_lingas(), &[Linga::Napumsaka]);
    /// assert!(BaseKrt::ktvA.krdanta_lingas().is_empty());
    /// assert_eq!(BaseKrt::ac.krdanta_lingas().len(), 3);
    /// ```
    pub fn krdanta_lingas(self) -> &'static [Linga] {
        const ALL: &[Linga] = &[Linga::Pum, Linga::Stri, Linga::Napumsaka];
        const NAPUMSAKA: &[Linga] = &[Linga::Napumsaka];

        if self.is_avyaya() {
            &[]
        } else if self == BaseKrt::lyuw {
            NAPUMSAKA
        } else if self.lingas() == [Linga::Stri] {
            self.lingas()
        } else {
            ALL
        }
    }

    /// Returns whether this krt pratyaya creates an *avyaya*.
    ///
    /// This is a convenience function for programs that generate Sanskrit words. If a *krt
    /// pratyaya* creates *avyaya*s, then we don't need to try creating subantas for various
    /// combinations of vibhakti and vacana.
    pub fn is_avyaya(self) -> bool {
        use BaseKrt::*;
        matches!(
            self,
            tumun
                | Ramul
                | se
                | sen
                | ase
                | asen
                | kamul
                | kase
                | kasen
                | aDyE
                | aDyEn
                | kaDyE
                | kaDyEn
                | SaDyE
                | SaDyEn
                | tavE
                | taveN
                | taven
                | ktvA
                | tosun
                | kasun
        )
    }

    /// Returns whether this krt pratyaya is used only in Vedic compositions:
    ///
    /// ```
    /// use vidyut_prakriya::args::BaseKrt;
    /// assert!(BaseKrt::kAnac.is_chandasa());
    /// assert!(BaseKrt::kasun.is_chandasa());
    /// ```
    ///
    /// This method returns `false` if the *pratyaya* also appears in regular Sanskrit:
    ///
    /// ```
    /// # use vidyut_prakriya::args::BaseKrt;
    /// assert_eq!(BaseKrt::kvasu.is_chandasa(), false);
    /// ```
    pub fn is_chandasa(&self) -> bool {
        use BaseKrt::*;
        matches!(
            self,
            tosun
                | kasun
                | kAnac
                | se
                | sen
                | ase
                | asen
                | aDyE
                | aDyEn
                | kaDyE
                | kaDyEn
                | SaDyE
                | SaDyEn
                | tavE
                | taveN
                | taven
        )
    }

    /// Returns whether this krt pratyaya is a near-duplicate of another.
    ///
    /// Specifically, two pratyayas are near duplicates if they always produce the same results,
    /// with the exception af accent.
    pub fn is_duplicate(self) -> bool {
        use BaseKrt::*;
        matches!(
            self,
            tavyat       // tavya
                | sen    // se
                | asen   // ase
                | kasen  // kase
                | aDyEn  // aDyE
                | kaDyEn // kaDyE
                | SaDyEn // SaDyE
        )
    }
}

/// Models a *kṛt pratyaya*.
#[derive(Copy, Clone, Debug, Hash, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Krt {
    /// An ordinary *kṛt pratyaya* as declared in the Ashtadhyayi.
    Base(BaseKrt),
    /// An *uṇādi pratyaya* as declared in the Unadipatha.
    Unadi(Unadi),
}

impl From<BaseKrt> for Krt {
    fn from(base: BaseKrt) -> Krt {
        Krt::Base(base)
    }
}

impl From<Unadi> for Krt {
    fn from(unadi: Unadi) -> Krt {
        Krt::Unadi(unadi)
    }
}

impl Krt {
    /// Returns whether the krt pratyaya is called *ārdhadhātuka*.
    ///
    /// We must track this explicitly so that we can "look ahead" and potentially add `-Aya` or
    /// other *pratyaya*s for certain *dhātu*s. For details, see the implementation of rules 3.1.28
    /// - 3.1.31.
    pub fn is_ardhadhatuka(self) -> bool {
        use BaseKrt::*;
        match self {
            Krt::Base(k) => !matches!(k, Sa | Satf | SAnac | SAnan | cAnaS | KaS),
            Krt::Unadi(_) => true,
        }
    }

    /// Returns the lingas in which a word with this *pratyaya* is shown as a subanta. See
    /// `BaseKrt::krdanta_lingas`. An *uṇādi pratyaya* has none: we do not know its linga.
    pub fn krdanta_lingas(self) -> &'static [Linga] {
        match self {
            Krt::Base(b) => b.krdanta_lingas(),
            Krt::Unadi(_) => &[],
        }
    }

    /// Returns whether this krt pratyaya creates an *avyaya*.
    ///
    /// This is a convenience function for programs that generate Sanskrit words. If a *krt
    /// pratyaya* creates *avyaya*s, then we don't need to try creating subantas for various
    /// combinations of vibhakti and vacana.
    pub fn is_avyaya(self) -> bool {
        match self {
            Krt::Base(b) => b.is_avyaya(),
            _ => false,
        }
    }

    /// Returns whether this krt pratyaya is used only in Vedic compositions:
    ///
    /// ```
    /// use vidyut_prakriya::args::{Krt, BaseKrt};
    /// assert!(Krt::Base(BaseKrt::kAnac).is_chandasa());
    /// ```
    ///
    /// This method returns `false` if the *pratyaya* also appears in regular Sanskrit:
    ///
    /// ```
    /// use vidyut_prakriya::args::{Krt, BaseKrt};
    /// assert_eq!(Krt::Base(BaseKrt::kvasu).is_chandasa(), false);
    /// ```
    pub fn is_chandasa(&self) -> bool {
        match self {
            Krt::Base(b) => b.is_chandasa(),
            Krt::Unadi(_) => false,
        }
    }

    /// Returns a simple human-readable string that represents this enum's value:
    ///
    /// This mapping is not reversible. This is because some pratyayas are in both `Base` and
    /// `Unadi`.
    pub fn as_str(self) -> &'static str {
        self.aupadeshika()
    }

    /// Returns the *aupadesika* form of this pratyaya.
    pub fn aupadeshika(self) -> &'static str {
        match self {
            Krt::Base(b) => b.aupadeshika(),
            Krt::Unadi(unadi) => unadi.aupadeshika(),
        }
    }
}

/// Models the meaning of a *kṛt pratyaya*.
///
/// *kṛt*s are often available only in specific senses. A given *kṛt* might be allowed in one sense
/// but blocked in another.
#[derive(Copy, Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum KrtArtha {
    /// Having a habit, nature, or skill. (3.2.134)
    TacchilaTaddharmaTatsadhukara,
    /// Existence. (3.3.18)
    Bhava,
    /// Solidity. (3.3.77)
    Murti,
    /// Location. (3.3.78)
    Desha,
    /// Designation. (3.3.118)
    Samjna,
    /// Craft: a craftsman's work. (3.1.145)
    Shilpa,
    /// Agent. (3.4.67)
    Karta,
    /// Instrument. (3.3.117)
    Karana,
}

impl KrtArtha {
    /// Iterates over all values of this enum in order.
    ///
    /// Keep this list in sync with the variants above.
    pub fn iter() -> impl Iterator<Item = KrtArtha> {
        const ITEMS: &[KrtArtha] = &[
            KrtArtha::TacchilaTaddharmaTatsadhukara,
            KrtArtha::Bhava,
            KrtArtha::Murti,
            KrtArtha::Desha,
            KrtArtha::Samjna,
            KrtArtha::Shilpa,
            KrtArtha::Karta,
            KrtArtha::Karana,
        ];
        ITEMS.iter().copied()
    }
}

/// The information required to derive a *kṛdanta*.
#[derive(Clone, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Krdanta {
    /// The dhatu to which we will add our krt-pratyaya.
    dhatu: Dhatu,
    /// The krt-pratyaya to use.
    krt: Krt,
    /// Whether this krdanta must follow a specific `KrtArtha` condition.
    artha: Option<KrtArtha>,
    /// Whether this krdanta must replace a specific lakara. If unset, default to `Lat`.
    ///
    /// (`Satf` and `SAnac` only. This field is ignored for all other values.)
    lakara: Option<Lakara>,
    /// Whether this krdanta must use a specific prayoga. If unset, default to `Kartari`.
    ///
    /// (`Satf` and `SAnac` only. This field is ignored for all other values.)
    prayoga: Option<Prayoga>,
    /// Whether this krdanta is allowed only with a specific *upapada*.
    upapada: Option<Subanta>,
    /// Whether the derived krdanta must have exactly the specified value.
    require: Option<String>,
}

impl Krdanta {
    /// Defines a simple `Krdanta`.
    ///
    /// For more options, use `Krdanta::builder()` instead.
    pub fn new(dhatu: Dhatu, krt: impl Into<Krt>) -> Self {
        Self {
            dhatu,
            krt: krt.into(),
            artha: None,
            lakara: None,
            prayoga: None,
            upapada: None,
            require: None,
        }
    }

    /// Returns a new builder for this struct.
    pub fn builder() -> KrdantaBuilder {
        KrdantaBuilder::default()
    }

    /// The dhatu to use in the derivation.
    pub fn dhatu(&self) -> &Dhatu {
        &self.dhatu
    }

    /// The krt-pratyaya to use in the derivation.
    pub fn krt(&self) -> Krt {
        self.krt
    }

    /// The lakara that this krt-pratyaya will replace.
    pub fn lakara(&self) -> Option<Lakara> {
        use BaseKrt::*;
        use Lakara::*;

        if let Krt::Base(krt) = self.krt {
            match krt {
                Satf | SAnac => match self.lakara {
                    Some(Lat) | Some(Lrt) => self.lakara,
                    _ => Some(Lat),
                },
                kAnac | kvasu => Some(Lit),
                _ => None,
            }
        } else {
            None
        }
    }

    /// The prayoga that this krt-pratyaya should use.
    pub fn prayoga(&self) -> Option<Prayoga> {
        self.prayoga
    }

    /// The upapada that conditions the krt pratyaya.
    pub fn upapada(&self) -> Option<&Subanta> {
        self.upapada.as_ref()
    }

    /// The artha condition to use in the derivation. If not set, any artha is allowed.
    pub fn artha(&self) -> Option<KrtArtha> {
        self.artha
    }

    /// The value that the krdanta must match, if defined.
    pub fn require(&self) -> Option<&String> {
        self.require.as_ref()
    }

    /// Sets the prayoga to use with this krdanta.
    pub fn with_prayoga(mut self, prayoga: Prayoga) -> Self {
        self.prayoga = Some(prayoga);
        self
    }

    /// Sets the lakara to use with this krdanta.
    pub fn with_lakara(mut self, lakara: Lakara) -> Self {
        self.lakara = Some(lakara);
        self
    }

    /// Sets the required value for this krdanta.
    pub fn with_require(mut self, s: impl AsRef<str>) -> Self {
        self.require = Some(s.as_ref().to_string());
        self
    }
}

/// Convenience struct for building a `KrdantaArgs` object.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct KrdantaBuilder {
    dhatu: Option<Dhatu>,
    krt: Option<Krt>,
    upapada: Option<Subanta>,
    artha: Option<KrtArtha>,
    lakara: Option<Lakara>,
    prayoga: Option<Prayoga>,
    require: Option<String>,
}

impl KrdantaBuilder {
    /// Sets the krt-pratyaya to use in the derivation.
    pub fn dhatu(mut self, dhatu: Dhatu) -> Self {
        self.dhatu = Some(dhatu);
        self
    }

    /// Sets the krt-pratyaya to use in the derivation.
    pub fn krt(mut self, val: impl Into<Krt>) -> Self {
        self.krt = Some(val.into());
        self
    }

    /// Sets the upapada to use in the derivation.
    pub fn upapada(mut self, upapada: Subanta) -> Self {
        self.upapada = Some(upapada);
        self
    }

    /// Sets the upapada to use in the derivation.
    pub fn artha(mut self, artha: KrtArtha) -> Self {
        self.artha = Some(artha);
        self
    }

    /// Sets the lakara to use in the derivation.
    ///
    /// This field is used only for the pratyayas Satf and SAnac, which replace a specific lakara.
    /// If `lakara` is left unspecified, the program defaults to `Lakara::Lat`.
    pub fn lakara(mut self, lakara: Lakara) -> Self {
        self.lakara = Some(lakara);
        self
    }

    /// Sets the prayoga to use in the derivation.
    ///
    /// This field is used only for the pratyayas Satf and SAnac, which require a specific prayoga.
    /// If `prayoga` is left unspecified, the program defaults to `Prayoga::Kartari`.
    pub fn prayoga(mut self, prayoga: Prayoga) -> Self {
        self.prayoga = Some(prayoga);
        self
    }

    /// Sets the value that the krdanta must have.
    pub fn require(mut self, text: impl AsRef<str>) -> Self {
        self.require = Some(text.as_ref().to_string());
        self
    }

    /// Converts the arguments in this builder into a `TinantaArgs` struct.
    ///
    /// `build()` will fail if any args are missing.
    pub fn build(&self) -> Result<Krdanta> {
        Ok(Krdanta {
            dhatu: match &self.dhatu {
                Some(x) => x.clone(),
                _ => return Err(Error::missing_required_field("dhatu")),
            },
            krt: match self.krt {
                Some(x) => x,
                _ => return Err(Error::missing_required_field("krt")),
            },
            upapada: self.upapada.as_ref().cloned(),
            lakara: self.lakara,
            prayoga: self.prayoga,
            artha: self.artha,
            require: self.require.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drshya() {
        // Test that nothing panics.
        for krt in BaseKrt::iter() {
            println!("{}", krt.drshya());
        }

        assert_eq!(BaseKrt::GaY.drshya(), "a");
        assert_eq!(BaseKrt::kasun.drshya(), "as");
        assert_eq!(BaseKrt::Rvul.drshya(), "aka");
        assert_eq!(BaseKrt::lyuw.drshya(), "ana");
        assert_eq!(BaseKrt::kvip.drshya(), "");
    }

    #[test]
    fn krdanta_lingas() {
        use Linga::*;
        let all = [Pum, Stri, Napumsaka];

        // Fixed by a sutra.
        assert_eq!(BaseKrt::ktin.krdanta_lingas(), [Stri]); // 3.3.94
        assert_eq!(BaseKrt::lyuw.krdanta_lingas(), [Napumsaka]); // 3.3.115

        // Words that serve as adjectives.
        for krt in [
            BaseKrt::ac,
            BaseKrt::kta,
            BaseKrt::tfc,
            BaseKrt::Satf,
            BaseKrt::tavya,
        ] {
            assert_eq!(krt.krdanta_lingas(), all, "{krt:?}");
        }

        // An avyaya, and a pratyaya of an unknown linga, have none.
        assert!(Krt::from(BaseKrt::ktvA).krdanta_lingas().is_empty());
        assert!(Krt::from(Unadi::Ru).krdanta_lingas().is_empty());
        assert_eq!(Krt::from(BaseKrt::ktin).krdanta_lingas(), [Stri]);
    }

    #[test]
    fn krdanta_lingas_of_avyayas_are_empty_and_others_are_not() {
        for krt in BaseKrt::iter() {
            assert_eq!(krt.krdanta_lingas().is_empty(), krt.is_avyaya(), "{krt:?}");
        }
    }

    #[test]
    fn anubandhas() {
        // Test that nothing panics.
        for krt in BaseKrt::iter() {
            let _anubandhas = krt.anubandhas();
        }

        // A few examples.
        use Anubandha as A;
        assert_eq!(BaseKrt::GaY.anubandhas(), vec![A::Git, A::Yit]);
        assert_eq!(BaseKrt::kasun.anubandhas(), vec![A::kit, A::udit, A::nit]);

        // TODO: include udit?
        assert_eq!(BaseKrt::Rvul.anubandhas(), vec![A::Rit, A::lit]);
    }
}

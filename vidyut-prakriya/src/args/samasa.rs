use crate::args::Linga;
use crate::args::Pratipadika;
use crate::args::Subanta;
use crate::args::Vibhakti;
use crate::core::errors::Error;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A *samāsa* type.
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SamasaType {
    /// 2.1.5
    Avyayibhava,
    /// 2.1.22
    Tatpurusha,
    /// 1.2.42
    Karmadharaya,
    /// 2.1.52
    Dvigu,
    /// 2.2.1
    Ekadeshin,
    /// 2.2.23
    Bahuvrihi,
    /// 2.1.4 A samasa of no other type: the padas are only joined by sandhi (`na` + `eka` gives
    /// `nEka`).
    Kevala,
    /// 2.2.29
    Dvandva,
    /// 2.2.29 (not defined explicitly)
    SamaharaDvandva,
    /// 2.1.51 and 2.1.52, with 2.4.1 and 2.4.17. A dvigu in the sense of a group (*samāhāra*) is
    /// singular and neuter.
    SamaharaDvigu,
}

/// One level of the *vigraha-vākya* of a *samāsa*, from `Vyakarana::derive_vigraha_steps`.
///
/// A samasa whose padas are themselves samasas has one step for the whole samasa and one step for
/// each member that is a samasa, in order, so that every compound that a vigraha mentions is
/// itself broken down.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct VigrahaStep {
    /// The forms of the samasa that this step breaks down, such as `rAjapuruza`.
    pub samasa: Vec<String>,
    /// The vigraha-vakyas of the samasa, such as `rAjYaH puruzaH`.
    pub vigrahas: Vec<String>,
    /// The linga of the samasa, or `None` if it is not known. A dvigu and an avyayibhava have the
    /// linga that their sutras give (`triloka` is feminine and `navarAtra` is neuter). Any other
    /// samasa has the linga that it was given with.
    pub linga: Option<Linga>,
}

/// A semantic condition that applies to a *samāsa*.
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SamasaArtha {
    /// The samasa is used as a name (*saṃjñā*). For example, this blocks *kap* in a bahuvrihi.
    /// (5.4.155)
    Samjnayam,
    /// The samasa is used to abuse someone (*ākrośa*). (6.3.21, 6.3.22)
    Akrosha,
}

/// The information required to derive a *samāsa*.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Samasa {
    /// The items to combine in the samasa.
    padas: Vec<Subanta>,
    /// The samasa type to apply.
    samasa_type: SamasaType,
    /// Whether to add a stri-pratyaya.
    stri: bool,
    /// The semantic condition to use in the derivation. If not set, any artha is allowed.
    artha: Option<SamasaArtha>,
    /// The form of `yad` to use in the vigraha-vakya of a bahuvrihi. If not set, `yasya` (`yasyAH`).
    vigraha_pada: Option<Subanta>,
    /// Whether this samasa is a word of the *anuśatikādi-gaṇa* (7.3.20).
    anushatikadi: bool,
}

impl Samasa {
    /// Returns a new builder for this struct.
    pub fn builder() -> SamasaBuilder {
        SamasaBuilder::default()
    }

    /// Returns all padas to use in the derivation.
    pub fn padas(&self) -> &[Subanta] {
        &self.padas
    }

    /// Returns the samasa type to use in the derivation.
    pub fn samasa_type(&self) -> SamasaType {
        self.samasa_type
    }

    /// Whether or not to derive this with a strI-pratyaya.
    pub fn stri(&self) -> bool {
        self.stri
    }

    /// TODO
    pub fn with_stri(mut self, val: bool) -> Self {
        self.stri = val;
        self
    }

    /// The artha condition to use in the derivation. If not set, any artha is allowed.
    pub fn artha(&self) -> Option<SamasaArtha> {
        self.artha
    }

    /// Sets the artha condition for this *samāsa*.
    pub fn with_artha(mut self, artha: SamasaArtha) -> Self {
        self.artha = Some(artha);
        self
    }

    /// Whether this samasa is a word of the *anuśatikādi-gaṇa* (7.3.20). Such a samasa has vrddhi in
    /// both of its members before a taddhita with a `Yit`, `Rit` or `kit` marker, as in
    /// `AnuSAtika`.
    ///
    /// The gaNa is an *ākṛti-gaṇa*, so a caller can use this to add a word that the engine does not
    /// list. The listed words do not need it.
    pub fn anushatikadi(&self) -> bool {
        self.anushatikadi
    }

    /// Sets whether this samasa is a word of the *anuśatikādi-gaṇa* (7.3.20).
    pub fn with_anushatikadi(mut self, val: bool) -> Self {
        self.anushatikadi = val;
        self
    }

    /// Whether this is a *bahuvrīhi* of `saha` and a pada in the third vibhakti (2.2.28 *tena
    /// saheti tulyayoge*), as in `saha putreRa` (saputra). The meaning condition *tulyayoga* is
    /// not checked.
    pub(crate) fn is_saha_bahuvrihi(&self) -> bool {
        let is_saha =
            |p: &Subanta| matches!(p.pratipadika(), Pratipadika::Basic(b) if b.text() == "saha");
        match &self.padas[..] {
            [purva, uttara] => {
                self.samasa_type == SamasaType::Bahuvrihi
                    && is_saha(purva)
                    && uttara.vibhakti() == Vibhakti::Trtiya
            }
            _ => false,
        }
    }

    /// The form of `yad` that the *vigraha-vākya* of a *bahuvrīhi* uses, as a `Subanta` of `yad`
    /// whose linga, vibhakti and vacana are those of the form. If not set, the vigraha uses the
    /// genitive (`yasya saH`, `yasyAH sA`), or the nominative for a 2.2.28 samasa (`yaH saH`,
    /// `yA sA`).
    ///
    /// This does not change the derivation, only the vigraha.
    pub fn vigraha_pada(&self) -> Option<&Subanta> {
        self.vigraha_pada.as_ref()
    }

    /// Sets the form of `yad` that the vigraha-vakya of this *samāsa* uses.
    pub fn with_vigraha_pada(mut self, pada: Subanta) -> Self {
        self.vigraha_pada = Some(pada);
        self
    }
}

/// Convenience struct for building a `SamasaArgs` struct.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct SamasaBuilder {
    padas: Vec<Subanta>,
    samasa_type: Option<SamasaType>,
}

impl SamasaBuilder {
    /// Sets the items to use in the derivation.
    pub fn padas(&mut self, padas: Vec<Subanta>) -> &mut Self {
        self.padas = padas;
        self
    }

    /// Sets the samasa type to use in the derivation.
    pub fn samasa_type(&mut self, samasa_type: SamasaType) -> &mut Self {
        self.samasa_type = Some(samasa_type);
        self
    }

    /// Converts the arguments in this builder into a `SamasaArgs` struct.
    ///
    /// `build()` will fail if any args are missing.
    pub fn build(&self) -> Result<Samasa, Error> {
        Ok(Samasa {
            padas: if !self.padas.is_empty() {
                self.padas.clone()
            } else {
                return Err(Error::missing_required_field("items"));
            },
            samasa_type: match self.samasa_type {
                Some(x) => x,
                _ => return Err(Error::missing_required_field("samasa_type")),
            },
            stri: false,
            artha: None,
            vigraha_pada: None,
            anushatikadi: false,
        })
    }
}

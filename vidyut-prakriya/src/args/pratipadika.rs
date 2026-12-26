use crate::args::{Krdanta, Samasa, Slp1String, Taddhitanta};
use crate::core::errors::{Error, Result};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Models a basic *prātipadika* that is not created with any other *pratyaya*s.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BasicPratipadika {
    pub(crate) text: Slp1String,
    pub(crate) is_avyaya: bool,
    pub(crate) is_nyap: bool,
}

impl BasicPratipadika {
    /// Returns the text that constitutes this pratipadika.
    pub fn text(&self) -> &str {
        &self.text.0
    }

    /// Returns whether this pratipadika is an *avyaya*.
    pub fn is_avyaya(&self) -> bool {
        self.is_avyaya
    }

    /// Returns whether this pratipadika should be treated as ending in a *nyAp pratyaya*.
    pub fn is_nyap(&self) -> bool {
        self.is_nyap
    }
}

/// A semantic condition that selects a particular *strī-pratyaya*.
#[derive(Copy, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum StriArtha {
    /// The first stage of life, as in *kumārī* and *kiśorī*. (4.1.20)
    VayasiPrathame,
    /// A class of human beings, as in *kurū* and *brahmabandhū*. (4.1.66)
    ManushyaJati,
    /// A class of beings that are not animate, as in *alābū* and *karkandhū*. (4.1.66 vārttika)
    ApraniJati,
}

/// The information required to derive a *stryanta*, i.e. a pratipadika that has a *strī-pratyaya*.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Stryanta {
    pratipadika: Pratipadika,
    artha: Option<StriArtha>,
    require: Option<String>,
}

impl Stryanta {
    /// Defines a simple `Stryanta`.
    pub fn new(pratipadika: Pratipadika) -> Self {
        Self {
            pratipadika,
            artha: None,
            require: None,
        }
    }

    /// The artha condition to use in the derivation. If not set, any artha is allowed.
    pub fn artha(&self) -> Option<StriArtha> {
        self.artha
    }

    /// Sets the artha condition for this *stryanta*.
    pub fn with_artha(mut self, artha: StriArtha) -> Self {
        self.artha = Some(artha);
        self
    }

    /// The *prātipadika* to which the *strī-pratyaya* is added.
    pub fn pratipadika(&self) -> &Pratipadika {
        &self.pratipadika
    }

    /// The value that the *stryanta* must match, if defined.
    pub fn require(&self) -> &Option<String> {
        &self.require
    }

    /// Sets the required value for this *stryanta*.
    pub fn with_require(mut self, s: impl AsRef<str>) -> Self {
        self.require = Some(s.as_ref().to_string());
        self
    }
}

impl From<&Pratipadika> for Stryanta {
    fn from(p: &Pratipadika) -> Self {
        Self::new(p.clone())
    }
}

impl From<Pratipadika> for Stryanta {
    fn from(p: Pratipadika) -> Self {
        Self::new(p)
    }
}

impl From<&Stryanta> for Stryanta {
    fn from(s: &Stryanta) -> Self {
        s.clone()
    }
}

impl From<Stryanta> for Pratipadika {
    fn from(s: Stryanta) -> Self {
        Self::Stryanta(Box::new(s))
    }
}

impl From<&Stryanta> for Pratipadika {
    fn from(s: &Stryanta) -> Self {
        Self::Stryanta(Box::new(s.clone()))
    }
}

/// A nominal stem.
///
/// Rules 1.2.45 and 1.2.46 define a pratipadika as either:
///
/// 1. A meaningful term that is neither a dhatu nor a pratyaya;
/// 2. A term whose last element is krt, taddhita, or a samasa.
///
/// A pratipadika is the base to which we add sup-pratyayas. Through this process, we create
/// subantas (nominals), which are complete words.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Pratipadika {
    /// A simple string that receives the pratipadika-samjna by rule 1.2.45.
    Basic(BasicPratipadika),
    /// A krdanta.
    Krdanta(Box<Krdanta>),
    /// A *taddhitānta*.
    Taddhitanta(Box<Taddhitanta>),
    /// A *samāsa*.
    Samasa(Box<Samasa>),
    /// A *strī-pratyaya* added to another pratipadika (a *stryanta*).
    Stryanta(Box<Stryanta>),
}

impl Pratipadika {
    /// (unstable) A simple constructor for `Pratipadika::Basic`.
    pub fn basic(text: Slp1String) -> Self {
        Self::Basic(BasicPratipadika {
            text,
            is_nyap: false,
            is_avyaya: false,
        })
    }

    /// (unstable) A simple constructor for `Pratipadika::Basic` that marks the pratipadika as an
    /// avyaya.
    pub fn avyaya(text: Slp1String) -> Self {
        Self::Basic(BasicPratipadika {
            text,
            is_nyap: false,
            is_avyaya: true,
        })
    }

    /// (unstable) A simple constructor for `Pratipadika::Basic` that indicates that the
    /// pratipadika already ends in a nyAp-pratyaya.
    pub fn nyap(text: Slp1String) -> Self {
        Self::Basic(BasicPratipadika {
            text,
            is_nyap: true,
            is_avyaya: false,
        })
    }

    /// (unstable) A constructor for a *stryanta*, i.e. `base` with a strI-pratyaya.
    pub fn stryanta(base: Pratipadika) -> Self {
        Self::Stryanta(Box::new(Stryanta::new(base)))
    }

    /// Returns whether the pratipadika describes an avyaya.
    pub fn is_avyaya(&self) -> bool {
        match self {
            Self::Basic(b) => b.is_avyaya(),
            Self::Krdanta(k) => k.krt().is_avyaya(),
            Self::Taddhitanta(t) => t.taddhita().is_avyaya(),
            _ => false,
        }
    }

    /// Returns whether the pratipadika describes an avyaya.
    pub fn is_nyap(&self) -> bool {
        match self {
            Self::Basic(b) => b.is_nyap(),
            Self::Krdanta(_) => false,
            _ => false,
        }
    }
}

impl TryFrom<&str> for Pratipadika {
    type Error = Error;
    fn try_from(s: &str) -> Result<Self> {
        Ok(Self::basic(Slp1String::from(s)?))
    }
}

impl From<&Pratipadika> for Pratipadika {
    fn from(p: &Pratipadika) -> Self {
        p.clone()
    }
}

impl From<BasicPratipadika> for Pratipadika {
    fn from(b: BasicPratipadika) -> Self {
        Self::Basic(b)
    }
}

impl From<&BasicPratipadika> for Pratipadika {
    fn from(b: &BasicPratipadika) -> Self {
        Self::Basic(b.clone())
    }
}

impl From<Krdanta> for Pratipadika {
    fn from(k: Krdanta) -> Self {
        Self::Krdanta(Box::new(k))
    }
}

impl From<&Krdanta> for Pratipadika {
    fn from(k: &Krdanta) -> Self {
        Self::Krdanta(Box::new(k.clone()))
    }
}

impl From<Taddhitanta> for Pratipadika {
    fn from(t: Taddhitanta) -> Self {
        Self::Taddhitanta(Box::new(t))
    }
}

impl From<&Taddhitanta> for Pratipadika {
    fn from(t: &Taddhitanta) -> Self {
        Self::Taddhitanta(Box::new(t.clone()))
    }
}

impl From<Samasa> for Pratipadika {
    fn from(s: Samasa) -> Self {
        Self::Samasa(Box::new(s))
    }
}

impl From<&Samasa> for Pratipadika {
    fn from(s: &Samasa) -> Self {
        Self::Samasa(Box::new(s.clone()))
    }
}

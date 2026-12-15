//! Utility functions for working with the Dhatupatha file included in this crate.
//! For details, see the comments on the `Dhatupatha` struct.

use crate::args::{Antargana, Dhatu, Gana};
use crate::core::errors::*;
use std::path::Path;

/// An entry in the Dhatupatha.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Entry {
    code: String,
    dhatu: Dhatu,
    artha: String,
}

/// A quick code -> `Gana` parser for numeric codes in dhatupatha.tsv
fn numeric_to_gana(s: &str) -> Result<Gana> {
    let ret = match s {
        "1" => Gana::Bhvadi,
        "2" => Gana::Adadi,
        "3" => Gana::Juhotyadi,
        "4" => Gana::Divadi,
        "5" => Gana::Svadi,
        "6" => Gana::Tudadi,
        "7" => Gana::Rudhadi,
        "8" => Gana::Tanadi,
        "9" => Gana::Kryadi,
        "10" => Gana::Curadi,
        _ => return Err(Error::ParseError(s.to_string())),
    };
    Ok(ret)
}

impl Entry {
    fn parse(code: &str, aupadeshika: &str, artha: &str) -> Result<Self> {
        let (gana, number) = code.split_once('.').ok_or(Error::InvalidFile)?;
        let gana = if let Some(stripped) = gana.strip_prefix('0') {
            numeric_to_gana(stripped)?
        } else {
            numeric_to_gana(gana)?
        };
        let number = number.parse()?;
        let dhatu = create_dhatu(aupadeshika, gana, number)?;

        Ok(Self {
            code: code.to_string(),
            dhatu,
            artha: artha.to_string(),
        })
    }

    /// The numeric code for this entry.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The dhatu and its important metadata.
    pub fn dhatu(&self) -> &Dhatu {
        &self.dhatu
    }

    /// The meaning of this dhatu as provided in the Dhatupatha.
    pub fn artha(&self) -> &str {
        &self.artha
    }

    /// Returns the position of this entry within the gana.
    pub fn number(&self) -> u16 {
        let (_gana, number) = self.code.split_once('.').expect("should have been checked");
        number.parse().expect("should have been checked")
    }
}

/// An interface to the Dhatupatha.
///
/// Different traditional texts might use different dhatupathas. This struct manages the data for
/// the dhatupatha on <https://ashtadhyayi.com>, which is a superset of the dhatus from five
/// sources:
///
/// - the *Siddhāntakaumudī*
/// - the *Bṛhaddhātukusumākaraḥ*
/// - the *Mādhavīyadhātuvṛttiḥ*
/// - the *Kṣīrataraṅgiṇī*
/// - the *Dhātupradīpaḥ*
///
/// The specific Dhatupatha we use matters: for certain dhatus, we can determine their metadata
/// only if we know exactly where they are located. (For an example, see our implementation of the
/// private `maybe_find_antargana` function.)
pub struct Dhatupatha(Vec<Entry>);

/// Creates a dhatu with the given metadata. This function is meant for testing or for other ad-hoc
/// use cases that cannot load `Dhatupatha` directly.
///
/// This function uses the `number` parameter to determine the dhatu's antargana. If you wish to
/// specify the antargana explicitly, please construct `Dhatu` directly with [`Dhatu::builder`].
pub fn create_dhatu(aupadeshika: impl AsRef<str>, gana: Gana, number: u16) -> Result<Dhatu> {
    let aupadeshika = aupadeshika.as_ref();

    let mut builder = Dhatu::builder().aupadeshika(aupadeshika).gana(gana);
    if let Some(x) = maybe_find_antargana(gana, number) {
        builder = builder.antargana(x);
    }
    match aupadeshika {
        "i\\N" | "i\\k" => {
            builder = builder.prefixes(&["aDi"]);
        }
        "SAsu~\\" => {
            builder = builder.prefixes(&["AN"]);
        }
        "za\\da~" if gana == Gana::Curadi => {
            builder = builder.prefixes(&["AN"]);
        }
        _ => (),
    }

    builder.build()
}

impl Dhatupatha {
    /// Loads a dhatupatha from a TSV file.
    ///
    /// This function expects a TSV with headers and at least three columns. The first column is a
    /// short numeric code associated with the dhatu (e.g. `"01.0001"`), the second column is the
    /// upadesha (e.g. `"BU"`), and the third column is the dhatu's meaning (e.g. `"sattAyAm"`).
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use vidyut_prakriya::Error;
    /// # use vidyut_prakriya::dhatupatha::Dhatupatha;
    /// let d = Dhatupatha::from_path("dhatupatha.tsv")?;
    /// assert!(d.get("01.0001").is_some());
    /// # Ok::<(), Error>(())
    /// ```
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        Self::from_text(&content)
    }

    /// Loads a dhatupatha from a TSV file and merges in the dhatus from a second TSV file, such as
    /// `data/extra-dhatus.tsv`.
    ///
    /// Both files use the format described in [`Dhatupatha::from_path`]. To keep lookups by code
    /// unambiguous, the codes in `extras_path` should not collide with those in `path` (e.g. use
    /// high numbers within the same gana, like `01.2000`) and should fall outside the antargana
    /// ranges of the base file.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use vidyut_prakriya::Error;
    /// # use vidyut_prakriya::dhatupatha::Dhatupatha;
    /// let d = Dhatupatha::from_path_with_extras("dhatupatha.tsv", "extra-dhatus.tsv")?;
    /// assert!(d.get("01.2000").is_some());
    /// # Ok::<(), Error>(())
    /// ```
    pub fn from_path_with_extras(
        path: impl AsRef<Path>,
        extras_path: impl AsRef<Path>,
    ) -> Result<Self> {
        let mut ret = Self::from_path(path)?;
        ret.0.extend(Self::from_path(extras_path)?.0);
        ret.0.sort_by(|x, y| x.code.cmp(&y.code));
        Ok(ret)
    }

    /// Loads a dhatupatha from a TSV string.
    ///
    /// This function is best suited for environments that don't have access to an underlying file
    /// system, such as when running with WebAssembly.
    ///
    /// # Example
    ///
    /// ```
    /// # use vidyut_prakriya::Error;
    /// # use vidyut_prakriya::dhatupatha::Dhatupatha;
    /// let d = Dhatupatha::from_text("code\tdhatu\tartha\n01.0001\tBU\tsattAyAm")?;
    /// assert!(d.get("01.0001").is_some());
    /// # Ok::<(), Error>(())
    /// ```
    pub fn from_text(csv: &str) -> Result<Self> {
        let mut dhatus = Vec::new();
        // `lines` also drops the `\r` of a CRLF file, such as a Windows checkout.
        for (i, line) in csv.lines().enumerate() {
            // Skip header.
            if i == 0 || line.is_empty() {
                continue;
            }

            let mut fields = line.split('\t');
            let code = match fields.next() {
                Some(x) => x,
                None => return Err(Error::InvalidFile),
            };
            let aupadeshika = match fields.next() {
                Some(x) => x,
                None => return Err(Error::InvalidFile),
            };
            let artha = match fields.next() {
                Some(x) => x,
                None => return Err(Error::InvalidFile),
            };

            // If the upadesha is missing, this is a ganasutra -- skip.
            if aupadeshika == "-" {
                continue;
            }

            // Skip (with a warning) entries whose upadeśa contains characters
            // outside vidyut's accepted SLP1 set (e.g. the Vedic retroflex
            // flap `L`/`ḻ`). The rest of the file still loads.
            match Entry::parse(code, aupadeshika, artha) {
                Ok(entry) => dhatus.push(entry),
                Err(e) => {
                    eprintln!("dhatupatha: skipping entry {code} ({aupadeshika}): {e}");
                }
            }
        }

        dhatus.sort_by(|x, y| x.code.cmp(&y.code));
        Ok(Self(dhatus))
    }

    /// Gets the dhatu with the given code.
    ///
    /// This method returns the [`Dhatu`] itself rather than its full [`Entry`]. To access
    /// Dhatupatha metadata such as the entry's meaning, use [`Dhatupatha::iter`].
    pub fn get(&self, code: &str) -> Option<&Dhatu> {
        match self.0.binary_search_by_key(&code, |d| &d.code) {
            Ok(i) => Some(&self.0.get(i)?.dhatu),
            Err(_) => None,
        }
    }

    /// Returns an iterator over all entries in the Dhatupatha.
    ///
    /// # Example
    ///
    /// ```
    /// # use vidyut_prakriya::Error;
    /// # use vidyut_prakriya::dhatupatha::Dhatupatha;
    /// let d = Dhatupatha::from_text("code\tdhatu\tartha\n01.0001\tBU\tsattAyAm")?;
    /// let entry = d.iter().find(|e| e.code() == "01.0001").expect("entry");
    /// assert_eq!(entry.artha(), "sattAyAm");
    /// # Ok::<(), Error>(())
    /// ```
    pub fn iter(&self) -> std::slice::Iter<Entry> {
        self.0.iter()
    }
}

impl IntoIterator for Dhatupatha {
    type Item = Entry;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a Dhatupatha {
    type Item = &'a Entry;
    type IntoIter = std::slice::Iter<'a, Entry>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Returns the antargana of the dhatu at location `number` within `gana.`
///
/// We need to check the numeric position explicitly because some dhatus appear multiple times in
/// their respective ganas with identical forms. (We can usually distinguish these dhatus by
/// meaning, but vidyut-prakriya has poor support for modeling and comparing dhatu meanings.)
fn maybe_find_antargana(gana: Gana, number: u16) -> Option<Antargana> {
    if gana == Gana::Bhvadi && (867..=932).contains(&number) {
        Some(Antargana::Ghatadi)
    } else if gana == Gana::Tudadi && (93..=137).contains(&number) {
        // juqa~, etc.
        Some(Antargana::Kutadi)
    } else if gana == Gana::Curadi && (192..=236).contains(&number) {
        // lakza~, etc.
        Some(Antargana::Akusmiya)
    } else if gana == Gana::Curadi && (279..=337).contains(&number) {
        // tuji~, etc.
        Some(Antargana::Asvadiya)
    } else if gana == Gana::Curadi && (338..=388).contains(&number) {
        // SraTa~, etc.
        Some(Antargana::Adhrshiya)
    } else {
        None
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn from_text_accepts_crlf() {
        let lf = "code\tdhatu\tartha\n01.0001\tBU\tsattAyAm\n01.0002\teDa~\\\tvfdDO\n";
        let crlf = lf.replace('\n', "\r\n");

        let d = Dhatupatha::from_text(&crlf).unwrap();
        let entries: Vec<_> = d.iter().collect();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].artha(), "sattAyAm");
        assert_eq!(entries[1].artha(), "vfdDO");

        // Same result as the LF version.
        let d_lf = Dhatupatha::from_text(lf).unwrap();
        let arthas = |d: &Dhatupatha| d.iter().map(|e| e.artha().to_string()).collect::<Vec<_>>();
        assert_eq!(arthas(&d), arthas(&d_lf));
    }

    #[test]
    fn create_dhatu_basic() {
        let dhatu = create_dhatu("BU", Gana::Bhvadi, 1).unwrap();
        assert_eq!(dhatu.aupadeshika().unwrap(), "BU");
        assert_eq!(dhatu.gana().expect("ok"), Gana::Bhvadi);
        assert!(dhatu.prefixes().is_empty());
        assert!(dhatu.sanadi().is_empty());
    }

    #[test]
    fn create_dhatu_with_ashas() {
        let dhatu = create_dhatu("SAsu~\\", Gana::Adadi, 23).unwrap();
        assert_eq!(dhatu.aupadeshika().unwrap(), "SAsu~\\");
        assert_eq!(dhatu.gana().expect("ok"), Gana::Adadi);
        assert_eq!(dhatu.prefixes(), &vec!["AN"]);
        assert!(dhatu.sanadi().is_empty());
    }

    #[test]
    fn create_dhatu_with_adhii() {
        let i_n = create_dhatu("i\\N", Gana::Adadi, 41).unwrap();
        assert_eq!(i_n.prefixes(), &vec!["aDi"]);

        let i_k = create_dhatu("i\\k", Gana::Adadi, 42).unwrap();
        assert_eq!(i_k.prefixes(), &vec!["aDi"]);
    }

    #[test]
    fn create_dhatu_with_asad() {
        let dhatu = create_dhatu("za\\da~", Gana::Curadi, 1).unwrap();
        assert_eq!(dhatu.aupadeshika().unwrap(), "za\\da~");
        assert_eq!(dhatu.gana().expect("ok"), Gana::Curadi);
        assert_eq!(dhatu.prefixes(), &vec!["AN"]);
        assert!(dhatu.sanadi().is_empty());
    }

    /// Writes a base dhatupatha and a sibling `extra-dhatus.tsv` into a fresh directory.
    fn write_base_and_extras(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("vidyut-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();

        let base = dir.join("dhatupatha.tsv");
        let extras = dir.join("extra-dhatus.tsv");
        std::fs::write(&base, "code\tdhatu\tartha\n01.0001\tBU\tsattAyAm\n").unwrap();
        std::fs::write(&extras, "code\tdhatu\tartha\n01.2000\tDrA\tgatO\n").unwrap();
        (base, extras)
    }

    #[test]
    fn from_path_ignores_sibling_extras() {
        let (base, _) = write_base_and_extras("from-path");
        let d = Dhatupatha::from_path(&base).unwrap();
        std::fs::remove_dir_all(base.parent().unwrap()).unwrap();

        assert!(d.get("01.0001").is_some());
        assert!(d.get("01.2000").is_none());
        assert_eq!(d.iter().count(), 1);
    }

    #[test]
    fn from_path_with_extras_merges_both_files() {
        let (base, extras) = write_base_and_extras("with-extras");
        // Pass the files in reverse order to check that entries are sorted by code.
        let d = Dhatupatha::from_path_with_extras(&extras, &base).unwrap();
        std::fs::remove_dir_all(base.parent().unwrap()).unwrap();

        let codes: Vec<_> = d.iter().map(|e| e.code()).collect();
        assert_eq!(codes, vec!["01.0001", "01.2000"]);
        assert!(d.get("01.2000").is_some());
    }
}

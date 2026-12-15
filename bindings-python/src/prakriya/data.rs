//! The data files of `vidyut-prakriya`, which are compiled into this module.
use std::sync::OnceLock;
use vidyut_prakriya::Dhatupatha;

macro_rules! data_file {
    ($name:literal) => {
        include_str!(concat!("../../../vidyut-prakriya/data/", $name))
    };
}

/// Returns the text of the bundled data file `filename`.
pub fn bundled(filename: &str) -> Option<&'static str> {
    let text = match filename {
        "dhatupatha.tsv" => data_file!("dhatupatha.tsv"),
        "dhatupatha-ganasutras.tsv" => data_file!("dhatupatha-ganasutras.tsv"),
        "kashika.tsv" => data_file!("kashika.tsv"),
        "kaumudi.tsv" => data_file!("kaumudi.tsv"),
        "linganushasanam.tsv" => data_file!("linganushasanam.tsv"),
        "phit-sutras.tsv" => data_file!("phit-sutras.tsv"),
        "sutrapatha.tsv" => data_file!("sutrapatha.tsv"),
        "unadipatha.tsv" => data_file!("unadipatha.tsv"),
        "varttikas.tsv" => data_file!("varttikas.tsv"),
        _ => return None,
    };
    Some(text)
}

/// Returns the bundled dhatupatha, which is parsed once.
pub fn dhatupatha() -> &'static Dhatupatha {
    static DHATUPATHA: OnceLock<Dhatupatha> = OnceLock::new();
    DHATUPATHA.get_or_init(|| {
        let text = bundled("dhatupatha.tsv").expect("bundled");
        Dhatupatha::from_text(text).expect("the bundled dhatupatha is valid")
    })
}

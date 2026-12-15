//! A compact, tamper-evident encoding of Lisp expressions.
//!
//! `encode_expression` turns an expression (see `vyakarana_lisp_wrap`) into a short URL-safe string,
//! and `decode_expression` turns that string back into the expression, written in its canonical
//! form: on one line, with the aliases of list heads replaced by the canonical names, and the alias
//! `unAdi:` of the uṇādi prefix replaced by `uRAdi:`. Evaluating
//! the canonical form gives the same result as the original. Whitespace and the spelling of aliases
//! are not kept.
//!
//! # What the string holds
//!
//! The string does not hold the text of the expression, and it does not compress that text. It
//! holds the parsed tree as a stream of numbers:
//!
//! - every word that the grammar knows (a command, a base, an option, a pratyaya, a gana, ...) is
//!   written as its number in `VOCAB`, a frozen word list;
//! - a word that is not in the list (a stem, the upadesha of a dhatu, ...) is written as bytes;
//! - a list is written as an open marker, its items, and a close marker.
//!
//! The stream is `[version][key id][tokens...][tag]`. The tag is the first 16 bytes of an
//! HMAC-SHA256 of everything before it. The whole thing is written in base64 (URL-safe, without
//! padding).
//!
//! # Tokens
//!
//! Each token is an unsigned LEB128 number, written in the fewest bytes:
//!
//! | token   | meaning                                                              |
//! |---------|----------------------------------------------------------------------|
//! | `0`     | the end of a list                                                    |
//! | `1`     | the start of a list                                                  |
//! | `2`     | a word that is not in `VOCAB`: a length, then that many ASCII bytes   |
//! | `3 + n` | the word `VOCAB[n]`                                                  |
//!
//! There is exactly one encoding of an expression: a word that is in `VOCAB` is never written as
//! bytes, and a number is never padded. The decoder rejects anything else.
//!
//! # What the tag does (and does not) protect
//!
//! The tag catches a string that was damaged, cut short, edited, or made by something other than
//! this code. Decoding returns an error then, and never a partial expression. The key is part of
//! the source (and so of the web app), so **it is not a secret**: someone who reads the source can
//! make a string that decodes. This is a safeguard against accidents and casual edits, not a
//! defense against a determined forger. The key id in the header lets a later version change the
//! key. A string made under a retired key is rejected.
//!
//! # Limits
//!
//! The decoder never panics and does not recurse without a limit. An expression may have at most
//! `MAX_EXPRESSION_BYTES` bytes and `MAX_DEPTH` levels of nesting.

use crate::vyakarana_lisp_vocab::VOCAB;
use crate::vyakarana_lisp_wrap::{canonical_head, parse, Sexp};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

/// The version of the encoding. It is the first byte of every string.
pub const FORMAT_VERSION: u8 = 1;

/// The most bytes that an expression may have, before encoding or after decoding.
pub const MAX_EXPRESSION_BYTES: usize = 64 * 1024;

/// The most levels of nesting that an expression may have.
pub const MAX_DEPTH: usize = 64;

/// The length of the tag, in bytes.
const TAG_LEN: usize = 16;

/// The id of the key that new strings are made with.
const CURRENT_KEY_ID: u8 = 1;

/// The keys that are accepted, by id. These are **not secret** (see the module docs).
const KEYS: &[(u8, [u8; 32])] = &[(
    CURRENT_KEY_ID,
    [
        0x09, 0xc5, 0xbb, 0xa4, 0xe2, 0xf7, 0xc0, 0x96, 0x4f, 0x96, 0xe3, 0x28, 0x37, 0x04, 0x15,
        0xb4, 0x54, 0x56, 0x83, 0xd0, 0x05, 0x7d, 0x2e, 0x13, 0xf6, 0x6d, 0x8d, 0x3e, 0xb3, 0x06,
        0x5f, 0x61,
    ],
)];

const TOKEN_CLOSE: u32 = 0;
const TOKEN_OPEN: u32 = 1;
const TOKEN_TEXT: u32 = 2;
const TOKEN_WORD_BASE: u32 = 3;

/// An error from encoding or decoding.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CodecError {
    /// The expression cannot be encoded.
    InvalidExpression(String),
    /// The expression or the string is too long.
    TooLarge,
    /// The expression is nested too deeply.
    TooDeep,
    /// The string is not valid base64.
    NotBase64,
    /// The string is too short to hold a header and a tag.
    Truncated,
    /// The string was made by a version of the encoding that this code does not know.
    UnsupportedVersion(u8),
    /// The string was made with a key that this code does not know.
    UnknownKey(u8),
    /// The tag does not match: the string was changed or is not from this code.
    BadTag,
    /// The tag matches but the content is not a valid encoding.
    Malformed(&'static str),
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodecError::InvalidExpression(why) => write!(f, "cannot encode the expression: {why}"),
            CodecError::TooLarge => write!(f, "the expression is too large"),
            CodecError::TooDeep => write!(f, "the expression is nested too deeply"),
            CodecError::NotBase64 => write!(f, "the encoded text is not valid base64"),
            CodecError::Truncated => write!(f, "the encoded text is too short"),
            CodecError::UnsupportedVersion(v) => {
                write!(f, "the encoded text has an unsupported version ({v})")
            }
            CodecError::UnknownKey(k) => write!(f, "the encoded text has an unknown key id ({k})"),
            CodecError::BadTag => write!(
                f,
                "the encoded text was changed, damaged or not made by this program"
            ),
            CodecError::Malformed(why) => write!(f, "the encoded text is malformed: {why}"),
        }
    }
}

impl std::error::Error for CodecError {}

/// Maps each word of `VOCAB` to its number.
fn vocab_index() -> &'static HashMap<&'static str, u32> {
    static INDEX: OnceLock<HashMap<&'static str, u32>> = OnceLock::new();
    INDEX.get_or_init(|| {
        VOCAB
            .iter()
            .enumerate()
            .map(|(i, w)| (*w, i as u32))
            .collect()
    })
}

/// Returns the first `TAG_LEN` bytes of the HMAC-SHA256 of `data`, as a verifier.
fn mac_for(key: &[u8; 32], data: &[u8]) -> Hmac<Sha256> {
    // The key length is valid for HMAC, so this cannot fail.
    let mut mac = <Hmac<Sha256> as Mac>::new_from_slice(key).expect("HMAC takes any key length");
    mac.update(data);
    mac
}

fn key_for(id: u8) -> Option<&'static [u8; 32]> {
    KEYS.iter().find(|(k, _)| *k == id).map(|(_, key)| key)
}

fn push_varint(out: &mut Vec<u8>, mut n: u32) {
    while n >= 0x80 {
        out.push((n & 0x7f) as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

/// Reads a varint (at most 5 bytes, in the fewest bytes) from `data` at `*pos`.
fn read_varint(data: &[u8], pos: &mut usize) -> Result<u32, CodecError> {
    let mut value: u64 = 0;
    for i in 0..5 {
        let byte = *data
            .get(*pos)
            .ok_or(CodecError::Malformed("the data ends inside a number"))?;
        *pos += 1;
        value |= u64::from(byte & 0x7f) << (7 * i);
        if byte & 0x80 == 0 {
            if i > 0 && byte == 0 {
                return Err(CodecError::Malformed(
                    "a number is not in its shortest form",
                ));
            }
            return u32::try_from(value)
                .map_err(|_| CodecError::Malformed("a number is too large"));
        }
    }
    Err(CodecError::Malformed("a number is too long"))
}

/// True if `c` may appear in a word: printable ASCII, and not a parenthesis.
fn is_word_byte(c: u8) -> bool {
    (0x21..=0x7e).contains(&c) && c != b'(' && c != b')'
}

/// Returns the greatest number of open parentheses at any point of `text`.
fn nesting_depth(text: &str) -> usize {
    let (mut depth, mut max) = (0usize, 0usize);
    for c in text.bytes() {
        match c {
            b'(' => {
                depth += 1;
                max = max.max(depth);
            }
            b')' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    max
}

/// Returns the canonical spelling of the first word of a list: a command, a base or an option.
fn canonical_name(word: &str) -> &str {
    match canonical_head(word) {
        "sanadi" => "sanAdi",
        "artha" => "arTa",
        "lakara" => "lakAra",
        other => other,
    }
}

fn encode_node(node: &Sexp, is_head: bool, out: &mut Vec<u8>) -> Result<(), CodecError> {
    match node {
        Sexp::Atom(word) => {
            // Only the first word of a list is an alias of a head. Other words are text, but the
            // alias `unAdi:` of the uṇādi prefix is written as `uRAdi:`.
            let other;
            let word = if is_head {
                canonical_name(word)
            } else {
                other = crate::vyakarana_lisp_wrap::canonical_krt_word(word);
                other.as_ref()
            };
            if word.is_empty() || !word.bytes().all(is_word_byte) {
                return Err(CodecError::InvalidExpression(format!(
                    "`{word}` has a character that is not printable ASCII. Write the expression \
                     in SLP1."
                )));
            }
            match vocab_index().get(word) {
                Some(&n) => push_varint(out, TOKEN_WORD_BASE + n),
                None => {
                    push_varint(out, TOKEN_TEXT);
                    push_varint(out, word.len() as u32);
                    out.extend_from_slice(word.as_bytes());
                }
            }
        }
        Sexp::List(items) => {
            push_varint(out, TOKEN_OPEN);
            for (i, item) in items.iter().enumerate() {
                encode_node(item, i == 0, out)?;
            }
            push_varint(out, TOKEN_CLOSE);
        }
    }
    Ok(())
}

/// Encodes `expression` as a short URL-safe string.
///
/// The expression must be in SLP1 (printable ASCII). Returns an error if it does not parse, is too
/// large or too deeply nested.
pub fn encode_expression(expression: &str) -> Result<String, CodecError> {
    if expression.len() > MAX_EXPRESSION_BYTES {
        return Err(CodecError::TooLarge);
    }
    // Check the depth before parsing: the parser recurses.
    if nesting_depth(expression) > MAX_DEPTH {
        return Err(CodecError::TooDeep);
    }
    let sexp = parse(expression).map_err(CodecError::InvalidExpression)?;

    let mut data = vec![FORMAT_VERSION, CURRENT_KEY_ID];
    encode_node(&sexp, true, &mut data)?;
    let key = key_for(CURRENT_KEY_ID).expect("the current key exists");
    let tag = mac_for(key, &data).finalize().into_bytes();
    data.extend_from_slice(&tag[..TAG_LEN]);
    Ok(URL_SAFE_NO_PAD.encode(data))
}

fn decode_node(
    data: &[u8],
    pos: &mut usize,
    depth: usize,
    text_len: &mut usize,
    out: &mut String,
) -> Result<(), CodecError> {
    let token = read_varint(data, pos)?;
    let mut push_word = |word: &str, out: &mut String| {
        *text_len += word.len() + 1;
        out.push_str(word);
    };
    match token {
        TOKEN_CLOSE => Err(CodecError::Malformed("a list ends where none is open")),
        TOKEN_OPEN => {
            if depth >= MAX_DEPTH {
                return Err(CodecError::TooDeep);
            }
            out.push('(');
            let mut first = true;
            loop {
                if *text_len > MAX_EXPRESSION_BYTES {
                    return Err(CodecError::TooLarge);
                }
                // A close marker ends the list. Look at it without consuming other tokens.
                let mut peek = *pos;
                let next = read_varint(data, &mut peek)
                    .map_err(|_| CodecError::Malformed("a list is not closed"))?;
                if next == TOKEN_CLOSE {
                    *pos = peek;
                    break;
                }
                if !first {
                    out.push(' ');
                }
                first = false;
                decode_node(data, pos, depth + 1, text_len, out)?;
            }
            out.push(')');
            *text_len += 2;
            Ok(())
        }
        TOKEN_TEXT => {
            let len = read_varint(data, pos)? as usize;
            if len == 0 {
                return Err(CodecError::Malformed("a word is empty"));
            }
            if len > MAX_EXPRESSION_BYTES {
                return Err(CodecError::TooLarge);
            }
            let end = pos
                .checked_add(len)
                .filter(|end| *end <= data.len())
                .ok_or(CodecError::Malformed("the data ends inside a word"))?;
            let bytes = &data[*pos..end];
            if !bytes.iter().copied().all(is_word_byte) {
                return Err(CodecError::Malformed("a word has an invalid character"));
            }
            // The bytes are ASCII, so this cannot fail.
            let word = std::str::from_utf8(bytes)
                .map_err(|_| CodecError::Malformed("a word is not text"))?;
            if vocab_index().contains_key(word) {
                return Err(CodecError::Malformed("a known word is written as bytes"));
            }
            *pos = end;
            push_word(word, out);
            Ok(())
        }
        n => {
            let word = VOCAB
                .get((n - TOKEN_WORD_BASE) as usize)
                .ok_or(CodecError::Malformed("a word number is unknown"))?;
            push_word(word, out);
            Ok(())
        }
    }
}

/// Decodes a string made by `encode_expression` into the canonical expression.
///
/// Returns an error, and no text, if the string is not valid or was changed.
pub fn decode_expression(encoded: &str) -> Result<String, CodecError> {
    // The longest string is a header, `MAX_EXPRESSION_BYTES` of tokens and a tag, in base64.
    if encoded.len() > (MAX_EXPRESSION_BYTES + 2 + TAG_LEN) * 4 / 3 + 4 {
        return Err(CodecError::TooLarge);
    }
    let data = URL_SAFE_NO_PAD
        .decode(encoded.trim())
        .map_err(|_| CodecError::NotBase64)?;
    // A header, at least one token, and a tag.
    if data.len() < 2 + 1 + TAG_LEN {
        return Err(CodecError::Truncated);
    }
    if data[0] != FORMAT_VERSION {
        return Err(CodecError::UnsupportedVersion(data[0]));
    }
    let key = key_for(data[1]).ok_or(CodecError::UnknownKey(data[1]))?;
    let (body, tag) = data.split_at(data.len() - TAG_LEN);
    // `verify_truncated_left` compares in constant time.
    mac_for(key, body)
        .verify_truncated_left(tag)
        .map_err(|_| CodecError::BadTag)?;

    let tokens = &body[2..];
    let (mut pos, mut text_len) = (0, 0);
    let mut out = String::new();
    decode_node(tokens, &mut pos, 0, &mut text_len, &mut out)?;
    if pos != tokens.len() {
        return Err(CodecError::Malformed("there is data after the expression"));
    }
    if out.len() > MAX_EXPRESSION_BYTES {
        return Err(CodecError::TooLarge);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vyakarana_lisp_wrap::{completions, LispEvaluator};
    use crate::{Dhatupatha, Vyakarana};

    /// The number of entries of `VOCAB` that are frozen, and the digest of those entries.
    const FROZEN_WORDS: usize = 1031;
    const FROZEN_DIGEST: &str = "a54414e0a90a5d306fa96f28f58edaeeccb7d0a02a3cba380b8dcd700c041462";

    const SAMPLE: &str = "(tiN (:DAtu (BU BvAdi)) (la~w kartari praTama eka))";
    const LONG: &str = "(sup (:samAsa karmaDAraya (:sup (:samAsa tatpuruza (:sup (:tadDita \
        (:prAtipadika (kft (:DAtu (qukf\\Y tanAdi) (sanAdi Ric)) lyu~w)) cvi~)) \
        (:sup (:kft (:DAtu (BU BvAdi)) kta) puM praTamA eka)) puM praTamA eka) \
        (:sup (:prAtipadika rajas) puM praTamA eka)) puM)";

    /// Makes a string with a valid tag around `tokens`, as the real encoder would.
    fn sign(version: u8, key_id: u8, tokens: &[u8]) -> String {
        let mut data = vec![version, key_id];
        data.extend_from_slice(tokens);
        let tag = mac_for(key_for(CURRENT_KEY_ID).unwrap(), &data)
            .finalize()
            .into_bytes();
        data.extend_from_slice(&tag[..TAG_LEN]);
        URL_SAFE_NO_PAD.encode(data)
    }

    fn malformed(tokens: &[u8]) -> bool {
        matches!(
            decode_expression(&sign(FORMAT_VERSION, CURRENT_KEY_ID, tokens)),
            Err(CodecError::Malformed(_))
        )
    }

    #[test]
    fn an_expression_round_trips() {
        for text in [
            SAMPLE,
            LONG,
            "(sup (:prAtipadika rAma) puM tftIyA eka)",
            "foo",
            "()",
        ] {
            let encoded = encode_expression(text).unwrap();
            let decoded = decode_expression(&encoded).unwrap();
            // Canonical form is the text on one line with single spaces.
            let canonical = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let canonical = canonical.replace("( ", "(");
            assert_eq!(decoded, canonical, "{text}");
            // The canonical form encodes to the same string.
            assert_eq!(encode_expression(&decoded).unwrap(), encoded);
        }
    }

    #[test]
    fn aliases_of_heads_are_replaced_but_other_words_are_kept() {
        let encoded =
            encode_expression("(krt (:dhatu (BU BvAdi) (sanadi san)) tavya (artha Karta))");
        let decoded = decode_expression(&encoded.unwrap()).unwrap();
        assert_eq!(
            decoded,
            "(kft (:DAtu (BU BvAdi) (sanAdi san)) tavya (arTa Karta))"
        );
        // The alias `unAdi:` of the uṇādi prefix is written as `uRAdi:`.
        let encoded = encode_expression("(kft (:DAtu (zWA\\ BvAdi)) unAdi:Ru)").unwrap();
        assert_eq!(
            encoded,
            encode_expression("(kft (:DAtu (zWA\\ BvAdi)) uRAdi:Ru)").unwrap()
        );
        assert_eq!(
            decode_expression(&encoded).unwrap(),
            "(kft (:DAtu (zWA\\ BvAdi)) uRAdi:Ru)"
        );
        // A stem that spells an alias is not a head, so it is kept.
        let encoded = encode_expression("(sup (:prAtipadika artha) puM praTamA eka)").unwrap();
        assert_eq!(
            decode_expression(&encoded).unwrap(),
            "(sup (:prAtipadika artha) puM praTamA eka)"
        );
    }

    #[test]
    fn the_encoding_is_stable() {
        // If this fails, the format changed, and so every string that was made before would
        // stop decoding. Change the format only with a new `FORMAT_VERSION`.
        assert_eq!(
            encode_expression(SAMPLE).unwrap(),
            "AQEBAwEKAQICQlU7AAABLTgqJwAA5gvkbju_oadvpD79iFZZ-A"
        );
        assert_eq!(
            encode_expression("(sup (:prAtipadika rAma) puM tftIyA eka)").unwrap(),
            "AQEBBgEJAgRyQW1hAB0hJwC8Fn8OX1kfs89FfWuGko87"
        );
    }

    #[test]
    fn the_word_list_is_frozen() {
        use sha2::Digest;
        let mut hasher = Sha256::new();
        for w in &VOCAB[..FROZEN_WORDS] {
            hasher.update(w.as_bytes());
            hasher.update([0]);
        }
        let digest: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            digest, FROZEN_DIGEST,
            "an entry of VOCAB was changed or moved"
        );
        assert!(VOCAB.len() >= FROZEN_WORDS);
        assert_eq!(vocab_index().len(), VOCAB.len(), "VOCAB has a duplicate");
        assert!(VOCAB
            .iter()
            .all(|w| !w.is_empty() && w.bytes().all(is_word_byte)));
    }

    #[test]
    fn the_word_list_has_every_label_of_the_grammar() {
        let c = completions();
        for list in [
            &c.krts,
            &c.taddhitas,
            &c.lakaras,
            &c.prayogas,
            &c.purushas,
            &c.vacanas,
            &c.vibhaktis,
            &c.lingas,
            &c.ganas,
            &c.antarganas,
            &c.sanadis,
            &c.samasa_types,
            &c.krt_arthas,
            &c.taddhita_arthas,
            &c.stri_arthas,
            &c.dhatu_arthas,
        ] {
            for w in list {
                assert!(
                    vocab_index().contains_key(w.as_str()),
                    "`{w}` is not in VOCAB: append it (it still encodes, but as bytes)"
                );
            }
        }
    }

    #[test]
    fn head_aliases_encode_like_the_canonical_head() {
        let canonical = encode_expression("(tadDita (:kft (:DAtu (BU BvAdi)) kta) izWan)").unwrap();
        for input in [
            "(tadDita (:krt (:DAtu (BU BvAdi)) kta) izWan)",
            "(tadDita (:kfdanta (:DAtu (BU BvAdi)) kta) izWan)",
            "(tadDita (:krdanta (:DAtu (BU BvAdi)) kta) izWan)",
            "(taddhita (:kft (:DAtu (BU BvAdi)) kta) izWan)",
        ] {
            assert_eq!(encode_expression(input).unwrap(), canonical, "{input}");
        }
        let canonical =
            encode_expression("(tadDita (:tadDita (:prAtipadika upagu) aR) tva)").unwrap();
        for input in [
            "(tadDita (:taddhita (:prAtipadika upagu) aR) tva)",
            "(tadDita (:tadDitAnta (:prAtipadika upagu) aR) tva)",
        ] {
            assert_eq!(encode_expression(input).unwrap(), canonical, "{input}");
        }
    }

    #[test]
    fn a_long_expression_is_shorter_than_its_text() {
        let encoded = encode_expression(LONG).unwrap();
        assert!(
            encoded.len() < LONG.len() * 6 / 10,
            "{} vs {}",
            encoded.len(),
            LONG.len()
        );
    }

    #[test]
    fn any_single_change_is_an_error() {
        let encoded = encode_expression(LONG).unwrap();
        let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        for i in 0..encoded.len() {
            for c in alphabet.chars() {
                if encoded.as_bytes()[i] as char == c {
                    continue;
                }
                let mut changed = encoded.clone();
                changed.replace_range(i..i + 1, &c.to_string());
                assert!(decode_expression(&changed).is_err(), "{i} {c}");
            }
        }
    }

    #[test]
    fn a_cut_or_extended_string_is_an_error() {
        let encoded = encode_expression(SAMPLE).unwrap();
        for n in 0..encoded.len() {
            assert!(decode_expression(&encoded[..n]).is_err(), "cut at {n}");
        }
        assert!(decode_expression(&format!("{encoded}A")).is_err());
        assert!(decode_expression(&format!("{encoded}AAAA")).is_err());
        assert!(decode_expression(&format!("A{encoded}")).is_err());
    }

    #[test]
    fn garbage_is_an_error() {
        for bad in ["", "!!!!", "AAAA", "====", "a b c", "\u{0939}"] {
            assert!(decode_expression(bad).is_err(), "{bad:?}");
        }
        assert_eq!(decode_expression("not base64!"), Err(CodecError::NotBase64));
    }

    #[test]
    fn a_string_from_another_version_or_key_is_refused() {
        let tokens = [TOKEN_WORD_BASE as u8];
        assert!(decode_expression(&sign(FORMAT_VERSION, CURRENT_KEY_ID, &tokens)).is_ok());
        assert_eq!(
            decode_expression(&sign(2, CURRENT_KEY_ID, &tokens)),
            Err(CodecError::UnsupportedVersion(2))
        );
        assert_eq!(
            decode_expression(&sign(FORMAT_VERSION, 9, &tokens)),
            Err(CodecError::UnknownKey(9))
        );
    }

    #[test]
    fn a_valid_tag_does_not_make_a_bad_encoding_acceptable() {
        // `sup` is in `VOCAB`, so it must not be written as bytes.
        let sup = TOKEN_WORD_BASE + vocab_index()["sup"];
        assert!(!malformed(&[sup as u8]));
        assert!(malformed(&[2, 3, b's', b'u', b'p']));
        // A number that is not in its shortest form, and one that is too long.
        assert!(malformed(&[0x80 | sup as u8, 0x00]));
        assert!(malformed(&[0xff, 0xff, 0xff, 0xff, 0xff, 0x7f]));
        // An unknown word, a close marker with nothing open, a list that is not closed.
        let mut unknown = Vec::new();
        push_varint(&mut unknown, TOKEN_WORD_BASE + VOCAB.len() as u32);
        assert!(malformed(&unknown));
        assert!(malformed(&[TOKEN_CLOSE as u8]));
        assert!(malformed(&[TOKEN_OPEN as u8]));
        assert!(malformed(&[TOKEN_OPEN as u8, sup as u8]));
        // Data after the expression.
        assert!(malformed(&[sup as u8, sup as u8]));
        // An empty word, a word with a space or a parenthesis, a word that runs past the end.
        assert!(malformed(&[2, 0]));
        assert!(malformed(&[2, 1, b' ']));
        assert!(malformed(&[2, 1, b'(']));
        assert!(malformed(&[2, 1, 0xc3]));
        assert!(malformed(&[2, 5, b'a']));
        assert_eq!(
            decode_expression(&sign(
                FORMAT_VERSION,
                CURRENT_KEY_ID,
                &[2, 0xff, 0xff, 0xff, 0xff, 0x0f, b'a']
            )),
            Err(CodecError::TooLarge)
        );
    }

    #[test]
    fn nesting_and_size_are_limited() {
        let deep = |n: usize| format!("{}x{}", "(".repeat(n), ")".repeat(n));
        assert!(encode_expression(&deep(MAX_DEPTH)).is_ok());
        assert_eq!(
            encode_expression(&deep(MAX_DEPTH + 1)),
            Err(CodecError::TooDeep)
        );
        assert_eq!(encode_expression(&deep(10_000)), Err(CodecError::TooDeep));
        assert_eq!(encode_expression(&deep(100_000)), Err(CodecError::TooLarge));
        // The decoder stops at the same depth.
        let mut tokens = vec![TOKEN_OPEN as u8; MAX_DEPTH + 1];
        tokens.extend(vec![TOKEN_CLOSE as u8; MAX_DEPTH + 1]);
        assert_eq!(
            decode_expression(&sign(FORMAT_VERSION, CURRENT_KEY_ID, &tokens)),
            Err(CodecError::TooDeep)
        );
        let big = format!("({})", "x ".repeat(MAX_EXPRESSION_BYTES));
        assert_eq!(encode_expression(&big), Err(CodecError::TooLarge));
        assert_eq!(
            decode_expression(&"A".repeat(MAX_EXPRESSION_BYTES * 2)),
            Err(CodecError::TooLarge)
        );
    }

    #[test]
    fn an_expression_that_cannot_be_encoded_is_an_error() {
        for bad in [
            "",
            "(",
            ")",
            "(a))",
            "(a) (b)",
            "(\u{0938}\u{0941}\u{092a}\u{094d})",
            "(a \u{7f})",
        ] {
            assert!(
                matches!(
                    encode_expression(bad),
                    Err(CodecError::InvalidExpression(_))
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn the_decoded_expression_evaluates_like_the_original() {
        let v: &'static Vyakarana = Box::leak(Box::new(Vyakarana::new()));
        let patha = Dhatupatha::from_text(include_str!("../data/dhatupatha.tsv")).unwrap();
        let lisp = LispEvaluator::new(v, &patha);
        for text in [
            SAMPLE,
            "(krt (:dhatu (BU BvAdi)) tavya (artha Bhava))",
            "(sup (:stri (:prAtipadika nara)) strI tftIyA eka)",
            LONG,
        ] {
            let decoded = decode_expression(&encode_expression(text).unwrap()).unwrap();
            let want = lisp.evaluate_str(text);
            assert!(want.is_ok(), "{text}");
            assert_eq!(lisp.evaluate_str(&decoded), want, "{text}");
        }
    }
}

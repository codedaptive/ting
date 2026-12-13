//! `normalize_prose_word`: the fork's `normalizeProseWord` (identifier-segments.ts).

use std::collections::HashMap;
use std::sync::OnceLock;

use regex::Regex;

use super::nfd_base_pairs::NFD_BASE_PAIRS;

/// `word` lowercased with its diacritics stripped (Unicode NFD, combining marks dropped), so `références` meets the
/// segment `references`. The order is the fork's: decompose, drop marks, then lowercase.
pub fn normalize_prose_word(word: &str) -> String {
    static MARK: OnceLock<Regex> = OnceLock::new();
    let mark = MARK.get_or_init(|| Regex::new(r"^\p{M}$").expect("valid regex"));
    let table = base_table();
    let mut stripped = String::with_capacity(word.len());
    let mut buf = [0u8; 4];
    for c in word.chars() {
        if mark.is_match(c.encode_utf8(&mut buf)) {
            continue;
        }
        if let Some(&base) = table.get(&c) {
            stripped.push(base);
        } else if let Some(jamo) = hangul_jamo(c) {
            stripped.extend(jamo);
        } else if let Some(letters) = kirat_rai(c) {
            stripped.push_str(letters);
        } else {
            stripped.push(c);
        }
    }
    stripped.to_lowercase()
}

/// `NFD_BASE_PAIRS` as a map from character to base.
fn base_table() -> &'static HashMap<char, char> {
    static TABLE: OnceLock<HashMap<char, char>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let chars: Vec<char> = NFD_BASE_PAIRS.chars().collect();
        chars.chunks(2).map(|pair| (pair[0], pair[1])).collect()
    })
}

/// A precomposed Hangul syllable's NFD: its leading consonant, vowel and (when present) trailing consonant jamo,
/// by the Unicode formula (none of them is a mark).
fn hangul_jamo(c: char) -> Option<Vec<char>> {
    const S_BASE: u32 = 0xAC00;
    const L_BASE: u32 = 0x1100;
    const V_BASE: u32 = 0x1161;
    const T_BASE: u32 = 0x11A7;
    const V_COUNT: u32 = 21;
    const T_COUNT: u32 = 28;
    const S_COUNT: u32 = 19 * V_COUNT * T_COUNT;
    let index = (c as u32).checked_sub(S_BASE).filter(|i| *i < S_COUNT)?;
    let l = L_BASE + index / (V_COUNT * T_COUNT);
    let v = V_BASE + (index % (V_COUNT * T_COUNT)) / T_COUNT;
    let t = index % T_COUNT;
    let mut out = vec![char::from_u32(l)?, char::from_u32(v)?];
    if t > 0 {
        out.push(char::from_u32(T_BASE + t)?);
    }
    Some(out)
}

/// The three Kirat Rai letters whose NFD is two or three other letters (Unicode 16).
fn kirat_rai(c: char) -> Option<&'static str> {
    match c {
        '\u{16D68}' => Some("\u{16D67}\u{16D67}"),
        '\u{16D69}' => Some("\u{16D63}\u{16D67}"),
        '\u{16D6A}' => Some("\u{16D63}\u{16D67}\u{16D67}"),
        _ => None,
    }
}

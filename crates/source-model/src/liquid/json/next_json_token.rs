//! `next_json_token`: the npm `jsonc-parser` scanner (`createScanner`, 3.3.1, as the fork's lock pins it) with its
//! trivia skipped, and the same scanner held to `JSON.parse`'s grammar.

use super::{scan_json_string, JsonToken};

/// The first token at or after `pos` in `units` past the trivia: its token, start and end offsets. Trivia is a
/// space, tab, `\r` or `\n` (no other whitespace, a BOM or U+00A0 included, as in both readers), and when `jsonc`
/// is set a `//` comment up to the next `\r` or `\n` and a closed `/* */` comment. None for anything the npm scanner
/// reports as an error or an unknown token, and for a comment when `jsonc` is not set: an unclosed comment, a bad
/// string (`scan_json_string`), a number outside `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`, and a word
/// other than `true`, `false` and `null`. A number ends where its grammar does, so `01` is two tokens.
pub(crate) fn next_json_token(units: &[u16], mut pos: usize, jsonc: bool) -> Option<(JsonToken, usize, usize)> {
    loop {
        match units.get(pos) {
            Some(0x20 | 0x09 | 0x0D | 0x0A) => pos += 1,
            Some(0x2F) if jsonc && units.get(pos + 1) == Some(&0x2F) => {
                pos += 2;
                while units.get(pos).is_some_and(|&u| u != 0x0A && u != 0x0D) {
                    pos += 1;
                }
            }
            Some(0x2F) if jsonc && units.get(pos + 1) == Some(&0x2A) => {
                let close = units.get(pos + 2..)?.windows(2).position(|w| w == [0x2A, 0x2F])?;
                pos += 2 + close + 2;
            }
            _ => break,
        }
    }
    let start = pos;
    let Some(&unit) = units.get(pos) else {
        return Some((JsonToken::End, start, start));
    };
    let single = |token| Some((token, start, start + 1));
    match unit {
        0x7B => single(JsonToken::OpenBrace),
        0x7D => single(JsonToken::CloseBrace),
        0x5B => single(JsonToken::OpenBracket),
        0x5D => single(JsonToken::CloseBracket),
        0x3A => single(JsonToken::Colon),
        0x2C => single(JsonToken::Comma),
        0x22 => scan_json_string(units, start).map(|(value, end)| (JsonToken::String(value), start, end)),
        0x2D | 0x30..=0x39 => {
            let end = number_end(units, start)?;
            Some((
                JsonToken::Number(String::from_utf16_lossy(&units[start..end])),
                start,
                end,
            ))
        }
        _ => {
            let end = (start..units.len())
                .find(|&i| ends_word(units[i]))
                .unwrap_or(units.len());
            let token = match String::from_utf16_lossy(&units[start..end]).as_str() {
                "true" => JsonToken::True,
                "false" => JsonToken::False,
                "null" => JsonToken::Null,
                _ => return None,
            };
            Some((token, start, end))
        }
    }
}

/// Whether `unit` ends the npm scanner's run of unknown content: trivia, punctuation, a quote or a slash.
fn ends_word(unit: u16) -> bool {
    matches!(
        unit,
        0x20 | 0x09 | 0x0D | 0x0A | 0x7B | 0x7D | 0x5B | 0x5D | 0x22 | 0x3A | 0x2C | 0x2F
    )
}

/// The end of the number starting at `start`, or None when the grammar fails partway (`-x`, `1.`, `1e`).
fn number_end(units: &[u16], start: usize) -> Option<usize> {
    let digit = |i: usize| units.get(i).is_some_and(|u| (0x30..=0x39).contains(u));
    let digits_from = |mut i: usize| {
        while digit(i) {
            i += 1;
        }
        i
    };
    let mut i = start + usize::from(units[start] == 0x2D);
    if !digit(i) {
        return None;
    }
    i = if units[i] == 0x30 { i + 1 } else { digits_from(i) };
    if units.get(i) == Some(&0x2E) {
        if !digit(i + 1) {
            return None;
        }
        i = digits_from(i + 1);
    }
    if matches!(units.get(i), Some(0x65 | 0x45)) {
        i += 1;
        if matches!(units.get(i), Some(0x2B | 0x2D)) {
            i += 1;
        }
        if !digit(i) {
            return None;
        }
        i = digits_from(i);
    }
    Some(i)
}

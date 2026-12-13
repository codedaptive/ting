use super::comments::{skip_trivia, token_end_before};
use super::fields::{not_in_record_fields, record_end};
use super::units::{last_index_of, unit_at, COLON, COMMA, EQ, LBRACKET, RBRACKET, RPAREN, SEMI};
use super::words::{lower_word_at, word_start_before};

/// At a `record` keyword from `start` to `end`, recognize the declaration of a field, variable or typed constant of
/// an anonymous record type, followed by its `;`, a typed constant's `=`, or the `)` or `end` after a last field. The
/// `record` (or the `packed` before it) is written over by `string`, a type the grammar knows, and the fields after it
/// are ranged through its `end`, so the declaration keeps its name and a typed constant its value. A last field's
/// record gets a `;` written over its `end`: Pascal lets that `;` go but the grammar needs it. Returns the index to
/// resume from.
pub(crate) fn scan_anonymous_record(
    s: &[u16],
    start: usize,
    end: usize,
    ranges: &mut Vec<(usize, usize)>,
    words: &mut Vec<(usize, usize, &'static str)>,
) -> usize {
    if anonymous_record_decl_start(s, start).is_none() {
        return end;
    }
    let first = lower_word_at(s, skip_trivia(s, end));
    if first.is_empty() || not_in_record_fields(&first) {
        return end; // `<T: record>`, `R: record;`
    }
    let Some(close) = record_end(s, end) else { return end };
    let next = skip_trivia(s, close);
    let c = unit_at(s, next);
    let last = lower_word_at(s, next) == "end";
    if c != SEMI && c != EQ && c != RPAREN && !last {
        return end;
    }
    let at = word_start_before(s, token_end_before(s, start))
        .filter(|&packed| lower_word_at(s, packed) == "packed")
        .unwrap_or(start);
    words.push((at, at + 6, "string"));
    if last {
        ranges.push((at + 6, close - 3));
        words.push((close - 3, close, ";"));
    } else {
        ranges.push((at + 6, close));
    }
    close
}

/// The start of the declaration that the `record` keyword at `i` gives an anonymous type to: the first of the `Names`
/// in `Names: [packed] record` or `Names: [packed] array[…] of [packed] record`, or the `TName` in `TName = array[…]
/// of record`. `None` for a named record type (`TName = record`) and anything else.
pub(crate) fn anonymous_record_decl_start(s: &[u16], i: usize) -> Option<usize> {
    let mut j = token_end_before(s, i);
    let mut w = word_start_before(s, j);
    if let Some(packed) = w.filter(|&w| lower_word_at(s, w) == "packed") {
        j = token_end_before(s, packed);
        w = word_start_before(s, j);
    }
    let mut array = false;
    if let Some(of) = w.filter(|&w| lower_word_at(s, w) == "of") {
        j = token_end_before(s, of);
        if unit_at(s, j.wrapping_sub(1)) == RBRACKET {
            j = token_end_before(s, last_index_of(s, &[LBRACKET], j - 1)?);
        }
        let array_at = word_start_before(s, j).filter(|&w| lower_word_at(s, w) == "array")?;
        j = token_end_before(s, array_at);
        if let Some(packed) = word_start_before(s, j).filter(|&w| lower_word_at(s, w) == "packed") {
            j = token_end_before(s, packed);
        }
        array = true;
    }
    let c = unit_at(s, j.wrapping_sub(1));
    if c != COLON && !(c == EQ && array) {
        return None;
    }
    let mut start = word_start_before(s, token_end_before(s, j - 1))?;
    if c == EQ {
        return Some(start);
    }
    loop {
        let k = token_end_before(s, start);
        if unit_at(s, k.wrapping_sub(1)) != COMMA {
            return Some(start);
        }
        start = word_start_before(s, token_end_before(s, k - 1))?;
    }
}

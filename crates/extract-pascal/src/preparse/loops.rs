//! `scan_for_in_variable`: pascal-preparse.ts:363-404.

use super::comments::{comment_or_string_end, skip_trivia};
use super::units::{unit_at, COLON, EQ, GT, LBRACKET, LPAREN, LT, RBRACKET, RPAREN, SEMI};
use super::words::{is_ident_start, lower_word_at, word_end};

/// A for-in loop variable's type longer than this is not one.
const MAX_LOOP_TYPE_LENGTH: usize = 500;

/// Words that end a for-in variable's type without an `in`: not the for-in form.
const NOT_A_FOR_IN: [&str; 5] = ["do", "to", "downto", "begin", "end"];

/// After a `for` keyword ending at `for_end`, recognize `var Name in` or `var Name: Type in` and push the `var` range
/// and the `: Type` range onto `ranges`. The type runs to the `in` at nesting depth 0, so generic types
/// (`TPair<string, TList<Integer>>`) and dotted names are whole. Any other shape (`for var i := 0 to …`, which the
/// grammar parses, or no `in`) adds nothing. Returns the index to resume scanning from.
pub(crate) fn scan_for_in_variable(s: &[u16], for_end: usize, ranges: &mut Vec<(usize, usize)>) -> usize {
    let var_start = skip_trivia(s, for_end);
    if lower_word_at(s, var_start) != "var" {
        return for_end;
    }
    let var_end = var_start + 3;
    let name_start = skip_trivia(s, var_end);
    if !is_ident_start(unit_at(s, name_start)) {
        return for_end;
    }
    let mut i = skip_trivia(s, word_end(s, name_start + 1));
    let mut type_start = None;
    if unit_at(s, i) == COLON && unit_at(s, i + 1) != EQ {
        type_start = Some(i);
        match loop_type_end(s, i) {
            Some(end) => i = end,
            None => return for_end,
        }
    }
    if lower_word_at(s, i) != "in" {
        return for_end;
    }
    ranges.push((var_start, var_end));
    if let Some(start) = type_start {
        ranges.push((start, i));
    }
    i
}

/// From the `:` at `colon`, the index of the `in` that ends the type at depth 0, or `None` when the type runs past
/// `MAX_LOOP_TYPE_LENGTH`, closes a bracket it didn't open, or meets a `;`, a `=` or a word that rules out the
/// for-in form.
fn loop_type_end(s: &[u16], colon: usize) -> Option<usize> {
    let limit = s.len().min(colon + MAX_LOOP_TYPE_LENGTH);
    let mut depth = 0i32;
    let mut i = colon + 1;
    loop {
        if i >= limit {
            return None;
        }
        if let Some(k) = comment_or_string_end(s, i) {
            i = k;
            continue;
        }
        let c = s[i];
        match c {
            LT | LPAREN | LBRACKET => depth += 1,
            GT | RPAREN | RBRACKET => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            SEMI | EQ => return None,
            _ if is_ident_start(c) => {
                let word = lower_word_at(s, i);
                if depth == 0 && word == "in" {
                    return Some(i);
                }
                if NOT_A_FOR_IN.contains(&word.as_str()) {
                    return None;
                }
                i = word_end(s, i + 1);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
}

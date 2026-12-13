//! `scan_parameter_list`: pascal-preparse.ts:307-348, with `attributeEnd` (:244-266).

use super::comments::{comment_or_string_end, skip_trivia};
use super::units::{unit_at, LBRACKET, LPAREN, RBRACKET, RPAREN, SEMI};
use super::words::{is_ident_start, lower_slice, word_end};

/// The modifiers a parameter can carry before or after its attribute.
const MODIFIERS: [&str; 4] = ["const", "var", "out", "constref"];

/// An attribute group longer than this is not one (and keeps the scan linear).
const MAX_ATTRIBUTE_LENGTH: usize = 2000;

/// Walk the parameter list whose `(` is at `open`, pushing the `[from, to)` range of each attribute group a parameter
/// starts with, before or after its modifier, onto `ranges`. Returns the index after the list's `)`.
pub(crate) fn scan_parameter_list(s: &[u16], open: usize, ranges: &mut Vec<(usize, usize)>) -> usize {
    let mut depth = 0i32;
    let mut i = open;
    let mut at_parameter_start = false;
    while i < s.len() {
        if at_parameter_start {
            at_parameter_start = false;
            i = skip_parameter_prefix(s, i, ranges);
            continue;
        }
        if let Some(k) = comment_or_string_end(s, i) {
            i = k;
            continue;
        }
        match s[i] {
            LPAREN | LBRACKET => {
                depth += 1;
                at_parameter_start = depth == 1;
            }
            RPAREN | RBRACKET => {
                depth -= 1;
                if depth <= 0 {
                    return i + 1;
                }
            }
            SEMI if depth == 1 => at_parameter_start = true,
            _ => {}
        }
        i += 1;
    }
    i
}

/// From a parameter's start, the index after its attribute groups and modifiers, each group's range pushed.
fn skip_parameter_prefix(s: &[u16], mut i: usize, ranges: &mut Vec<(usize, usize)>) -> usize {
    loop {
        i = skip_trivia(s, i);
        let c = unit_at(s, i);
        if c == LBRACKET {
            let Some(end) = attribute_end(s, i) else { return i };
            ranges.push((i, end));
            i = end;
        } else if is_ident_start(c) {
            let e = word_end(s, i + 1);
            if !MODIFIERS.contains(&lower_slice(s, i, e).as_str()) {
                return i;
            }
            i = e;
        } else {
            return i;
        }
    }
}

/// The index after the `]` closing the attribute group whose `[` is at `i`, or `None` when the group doesn't close
/// the way an attribute does within `MAX_ATTRIBUTE_LENGTH` units: nested brackets and parentheses balance, strings and
/// comments are skipped, and an attribute's arguments hold no `;`.
fn attribute_end(s: &[u16], i: usize) -> Option<usize> {
    let limit = s.len().min(i + MAX_ATTRIBUTE_LENGTH);
    let mut depth = 0i32;
    let mut j = i;
    while j < limit {
        if let Some(k) = comment_or_string_end(s, j) {
            j = k;
            continue;
        }
        match s[j] {
            LBRACKET | LPAREN => depth += 1,
            c @ (RBRACKET | RPAREN) => {
                depth -= 1;
                if depth == 0 {
                    return (c == RBRACKET).then_some(j + 1);
                }
            }
            SEMI => return None,
            _ => {}
        }
        j += 1;
    }
    None
}

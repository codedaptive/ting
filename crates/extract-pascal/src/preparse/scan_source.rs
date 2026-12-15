//! `scan_source`: the scan of the fork's `preParsePascal` (pascal-preparse.ts:1001-1077).

use super::comments::{comment_or_string_end, skip_trivia};
use super::conditionals::ConditionalGroup;
use super::declarations::scan_declaration;
use super::statements::statement_position;
use super::units::{is_space, unit_at, AT, COLON, DOLLAR, EQ, QUOTE, SEMI, SPACE, TAB};
use super::words::{is_ident_start, lower_slice, lower_word_at, word_end};
use std::collections::HashMap;

/// Words that end a block's statements, so a label right before one labels no statement, and a `raise` re-raises.
const LABEL_ENDS: [&str; 4] = ["end", "until", "except", "finally"];

/// Scan `s` once, pushing what to blank onto `ranges` and `words`: each declaration `scan_declaration` reads, each
/// re-raise and each label that ends its block. Returns, for each conditional's opening directive that comes where one
/// statement goes, whether a case label's `:` is before it (`then`, `else` and `do` being the others).
pub(crate) fn scan_source(
    s: &[u16],
    group_at: &HashMap<usize, &ConditionalGroup>,
    ranges: &mut Vec<(usize, usize)>,
    words: &mut Vec<(usize, usize, &'static str)>,
) -> HashMap<usize, bool> {
    let mut label = HashMap::new();
    // The last token read, start and end; `None` right after a declaration the scan read past.
    let mut last: Option<(usize, usize)> = None;
    let mut i = 0;
    while i < s.len() {
        if let Some(k) = comment_or_string_end(s, i) {
            if s[i] == QUOTE {
                last = Some((i, k));
            } else if let Some((at, end)) = last.filter(|_| unit_at(s, i + 1) == DOLLAR && group_at.contains_key(&i)) {
                if let Some(after_label) = statement_position(s, at, end) {
                    label.insert(i, after_label);
                }
            }
            i = k;
            continue;
        }
        let c = s[i];
        if is_ident_start(c) {
            let e = word_end(s, i + 1);
            if let Some(resume) = scan_declaration(s, i, e, group_at, ranges, words) {
                i = resume;
                last = None;
                continue;
            }
            scan_statement_word(s, i, e, ranges, words);
            last = Some((i, e));
            i = e;
        } else if (48..=57).contains(&c) {
            let e = word_end(s, i + 1); // a number
            last = Some((i, e));
            i = e;
        } else if is_space(c) {
            i += 1;
        } else {
            let e = i + if c == COLON && unit_at(s, i + 1) == EQ { 2 } else { 1 };
            last = Some((i, e));
            i = e;
        }
    }
    label
}

/// At the word from `i` to `e`, read a re-raise or a label that ends its block. A re-raise before `;` or `else` is
/// blanked; before a word that ends a block's statements it is written over by `;`, an empty statement where one must
/// end a list (`else raise end`). A label (`quit: end;`) is blanked through its `:`, unless it is an assembler label
/// (`@z:`).
fn scan_statement_word(
    s: &[u16],
    i: usize,
    e: usize,
    ranges: &mut Vec<(usize, usize)>,
    words: &mut Vec<(usize, usize, &'static str)>,
) {
    if e - i == 5 && lower_slice(s, i, e) == "raise" {
        let next = skip_trivia(s, e);
        let after = lower_word_at(s, next);
        if unit_at(s, next) == SEMI || after == "else" {
            ranges.push((i, e));
        } else if LABEL_ENDS.contains(&after.as_str()) {
            words.push((i, e, ";"));
        }
        return;
    }
    let mut colon = e;
    while unit_at(s, colon) == SPACE || unit_at(s, colon) == TAB {
        colon += 1;
    }
    if unit_at(s, colon) == COLON
        && unit_at(s, colon + 1) != EQ
        && unit_at(s, i.wrapping_sub(1)) != AT
        && LABEL_ENDS.contains(&lower_word_at(s, skip_trivia(s, colon + 1)).as_str())
    {
        ranges.push((i, colon + 1));
    }
}
